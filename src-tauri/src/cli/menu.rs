//! The menu shown without a command, in a real terminal: a project, then an
//! action. It only builds command lines: every action is a command, and the
//! order of those of a whole game is in `guided`.

use std::ffi::OsString;
use std::path::Path;

use dialoguer::theme::{ColorfulTheme, SimpleTheme, Theme};
use dialoguer::{Input, Select};
use serde_json::Value;

use crate::cli::guided::{self, Reply, Steps};
use crate::cli::output::{exit, printable, Block, CliError, CommandResult, Lang, Mark};
use crate::cli::{projects, server, signals, Context, API_KEY_VARIABLE};
use crate::commands::project::list_projects_core;
use crate::core::settings::{
    is_plain_server_url, provider_preset, Settings, GAME_LANGUAGES, PROVIDER_PRESETS,
};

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
        let (name, result) = without_next(self.command(args));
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

    fn confirm(&self, question: String) -> Result<bool, dialoguer::Error> {
        self.yes_or_no(question, true)
    }
}

impl Menu<'_> {
    /// The index of the chosen line; none with Esc or q.
    fn choose(&self, prompt: String, lines: &[String], default: usize) -> Answer<usize> {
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
        let typed: String = Input::with_theme(self.theme.as_ref())
            .with_prompt(prompt)
            .allow_empty(true)
            .interact_text()?;
        Ok(typed.trim().to_string())
    }

    fn command(&self, args: &[&str]) -> Named {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        (self.ask)(&args)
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
            let title = lang.tr("Quel projet ?", "Which project?");
            let Some(chosen) = self.choose(title, &lines, 0)? else {
                return Ok(code);
            };
            code = match chosen.checked_sub(projects.len()) {
                None => self.actions(&projects[chosen])?,
                Some(0) => self.open()?,
                Some(1) => self.settings()?,
                Some(_) => return Ok(code),
            };
        }
    }

    /// Ask for a game and its languages, open it, then offer its actions.
    fn open(&self) -> Result<u8, dialoguer::Error> {
        let lang = self.context.lang();
        let typed = self.typed(lang.tr(
            "Dossier du jeu (vide : retour)",
            "Game folder (empty: back)",
        ))?;
        if typed.is_empty() {
            return Ok(exit::OK);
        }
        let folder = typed_folder(&typed, dirs::home_dir().as_deref());
        if !Path::new(&folder).is_dir() {
            // Refused by the command itself, before any other question.
            return Ok(self.print(self.command(&["open", "--", &folder])));
        }
        let settings = match self.context.settings() {
            Ok(settings) => settings,
            Err(error) => return Ok(self.print((None, Err(error)))),
        };
        let prompt = lang.tr("Langue du jeu", "Language of the game");
        let Some(from) = self.language(prompt, &settings.default_source_lang, None)? else {
            return Ok(exit::OK);
        };
        let prompt = lang.tr("Traduire en", "Translate into");
        let Some(to) = self.language(prompt, &settings.default_target_lang, Some(&from))? else {
            return Ok(exit::OK);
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
                return Ok(exit::OK);
            }
        };
        let id = match &result.1 {
            Ok(outcome) => outcome.data["project"]["id"].as_str().map(str::to_string),
            Err(_) => None,
        };
        let code = self.print(without_next(result));
        let opened = self.known_projects().unwrap_or_default();
        match opened.iter().find(|(known, _)| Some(known) == id.as_ref()) {
            Some(project) => self.actions(project),
            None => Ok(code),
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

    /// Show the settings, then choose a server and one of its models. Nothing
    /// is written before the last answer.
    fn settings(&self) -> Result<u8, dialoguer::Error> {
        let lang = self.context.lang();
        let code = self.print(without_next(self.command(&["config"])));
        let settings = match self.context.settings() {
            Ok(settings) if code == exit::OK => settings,
            _ => return Ok(code),
        };

        let mut lines: Vec<String> = PROVIDER_PRESETS
            .iter()
            .map(|preset| provider_name(lang, preset.id))
            .collect();
        lines.push(lang.tr("Ne rien changer", "Change nothing"));
        let current = PROVIDER_PRESETS
            .iter()
            .position(|preset| preset.id == settings.provider_id);
        let prompt = lang.tr("Quel serveur ?", "Which server?");
        let chosen = self.choose(prompt, &lines, current.unwrap_or(0))?;
        let Some(preset) = chosen.and_then(|chosen| PROVIDER_PRESETS.get(chosen)) else {
            return Ok(exit::OK);
        };
        let Some(url) = self.address(preset.id, &settings)? else {
            return self.unchanged(exit::OK);
        };
        let answer = self.ask(&["models", "--provider", preset.id, "--url", &url]);
        let models: Vec<String> = match answer {
            Ok(outcome) => {
                serde_json::from_value(outcome.data["models"].clone()).unwrap_or_default()
            }
            Err(error) => {
                let error = server::in_plain_words(lang, preset.id, &url, error);
                guided::say_error(self, &error);
                return self.unchanged(error.exit);
            }
        };
        if models.is_empty() {
            self.say_line(
                Mark::Warn,
                lang.tr(
                    "Le serveur répond, mais n'a aucun modèle : installe ou charge un modèle \
                     d'abord.",
                    "The server answers, but has no model: install or load a model first.",
                ),
            );
            return self.unchanged(exit::ERROR);
        }

        let usual = if preset.id == settings.provider_id {
            settings.provider_model.as_str()
        } else {
            preset.model
        };
        let mut lines: Vec<String> = models.iter().map(|model| printable(model)).collect();
        lines.push(lang.tr("Ne rien changer", "Change nothing"));
        let default = models
            .iter()
            .position(|model| server::offers(std::slice::from_ref(model), preset.id, usual));
        let prompt = lang.tr("Quel modèle ?", "Which model?");
        let chosen = self.choose(prompt, &lines, default.unwrap_or(0))?;
        let Some(model) = chosen.and_then(|chosen| models.get(chosen)) else {
            return self.unchanged(exit::OK);
        };
        let pairs = ["provider", preset.id, "url", &url, "model", model];
        let saved = self.command(&[&["config", "set", "--"], &pairs[..]].concat());
        Ok(self.print(without_next(saved)))
    }

    fn unchanged(&self, code: u8) -> Result<u8, dialoguer::Error> {
        let lang = self.context.lang();
        self.say_line(
            Mark::Plain,
            lang.tr(
                "Les réglages n'ont pas changé.",
                "The settings have not changed.",
            ),
        );
        Ok(code)
    }

    /// The address of a server: the usual one, unless the user has another.
    fn address(&self, provider: &str, settings: &Settings) -> Answer<String> {
        let lang = self.context.lang();
        let usual = if provider == settings.provider_id {
            settings.provider_url.as_str()
        } else {
            provider_preset(provider).map_or("", |preset| preset.url)
        };
        // One written by hand could hold a password: it is not shown.
        if is_plain_server_url(usual) {
            let lines = [
                lang.tr(format!("Garder {usual}"), format!("Keep {usual}")),
                lang.tr("Donner une autre adresse", "Give another address"),
            ];
            let prompt = lang.tr("Quelle adresse ?", "Which address?");
            match self.choose(prompt, &lines, 0)? {
                Some(0) => return Ok(Some(usual.to_string())),
                Some(_) => {}
                None => return Ok(None),
            }
        }
        loop {
            let url = self.typed(lang.tr(
                "Adresse du serveur, par exemple http://localhost:8000/v1 (vide : retour)",
                "Address of the server, for example http://localhost:8000/v1 (empty: back)",
            ))?;
            if url.is_empty() {
                return Ok(None);
            }
            if is_plain_server_url(&url) {
                return Ok(Some(url));
            }
            // Not repeated: a key may have been pasted here.
            self.say_line(
                Mark::Fail,
                lang.tr(
                    format!(
                        "Adresse refusée : elle commence par http:// ou https://, sans mot de passe \
                         ni clé. Une clé API se met dans la variable {API_KEY_VARIABLE}."
                    ),
                    format!(
                        "Address refused: it starts with http:// or https://, without password or \
                         key. An API key goes in the variable {API_KEY_VARIABLE}."
                    ),
                ),
            );
        }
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

    fn actions(&self, (id, title): &(String, String)) -> Result<u8, dialoguer::Error> {
        let lang = self.context.lang();
        let actions: [(String, &[&str]); 9] = [
            (
                lang.tr("Voir l'avancement", "Show the progress"),
                &["status"],
            ),
            (
                lang.tr("Voir les options du jeu", "Show the options of the game"),
                &["options"],
            ),
            (
                lang.tr("Chercher les noms", "Look for the names"),
                &["glossary", "scan"],
            ),
            (
                lang.tr("Traduire les noms", "Translate the names"),
                &["glossary", "translate"],
            ),
            (
                lang.tr("Relire les noms", "Read the names"),
                &["glossary", "list"],
            ),
            (
                lang.tr(
                    "Traduire 20 lignes, pour essayer",
                    "Translate 20 lines, as a trial",
                ),
                &["translate", "--limit", "20"],
            ),
            (
                lang.tr("Traduire tout ce qui reste", "Translate all that is left"),
                &["translate"],
            ),
            (lang.tr("Contrôler", "Check"), &["qa"]),
            (lang.tr("Exporter le jeu", "Export the game"), &["export"]),
        ];
        let mut lines = vec![lang.tr(
            "Tout faire : noms, traduction, contrôle, zip",
            "Do everything: names, translation, check, zip",
        )];
        lines.extend(actions.iter().map(|(line, _)| line.clone()));
        lines.push(lang.tr("Changer de projet", "Change project"));
        let mut code = exit::OK;
        loop {
            let Some(chosen) = self.choose(title.clone(), &lines, 0)? else {
                return Ok(code);
            };
            code = match chosen.checked_sub(1).map(|action| actions.get(action)) {
                None => guided::translate_everything(self, id)?,
                Some(Some((_, command))) => {
                    self.print(self.command(&[command, &[id.as_str()][..]].concat()))
                }
                Some(None) => return Ok(code),
            };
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
