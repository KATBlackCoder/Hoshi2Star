//! The menu shown without a command, in a real terminal: a project, then an
//! action. It only builds command lines: every action is a command, and the
//! order of those of a whole game is in `guided`. The server and its model
//! are chosen in `setup`.

mod correct;
mod ending;
mod games;
mod names;
mod project;
mod setup;
mod web;

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;

use dialoguer::theme::{ColorfulTheme, SimpleTheme, Theme};
use dialoguer::{Input, Select};
use serde_json::Value;

use crate::cli::entries::{self, Entry};
use crate::cli::guided::{self, Amount, Correcting, Reply, Steps};
use crate::cli::output::{exit, printable, Block, CliError, CommandResult, Lang, Mark};
use crate::cli::segments::{self, one_line, Blocked};
use crate::cli::web::link::{Counting, Link};
use crate::cli::web::{Screen, Server, Target};
use crate::cli::{projects, signals, Context};
use crate::core::projects::list_projects_core;
use crate::core::settings::GAME_LANGUAGES;
use crate::domain::types::Project;
use project::Known;

type Answer<T> = Result<Option<T>, dialoguer::Error>;
/// Runs a command line, without printing its answer.
type Ask<'a> = &'a dyn Fn(&[OsString]) -> Named;
/// The name of a command, and its answer.
type Named = (Option<&'static str>, CommandResult);

struct Menu<'a> {
    context: &'a Context,
    theme: Box<dyn Theme>,
    ask: Ask<'a>,
    /// Shared with the page. Holds the lines that prevent the export of the
    /// current project, once something had to count them.
    link: Arc<Link>,
    /// The page, from its first opening to the end of the menu.
    page: RefCell<Option<Server>>,
}

/// How the menu of a project ended.
struct Ended {
    /// Exit code of the last command.
    code: u8,
    /// The user wants to leave the program, not only the project.
    quit: bool,
}

impl Ended {
    /// Back to the list of projects.
    fn back(code: u8) -> Self {
        Self { code, quit: false }
    }
}

/// Where to go after an entry of the menu of a project.
enum Next {
    /// The same menu, with the exit code of the last command.
    Here(u8),
    Away(Ended),
}

/// Ask until the user leaves. Returns the exit code of the last command.
pub fn show(context: &Context, ask: Ask) -> u8 {
    let colours = context.ui.colours_on_stderr();
    console::set_colors_enabled_stderr(colours);
    let theme: Box<dyn Theme> = if colours {
        Box::new(ColorfulTheme::default())
    } else {
        Box::new(SimpleTheme)
    };
    let menu = Menu {
        context,
        theme,
        ask,
        link: Arc::default(),
        page: RefCell::default(),
    };
    let code = menu.projects().unwrap_or(exit::INTERRUPTED);
    // Hidden by the lists, and left so after Ctrl+C.
    let _ = console::Term::stderr().show_cursor();
    code
}

/// A folder as it is typed, pasted or dropped in a terminal: maybe between
/// quotes, maybe with `~` for the home folder.
fn typed_folder(typed: &str, home: Option<&Path>) -> String {
    let typed = typed.trim();
    let folder = ['"', '\'']
        .iter()
        .find_map(|quote| typed.strip_prefix(*quote)?.strip_suffix(*quote))
        .unwrap_or(typed)
        .trim();
    let in_home = folder
        .strip_prefix('~')
        .filter(|rest| rest.is_empty() || rest.starts_with(['/', '\\']));
    match (in_home, home.and_then(Path::to_str)) {
        (Some(rest), Some(home)) => format!("{home}{rest}"),
        _ => folder.to_string(),
    }
}

/// The menu goes to the next step by itself: nobody has to type a command.
fn without_next((name, mut result): Named) -> Named {
    if let Ok(outcome) = &mut result {
        outcome.next.clear();
    }
    (name, result)
}

/// Forget what was typed while a command was running: a key pressed out of
/// impatience must not answer the next question.
#[cfg(unix)]
fn forget_typed_keys() {
    use rustix::termios::{tcflush, QueueSelector};
    // Without a terminal to read, there is no question either.
    let _ = tcflush(std::io::stdin(), QueueSelector::IFlush);
}

/// Windows has no safe call for it without another dependency.
#[cfg(not(unix))]
fn forget_typed_keys() {}

/// A line of a list on one row: a longer one would be drawn again wrongly.
fn shortened(line: &str) -> String {
    match console::Term::stderr().size_checked() {
        Some((_, columns @ 20..)) => {
            console::truncate_str(line, usize::from(columns) - 4, "…").into_owned()
        }
        _ => line.to_string(),
    }
}

