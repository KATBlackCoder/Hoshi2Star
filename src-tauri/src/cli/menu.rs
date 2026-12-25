//! The menu shown without a command, in a real terminal: a project, then an
//! action. It only builds command lines: every action is a command, and the
//! order of those of a whole game is in `guided`. The server and its model
//! are chosen in `setup`.

mod correct;
mod setup;

use std::ffi::OsString;
use std::path::Path;

use dialoguer::theme::{ColorfulTheme, SimpleTheme, Theme};
use dialoguer::{Input, Select};
use serde_json::Value;

use crate::cli::guided::{self, Amount, Reply, Steps};
use crate::cli::output::{exit, Block, CliError, CommandResult, Lang, Mark};
use crate::cli::segments::{self, Blocked};
use crate::cli::{projects, signals, Context};
use crate::commands::project::list_projects_core;
use crate::core::settings::GAME_LANGUAGES;

type Answer<T> = Result<Option<T>, dialoguer::Error>;
/// Runs a command line, without printing its answer.
type Ask<'a> = &'a dyn Fn(&[OsString]) -> Named;
/// The name of a command, and its answer.
type Named = (Option<&'static str>, CommandResult);

struct Menu<'a> {
    context: &'a Context,
    theme: Box<dyn Theme>,
    ask: Ask<'a>,
}

/// A line of the menu of a project.
#[derive(Clone, Copy)]
enum Action {
    Everything,
    /// A command that only needs the project.
    Run(&'static [&'static str]),
    Names,
    Some,
    Check,
    Correct,
    Leave,
    Quit,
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

    fn how_many(&self, left: i64, again: bool) -> Result<Option<Amount>, dialoguer::Error> {
        let lang = self.context.lang();
        let lines = [
            lang.tr("Tout traduire directement", "Translate everything now"),
            lang.tr("Choisir un nombre…", "Choose a number…"),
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
                _ => return Ok(None),
            }
        }
    }

    fn blocked(&self, id: &str) -> Result<Blocked, CliError> {
        super::runtime()?.block_on(segments::blocked(self.context, id))
    }

    fn correct(&self, id: &str) -> Result<bool, dialoguer::Error> {
        let question = self.context.lang().tr(
            "Corriger ces lignes maintenant ?",
            "Correct these lines now?",
        );
        Ok(self.yes_or_no(question, true)? && self.correct_lines(id)?.written)
    }
}