/// The languages to choose from: `usual` is always one of them.
fn languages(usual: &str, without: Option<&str>) -> Vec<(String, String)> {
    let mut languages: Vec<(String, String)> = GAME_LANGUAGES
        .iter()
        .map(|(code, name)| (code.to_string(), format!("{name} ({code})")))
        .collect();
    if !languages.iter().any(|(code, _)| code == usual) {
        languages.insert(0, (usual.to_string(), usual.to_string()));
    }
    languages.retain(|(code, _)| Some(code.as_str()) != without);
    languages
}

fn provider_name(lang: Lang, id: &str) -> String {
    match id {
        "ollama" => lang.tr("Ollama (sur ce PC)", "Ollama (on this computer)"),
        "lmstudio" => lang.tr("LM Studio (sur ce PC)", "LM Studio (on this computer)"),
        "huggingface" => lang.tr("Hugging Face (clé API)", "Hugging Face (API key)"),
        "openai" => lang.tr("OpenAI (clé API)", "OpenAI (API key)"),
        "custom" => lang.tr(
            "Autre serveur, dont tu donnes l'adresse",
            "Another server, whose address you give",
        ),
        other => other.to_string(),
    }
}

impl Steps for Menu<'_> {
    fn lang(&self) -> Lang {
        self.context.lang()
    }

    fn ask(&self, args: &[&str]) -> CommandResult {
        self.command(args).1
    }

    fn run(&self, args: &[&str]) -> Reply {
        signals::take_stop();
        let (name, result) = self.command(args);
        let stopped = signals::take_stop();
        let data = result
            .as_ref()
            .map_or(Value::Null, |outcome| outcome.data.clone());
        Reply {
            exit: self.context.ui.finish(name, result),
            data,
            stopped,
        }
    }

    fn say(&self, block: Block) {
        self.context.ui.notice_block(block);
    }

    fn server_ready(&self) -> Result<Result<(), u8>, dialoguer::Error> {
        let leave = self.context.lang().tr("Retour", "Back");
        Menu::server_ready(self, &leave)
    }

    fn names_agree(&self, id: &str) -> Result<Result<bool, u8>, dialoguer::Error> {
        Menu::names_agree(self, id)
    }

    fn how_many(
        &self,
        id: &str,
        left: i64,
        again: bool,
    ) -> Result<Option<Amount>, dialoguer::Error> {
        let lang = self.context.lang();
        let lines = [
            lang.tr("Tout traduire directement", "Translate everything now"),
            lang.tr("Choisir un nombre…", "Choose a number…"),
            lang.tr(
                "Tout traduire, et relire dans le navigateur",
                "Translate everything, and read in the browser",
            ),
            if again {
                lang.tr("S'arrêter là", "Stop here")
            } else {
                lang.tr("Retour", "Back")
            },
        ];
        let count = lang.lines(usize::try_from(left).unwrap_or(0));
        let question = lang.tr(
            format!("{count} à traduire. Combien ?"),
            format!("{count} to translate. How many?"),
        );
        loop {
            match self.choose(question.clone(), &lines, 0)? {
                Some(0) => return Ok(Some(Amount::Everything)),
                Some(1) => {
                    if let Some(amount) = self.typed_amount(left)? {
                        return Ok(Some(amount));
                    }
                }
                Some(2) => {
                    // Without a page, already said, the lines are translated all
                    // the same.
                    let _ = self.open_page(Target {
                        project_id: Some(id.to_string()),
                        screen: Screen::Lines,
                    });
                    return Ok(Some(Amount::Everything));
                }
                _ => return Ok(None),
            }
        }
    }

    fn blocked(&self, id: &str) -> Result<Blocked, CliError> {
        let counting = self.link.counting();
        let blocked = super::runtime()?.block_on(segments::blocked(self.context, id))?;
        self.link.counted(counting, blocked.total);
        Ok(blocked)
    }

    fn correct(&self, id: &str) -> Result<Correcting, dialoguer::Error> {
        let lang = self.context.lang();
        let question = lang.tr(
            "Corriger ces lignes maintenant ?",
            "Correct these lines now?",
        );
        // Reading and deciding are done in the page (WB-D18).
        let lines = [
            lang.tr("Oui, dans le navigateur", "Yes, in the browser"),
            lang.tr("Oui, ici", "Yes, here"),
            lang.tr("Non", "No"),
        ];
        match self.choose(question, &lines, 0)? {
            Some(0) => self.correct_in_page(id),
            Some(1) if self.correct_lines(id)?.written => Ok(Correcting::Done),
            _ => Ok(Correcting::Refused),
        }
    }
}

impl Menu<'_> {
    /// Which keys to use, just above the main lists. `escape`: what Esc does.
    /// `web`: the entry of this list that opens the page.
    fn say_keys(&self, escape: &str, web: Entry) {
        let lang = self.context.lang();
        self.say_page(web);
        self.say_line(
            Mark::Plain,
            lang.tr(
                format!("Entrée : choisir · Échap : {escape} · Ctrl+C : quitter"),
                format!("Enter: choose · Esc: {escape} · Ctrl+C: quit"),
            ),
        );
    }

    /// The index of the chosen line; none with Esc or q.
    fn choose(&self, prompt: String, lines: &[String], default: usize) -> Answer<usize> {
        forget_typed_keys();
        let lines: Vec<String> = lines
            .iter()
            .map(|line| shortened(&one_line(line)))
            .collect();
        Select::with_theme(self.theme.as_ref())
            .with_prompt(prompt)
            .items(&lines)
            .default(default)
            .interact_opt()
    }

    /// A list, because the prompt of `dialoguer` only takes the keys y and n.
    /// Esc means no.
    fn yes_or_no(&self, question: String, default: bool) -> Result<bool, dialoguer::Error> {
        let lang = self.context.lang();
        let lines = [lang.tr("Oui", "Yes"), lang.tr("Non", "No")];
        let chosen = self.choose(question, &lines, usize::from(!default))?;
        Ok(chosen == Some(0))
    }

    /// A typed text, empty to go back.
    fn typed(&self, prompt: String) -> Result<String, dialoguer::Error> {
        forget_typed_keys();
        let typed: String = Input::with_theme(self.theme.as_ref())
            .with_prompt(prompt)
            .allow_empty(true)
            .interact_text()?;
        Ok(typed.trim().to_string())
    }

    /// A text written over `current`, which can be edited. Kept as typed.
    fn typed_over(&self, prompt: String, current: &str) -> Result<String, dialoguer::Error> {
        forget_typed_keys();
        Input::with_theme(self.theme.as_ref())
            .with_prompt(prompt)
            .with_initial_text(current)
            .allow_empty(true)
            .interact_text()
    }

    /// A number of lines among the `left`, or none to go back.
    fn typed_amount(&self, left: i64) -> Answer<Amount> {
        let lang = self.context.lang();
        loop {
            let typed = self.typed(lang.tr(
                "Combien de lignes ? (vide : retour)",
                "How many lines? (empty: back)",
            ))?;
            if typed.is_empty() {
                return Ok(None);
            }
            if let Some(amount) = Amount::read(&typed, left) {
                return Ok(Some(amount));
            }
            self.say_line(
                Mark::Fail,
                lang.tr(
                    "Il faut un nombre entier, à partir de 1. Par exemple : 50.",
                    "It must be a whole number, from 1. For example: 50.",
                ),
            );
        }
    }

    /// Translate a number of lines, asked first. Nothing else is done.
    fn translate_some(&self, id: &str) -> Result<u8, dialoguer::Error> {
        let left = match self.ask(&["status", id]) {
            Ok(status) => guided::left(&status.data),
            Err(error) => return Ok(self.print((None, Err(error)))),
        };
        // With nothing left, the command says so.
        let amount = if left > 0 {
            let Some(amount) = self.typed_amount(left)? else {
                return Ok(exit::OK);
            };
            amount
        } else {
            Amount::Everything
        };
        let limit = amount.limit();
        let args = [&["translate", id], &guided::texts(&limit)[..]].concat();
        Ok(self.print(self.command(&args)))
    }

    fn command(&self, args: &[&str]) -> Named {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let counting = self.link.counting();
        let answer = without_next((self.ask)(&args));
        self.count_blocked(counting, &answer);
        answer
    }

    /// Keep the count of `qa`; a command that may change it makes it unknown.
    fn count_blocked(&self, counting: Counting, (name, result): &Named) {
        match (*name, result) {
            (Some("qa"), Ok(outcome)) => {
                let count = |path| outcome.data.pointer(path).and_then(Value::as_u64);
                let critical = count("/report/criticalCount").unwrap_or(0);
                let blocked = critical + count("/untranslatedCount").unwrap_or(0);
                self.link.counted(counting, blocked as usize);
            }
            // The export changes no translation, but it may count.
            (Some("export"), Err(error)) => {
                let details = error.details.as_deref();
                if let Some(critical) = details.and_then(|all| all["criticalCount"].as_u64()) {
                    self.link.counted(counting, critical as usize);
                }
            }
            (
                Some("export" | "status" | "options" | "segments" | "glossary list" | "models"),
                _,
            ) => {}
            _ => self.link.forget_blocked(),
        }
    }

    /// Print the answer of a command and return its exit code.
    fn print(&self, (name, result): Named) -> u8 {
        let code = self.context.ui.finish(name, result);
        eprintln!();
        code
    }

    fn say_line(&self, mark: Mark, text: String) {
        self.context.ui.notice_block(Block::Line(mark, text));
    }

    fn projects(&self) -> Result<u8, dialoguer::Error> {
        let lang = self.context.lang();
        let mut code = exit::OK;
        if self.known_projects().is_ok_and(|known| known.is_empty()) {
            self.first_steps()?;
        }
        loop {
            let projects = match self.known_projects() {
                Ok(projects) => projects,
                Err(error) => return Ok(self.context.ui.finish(None, Err(error))),
            };
            let mut lines: Vec<String> = projects
                .iter()
                .map(|project| {
                    let mut line = printable(&project.title);
                    if project.is_missing() {
                        line += &format!(" · {}", projects::missing_mark(lang));
                    }
                    line
                })
                .collect();
            lines.push(lang.tr("Ouvrir un jeu…", "Open a game…"));
            lines.push(lang.tr(
                "Réglages (serveur, modèle, dossier des jeux, pauses)",
                "Settings (server, model, games folder, rests)",
            ));
            // Nothing to read before the first game.
            let web = !projects.is_empty();
            if web {
                lines.push(Entry::Web.label(lang));
            }
            lines.push(lang.tr("Quitter", "Quit"));
            self.say_keys(&lang.tr("quitter", "quit"), Entry::Web);
            let title = lang.tr("Quel projet ?", "Which project?");
            let quit = Ended { code, quit: true };
            let ended = match self.choose(title, &lines, 0)? {
                None => quit,
                Some(chosen) => match chosen.checked_sub(projects.len()) {
                    None => self.project(&projects[chosen])?,
                    Some(0) => self.open()?,
                    Some(1) => Ended::back(self.settings()?),
                    Some(2) if web => Ended::back(self.show_page()),
                    Some(_) => quit,
                },
            };
            code = ended.code;
            if ended.quit && self.leaves_page()? {
                return Ok(code);
            }
        }
    }

    /// Open the game of `folder`, then show what can be done with it.
    fn open_game(&self, folder: &str) -> Result<Ended, dialoguer::Error> {
        let lang = self.context.lang();
        if !Path::new(folder).is_dir() {
            // Refused by the command itself, before any other question.
            return Ok(Ended::back(
                self.print(self.command(&["open", "--", folder])),
            ));
        }
        let settings = match self.context.settings() {
            Ok(settings) => settings,
            Err(error) => return Ok(Ended::back(self.print((None, Err(error))))),
        };
        let prompt = lang.tr("Langue du jeu", "Language of the game");
        let Some(from) = self.language(prompt, &settings.default_source_lang, None)? else {
            return Ok(Ended::back(exit::OK));
        };
        let prompt = lang.tr("Traduire en", "Translate into");
        let Some(to) = self.language(prompt, &settings.default_target_lang, Some(&from))? else {
            return Ok(Ended::back(exit::OK));
        };

        let mut options = vec!["--from", &from, "--to", &to];
        let result = loop {
            let answer = self.command(&[&["open"], &options[..], &["--", folder]].concat());
            let code = answer.1.as_ref().err().map_or("", |error| error.code);
            let again = match code {
                "wolf_packed" if !options.contains(&"--unpack") => {
                    options.push("--unpack");
                    self.accepts_decryption()?
                }
                "project_language_mismatch" if options.contains(&"--from") => {
                    if let Err(error) = &answer.1 {
                        self.say_line(Mark::Warn, error.message.clone());
                    }
                    options.clear();
                    self.yes_or_no(
                        lang.tr(
                            "Rouvrir ce projet avec ses langues ?",
                            "Open this project again with its languages?",
                        ),
                        true,
                    )?
                }
                _ => break answer,
            };
            if !again {
                self.say_line(
                    Mark::Plain,
                    lang.tr("Le jeu n'est pas ouvert.", "The game is not open."),
                );
                return Ok(Ended::back(exit::OK));
            }
        };
        let id = match &result.1 {
            Ok(outcome) => outcome.data["project"]["id"].as_str().map(str::to_string),
            Err(_) => None,
        };
        let code = self.print(result);
        let opened = self.known_projects().unwrap_or_default();
        match opened.iter().find(|known| Some(&known.id) == id.as_ref()) {
            Some(project) => self.actions(project),
            None => Ok(Ended::back(code)),
        }
    }

    fn language(&self, prompt: String, usual: &str, without: Option<&str>) -> Answer<String> {
        let mut languages = languages(usual, without);
        let lines: Vec<String> = languages.iter().map(|(_, line)| line.clone()).collect();
        let default = languages.iter().position(|(code, _)| code == usual);
        let chosen = self.choose(prompt, &lines, default.unwrap_or(0))?;
        Ok(chosen.map(|chosen| languages.swap_remove(chosen).0))
    }

    fn accepts_decryption(&self) -> Result<bool, dialoguer::Error> {
        let lang = self.context.lang();
        self.say_line(
            Mark::Warn,
            lang.tr(
                "Ce jeu Wolf RPG est empaqueté : ses textes sont dans des archives chiffrées.",
                "This Wolf RPG game is packed: its texts are in encrypted archives.",
            ),
        );
        self.say_line(
            Mark::Plain,
            lang.tr(
                "Le déchiffrer change le dossier du jeu : les fichiers sont extraits, et les \
                 archives déplacées dans Hoshi2Star-archives.\nFais d'abord une copie du dossier, et \
                 ouvre cette copie.",
                "Decrypting it changes the game folder: the files are extracted, and the \
                 archives moved to Hoshi2Star-archives.\nMake a copy of the folder first, and open \
                 that copy.",
            ),
        );
        self.yes_or_no(
            lang.tr("Déchiffrer ce dossier ?", "Decrypt this folder?"),
            false,
        )
    }

    fn all_projects(&self) -> Result<Vec<Project>, CliError> {
        super::runtime()?.block_on(async {
            let state = self.context.state().await?;
            list_projects_core(&state)
                .await
                .map_err(|error| self.context.engine_error(error))
        })
    }

    fn known_projects(&self) -> Result<Vec<Known>, CliError> {
        Ok(Known::all(&self.all_projects()?))
    }

    /// The menu of a game: its first level.
    fn actions(&self, project: &Known) -> Result<Ended, dialoguer::Error> {
        let lang = self.context.lang();
        self.link.forget_blocked();
        let mut code = exit::OK;
        loop {
            let blocked = self.link.blocked();
            let to_correct = |count: usize| {
                let count = lang.number(count as i64);
                lang.tr(format!("{count} à corriger"), format!("{count} to correct"))
            };
            let labels = entries::MAIN.map(|entry| match (entry, blocked) {
                (Entry::Review, Some(count @ 1..)) => {
                    format!("{} ({})", entry.label(lang), to_correct(count))
                }
                _ => entry.label(lang),
            });
            self.say_keys(&lang.tr("retour", "back"), Entry::Review);
            self.say_progress(&project.id, blocked.map(to_correct));
            let chosen = self.choose(project.title.clone(), &labels, 0)?;
            let ended = match chosen.map_or(Entry::Leave, |chosen| entries::MAIN[chosen]) {
                Entry::Leave => return Ok(Ended::back(code)),
                Entry::Quit => return Ok(Ended { code, quit: true }),
                Entry::Review => Next::Here(self.review(&project.id)),
                entry => self.act(project, entry, code)?,
            };
            match ended {
                Next::Here(last) => code = last,
                Next::Away(ended) => return Ok(ended),
            }
        }
    }

    /// The entries behind another one, until the user goes back.
    fn more(
        &self,
        project: &Known,
        group: Entry,
        entries: &[Entry],
        mut code: u8,
    ) -> Result<Next, dialoguer::Error> {
        let lang = self.context.lang();
        let mut lines: Vec<String> = entries.iter().map(|entry| entry.label(lang)).collect();
        lines.push(lang.tr("Retour", "Back"));
        loop {
            let chosen = self.choose(group.label(lang), &lines, 0)?;
            let Some(entry) = chosen.and_then(|chosen| entries.get(chosen)) else {
                return Ok(Next::Here(code));
            };
            match self.act(project, *entry, code)? {
                Next::Here(last) => code = last,
                away => return Ok(away),
            }
        }
    }

    /// Where the game is, above its menu. Nothing is checked for it: what is
    /// left to correct is only said once something had to count it.
    fn say_progress(&self, id: &str, to_correct: Option<String>) {
        let lang = self.context.lang();
        let stats = super::runtime().and_then(|runtime| {
            runtime.block_on(async {
                let state = self.context.state().await?;
                projects::stats(self.context, &state, id).await
            })
        });
        // Only information: the entries say what is wrong with the database.
        let Ok(stats) = stats else { return };
        let done = lang.number(stats.total_segments - stats.untranslated_count);
        let total = lang.number(stats.total_segments);
        let mut line = lang.tr(
            format!("Lignes traduites : {done} sur {total}"),
            format!("Lines translated: {done} of {total}"),
        );
        if let Some(to_correct) = to_correct {
            line += &format!(" · {to_correct}");
        }
        self.say_line(Mark::Plain, line);
    }

    /// Do what an entry says. `code`: the one of the last command.
    fn act(&self, project: &Known, entry: Entry, code: u8) -> Result<Next, dialoguer::Error> {
        let id = project.id.as_str();
        let run = |command: &[&str]| self.print(self.command(&[command, &[id]].concat()));
        let code = match entry {
            Entry::Everything => {
                let done = guided::translate_everything(self, id)?;
                match done.export {
                    Some(export) => return self.finished(project, &export),
                    None => done.exit,
                }
            }
            Entry::Export => {
                let answer = self.command(&["export", id]);
                let export = answer.1.as_ref().ok().map(|outcome| outcome.data.clone());
                let code = self.print(answer);
                match export {
                    Some(export) => return self.finished(project, &export),
                    None => code,
                }
            }
            Entry::Remove => match self.remove(project)? {
                Some(ended) => return Ok(Next::Away(ended)),
                None => exit::OK,
            },
            Entry::More => return self.more(project, entry, &entries::MORE, code),
            Entry::Here => return self.more(project, entry, &entries::HERE, code),
            Entry::Options => run(&["options"]),
            Entry::Scan => run(&["glossary", "scan"]),
            Entry::TranslateNames => run(&["glossary", "translate"]),
            Entry::TranslateAll | Entry::TranslateSome => match self.names_agree(id)? {
                Err(code) => code,
                Ok(false) => exit::OK,
                Ok(true) if entry == Entry::TranslateAll => run(&["translate"]),
                Ok(true) => self.translate_some(id)?,
            },
            Entry::Check => guided::check(self, id),
            Entry::Correct => self.correct_lines(id)?.exit,
            Entry::PointedOut => self.pointed_out(id)?,
            Entry::Names => self.names(id)?,
            // Not actions of these lists, which deal with them.
            Entry::Review | Entry::Web | Entry::Leave | Entry::Quit => code,
        };
        Ok(Next::Here(code))
    }

    fn finished(&self, project: &Known, export: &Value) -> Result<Next, dialoguer::Error> {
        let ended = self.end(&project.id, &printable(&project.title), export)?;
        Ok(ended.map_or(Next::Here(exit::OK), Next::Away))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_read_as_it_is_pasted() {
        let home = Path::new("/home/moi");
        for (typed, folder) in [
            ("/jeux/Mon Jeu", "/jeux/Mon Jeu"),
            ("  '/jeux/Mon Jeu' ", "/jeux/Mon Jeu"),
            ("\"/jeux/Mon Jeu\"", "/jeux/Mon Jeu"),
            ("~/jeux", "/home/moi/jeux"),
            ("'~/jeux'", "/home/moi/jeux"),
            ("~", "/home/moi"),
            // A real name, a lone quote.
            ("~jeux", "~jeux"),
            ("/jeux/L'île", "/jeux/L'île"),
            ("\"", "\""),
        ] {
            assert_eq!(typed_folder(typed, Some(home)), folder, "{typed}");
        }
        assert_eq!(typed_folder("~/jeux", None), "~/jeux");
    }

    #[test]
    fn the_language_of_the_settings_is_always_offered() {
        let codes = |usual, without| -> Vec<String> {
            let languages = languages(usual, without);
            languages.into_iter().map(|(code, _)| code).collect()
        };
        assert_eq!(codes("ja", None).len(), GAME_LANGUAGES.len());
        assert_eq!(codes("pt-br", None)[0], "pt-br");
        assert!(!codes("fr", Some("ja")).contains(&"ja".to_string()));
    }
}