impl Menu<'_> {
    /// Which keys to use, just above the main lists. `escape`: what Esc does.
    fn say_keys(&self, escape: &str) {
        let lang = self.context.lang();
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
        Select::with_theme(self.theme.as_ref())
            .with_prompt(prompt)
            .items(lines)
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
        without_next((self.ask)(&args))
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
            let mut lines: Vec<String> = projects.iter().map(|(_, title)| title.clone()).collect();
            lines.push(lang.tr("Ouvrir un jeu…", "Open a game…"));
            lines.push(lang.tr(
                "Réglages (serveur et modèle)",
                "Settings (server and model)",
            ));
            lines.push(lang.tr("Quitter", "Quit"));
            self.say_keys(&lang.tr("quitter", "quit"));
            let title = lang.tr("Quel projet ?", "Which project?");
            let Some(chosen) = self.choose(title, &lines, 0)? else {
                return Ok(code);
            };
            let ended = match chosen.checked_sub(projects.len()) {
                None => self.actions(&projects[chosen])?,
                Some(0) => self.open()?,
                Some(1) => Ended::back(self.settings()?),
                Some(_) => return Ok(code),
            };
            code = ended.code;
            if ended.quit {
                return Ok(code);
            }
        }
    }

    /// Ask for a game and its languages, open it, then offer its actions.
    fn open(&self) -> Result<Ended, dialoguer::Error> {
        let lang = self.context.lang();
        let typed = self.typed(lang.tr(
            "Dossier du jeu (vide : retour)",
            "Game folder (empty: back)",
        ))?;
        if typed.is_empty() {
            return Ok(Ended::back(exit::OK));
        }
        let folder = typed_folder(&typed, dirs::home_dir().as_deref());
        if !Path::new(&folder).is_dir() {
            // Refused by the command itself, before any other question.
            return Ok(Ended::back(
                self.print(self.command(&["open", "--", &folder])),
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
            let answer = self.command(&[&["open"], &options[..], &["--", &folder]].concat());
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
        match opened.iter().find(|(known, _)| Some(known) == id.as_ref()) {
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

    fn known_projects(&self) -> Result<Vec<(String, String)>, CliError> {
        super::runtime()?.block_on(async {
            let state = self.context.state().await?;
            let projects = list_projects_core(&state)
                .await
                .map_err(|error| self.context.engine_error(error))?;
            Ok(projects
                .into_iter()
                .map(|project| (project.id.clone(), projects::project_title(&project)))
                .collect())
        })
    }

    fn actions(&self, (id, title): &(String, String)) -> Result<Ended, dialoguer::Error> {
        let lang = self.context.lang();
        let entries: [(String, Action); 13] = [
            (
                lang.tr(
                    "Tout faire : noms, traduction, contrôle, zip",
                    "Do everything: names, translation, check, zip",
                ),
                Action::Everything,
            ),
            (
                lang.tr("Voir l'avancement", "Show the progress"),
                Action::Run(&["status"]),
            ),
            (
                lang.tr("Voir les options du jeu", "Show the options of the game"),
                Action::Run(&["options"]),
            ),
            (
                lang.tr("Chercher les noms", "Look for the names"),
                Action::Run(&["glossary", "scan"]),
            ),
            (
                lang.tr("Traduire les noms", "Translate the names"),
                Action::Run(&["glossary", "translate"]),
            ),
            (lang.tr("Relire les noms", "Read the names"), Action::Names),
            (
                lang.tr(
                    "Traduire un nombre de lignes…",
                    "Translate a number of lines…",
                ),
                Action::Some,
            ),
            (
                lang.tr("Traduire tout ce qui reste", "Translate all that is left"),
                Action::Run(&["translate"]),
            ),
            (lang.tr("Contrôler", "Check"), Action::Check),
            (
                lang.tr(
                    "Corriger les lignes bloquées",
                    "Correct the lines that block",
                ),
                Action::Correct,
            ),
            (
                lang.tr("Exporter le jeu", "Export the game"),
                Action::Run(&["export"]),
            ),
            (
                lang.tr("Changer de projet", "Change project"),
                Action::Leave,
            ),
            (lang.tr("Quitter", "Quit"), Action::Quit),
        ];
        let lines: Vec<String> = entries.iter().map(|(line, _)| line.clone()).collect();
        let mut code = exit::OK;
        loop {
            self.say_keys(&lang.tr("retour", "back"));
            let chosen = self.choose(title.clone(), &lines, 0)?;
            let action = chosen.map_or(Action::Leave, |chosen| entries[chosen].1);
            code = match action {
                Action::Everything => guided::translate_everything(self, id)?,
                Action::Run(command) => {
                    self.print(self.command(&[command, &[id.as_str()][..]].concat()))
                }
                Action::Names => self.names(id)?,
                Action::Some => self.translate_some(id)?,
                Action::Check => guided::check(self, id),
                Action::Correct => self.correct_lines(id)?.exit,
                Action::Leave => return Ok(Ended::back(code)),
                Action::Quit => return Ok(Ended { code, quit: true }),
            };
        }
    }

    /// The names of the game, a page at a time.
    fn names(&self, id: &str) -> Result<u8, dialoguer::Error> {
        let lang = self.context.lang();
        let mut offset = 0;
        loop {
            let from = offset.to_string();
            let answer = self.command(&["glossary", "list", "--offset", &from, id]);
            let more = answer.1.as_ref().ok().and_then(|outcome| {
                let shown = outcome.data["terms"].as_array()?.len() as u64;
                let last = outcome.data["offset"].as_u64()? + shown;
                (shown > 0 && last < outcome.data["total"].as_u64()?).then_some(last)
            });
            let code = self.print(answer);
            let question = lang.tr("Voir la suite ?", "Show the rest?");
            match more {
                Some(last) if self.yes_or_no(question, true)? => offset = last,
                _ => return Ok(code),
            }
        }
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
