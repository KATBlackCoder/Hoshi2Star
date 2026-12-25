//! `hoshi2star-cli`, the command-line tool (plan CL, phase 2).
//!
//! It only reads arguments and prints answers: the work is done by the same
//! `*_core` functions as the app. A rule about projects, translation or export
//! belongs to `commands/` or `core/`, never here.
//!
//! - `args`: the command line and its help;
//! - `output`, `progress`: answers and errors, readable or JSON, and the bar;
//! - `projects`, `server`, `options`, `glossary`, `run`, `segments`, `quality`: the commands;
//! - `menu`: without a command, in a terminal; it only calls the commands;
//! - `ollama`: whether Ollama is there, and the download of a model, for the menu;
//! - `games`: the games of the games folder, for the menu;
//! - `reasons`: the errors of the control in plain words, for the menu;
//! - `entries`: the entries of the menu of a game, as the messages name them;
//! - `guided`: the commands of a whole game, one after the other, for the menu;
//! - `signals`: Ctrl+C and the end of the terminal;
//! - `web`: the page to read and correct the lines, and its local server.

mod args;
mod entries;
mod games;
mod glossary;
mod guided;
mod menu;
mod ollama;
mod opening;
mod options;
mod output;
mod progress;
mod projects;
mod quality;
mod reasons;
mod run;
mod segments;
mod server;
mod signals;
mod web;

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::json;

use crate::core::settings::{Settings, SettingsFile};
use crate::state::AppState;

use args::{Command, Request};
use output::{exit, Block, CliError, CommandResult, Lang, Outcome, Ui};

/// Identifier of the app (`tauri.conf.json`): both use the same data folder.
const APP_IDENTIFIER: &str = "com.blackat.hoshi2star";

/// Only place an API key is read from (CL-D6).
const API_KEY_VARIABLE: &str = "HOSHI2STAR_API_KEY";

/// What every command needs.
#[derive(Clone)]
struct Context {
    ui: Ui,
    data_dir: PathBuf,
    /// The menu is shown: messages name its entries, not the commands.
    in_menu: bool,
}

impl Context {
    fn lang(&self) -> Lang {
        self.ui.lang
    }

    /// What to say next: in the words of the menu, or of the commands.
    fn told(&self, menu: String, commands: String) -> String {
        if self.in_menu {
            menu
        } else {
            commands
        }
    }

    fn settings_file(&self) -> Result<SettingsFile, CliError> {
        SettingsFile::load(&self.data_dir).map_err(|error| server::settings_error(self, error))
    }

    fn settings(&self) -> Result<Settings, CliError> {
        Ok(self.settings_file()?.settings())
    }

    /// The database and the engine, as the app opens them.
    async fn state(&self) -> Result<AppState, CliError> {
        let failed = |error: String| CliError::new(exit::ERROR, "database_error", error);
        std::fs::create_dir_all(&self.data_dir).map_err(|error| failed(error.to_string()))?;
        let path = self.data_dir.join("hoshi2star.db");
        let path = path
            .to_str()
            .ok_or_else(|| failed("non-UTF-8 data folder".to_string()))?;
        let pool = crate::db::pool::init(path)
            .await
            .map_err(|error| failed(error.to_string()))?;
        AppState::new(pool, self.data_dir.clone()).map_err(|error| failed(error.to_string()))
    }

    /// An error of the engine, whose stable markers become codes.
    fn engine_error(&self, message: impl ToString) -> CliError {
        let message = message.to_string();
        let lang = self.lang();
        if message.starts_with("project_busy") {
            return CliError::new(
                exit::BUSY,
                "project_busy",
                lang.tr(
                    "Une autre opération est en cours sur ce projet, dans l'app ou un terminal.",
                    "Another operation is running on this project, in the app or a terminal.",
                ),
            )
            .hint(lang.tr(
                "Attends sa fin ou arrête-la, puis relance la commande.",
                "Wait for its end or stop it, then run the command again.",
            ));
        }
        CliError::new(exit::ERROR, "operation_failed", message)
    }
}

/// The folder of the app's data, unless another one is asked for.
fn data_dir(asked: Option<PathBuf>) -> Option<PathBuf> {
    match asked {
        Some(folder) => std::path::absolute(folder).ok(),
        None => dirs::data_dir().map(|folder| folder.join(APP_IDENTIFIER)),
    }
}

pub fn main() -> ExitCode {
    let argv: Vec<OsString> = std::env::args_os().collect();
    let global = args::global_options(&argv);
    let secret = api_key();
    let program = match &global.data_dir {
        Some(folder) => format!("{} --data-dir \"{}\"", args::PROGRAM, folder.display()),
        None => args::PROGRAM.to_string(),
    };
    let Some(data_dir) = data_dir(global.data_dir.clone()) else {
        let ui = Ui::new(Lang::Fr, global.json, global.no_color, program, secret);
        let error = CliError::new(
            exit::ERROR,
            "no_data_folder",
            "Aucun dossier de données : utilise --data-dir. / No data folder: use --data-dir.",
        );
        return ExitCode::from(ui.finish(None, Err(error)));
    };
    // A damaged file is reported by the commands that need the settings.
    let language = SettingsFile::load(&data_dir).map_or_else(
        |_| Settings::default().language,
        |file| file.settings().language,
    );
    let ui = Ui::new(
        Lang::from_setting(&language),
        global.json,
        global.no_color,
        program,
        secret,
    );
    let mut context = Context {
        ui,
        data_dir,
        in_menu: false,
    };

    if args::has_only_global_options(&argv) && context.ui.is_interactive() {
        context.in_menu = true;
        let context = &context;
        let ask = |command: &[OsString]| answer(context, &[&argv, command].concat());
        return ExitCode::from(menu::show(context, &ask));
    }
    ExitCode::from(run_once(&context, &argv))
}

/// Run one command line, print its answer and return its exit code.
fn run_once(context: &Context, argv: &[OsString]) -> u8 {
    let (name, result) = answer(context, argv);
    context.ui.finish(name, result)
}

/// Run one command line: its name, if it has one, and its answer.
fn answer(context: &Context, argv: &[OsString]) -> (Option<&'static str>, CommandResult) {
    match args::parse(argv, context.lang()) {
        Ok(Request::Run(command)) => {
            let name = command.name();
            (Some(name), execute(context, command))
        }
        Ok(Request::Show(name, text)) => (Some(name), Ok(shown(name, text))),
        Ok(Request::Nothing) => (None, Err(no_command(context))),
        Err(error) => (None, Err(error)),
    }
}

fn api_key() -> Option<String> {
    std::env::var(API_KEY_VARIABLE)
        .ok()
        .map(|key| key.trim().to_string())
        .filter(|key| !key.is_empty())
}

/// `text` as one word of a POSIX shell.
fn shell_quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

fn shown(name: &str, text: String) -> Outcome {
    let mut outcome = Outcome::new(json!({ name: text.trim_end() }));
    outcome.text.push(Block::Raw(text));
    outcome
}

fn no_command(context: &Context) -> CliError {
    let lang = context.lang();
    let mut error = CliError::new(
        exit::USAGE,
        "missing_command",
        lang.tr("Il manque une commande.", "A command is missing."),
    );
    let help = args::command(lang).render_help().to_string();
    error.text.push(Block::Raw(format!("{help}\n")));
    error
}

fn runtime() -> Result<tokio::runtime::Runtime, CliError> {
    tokio::runtime::Runtime::new()
        .map_err(|error| CliError::new(exit::ERROR, "operation_failed", error.to_string()))
}

fn execute(context: &Context, command: Command) -> CommandResult {
    let runtime = runtime()?;
    let result = runtime.block_on(async {
        match command {
            Command::List => projects::list(context).await,
            Command::Open(args) => projects::open(context, args).await,
            Command::Status(args) => projects::status(context, &args.project).await,
            Command::Config { action } => server::config(context, action),
            Command::Models(args) => server::models(context, args).await,
            Command::Glossary { action } => glossary::glossary(context, action).await,
            Command::Translate(args) => run::translate(context, args).await,
            Command::Options(args) => options::options(context, args).await,
            Command::Segments(args) => segments::segments(context, args).await,
            Command::Set(args) => segments::set(context, &args.project).await,
            Command::Qa(args) => quality::qa(context, &args.project).await,
            Command::Export(args) => quality::export(context, &args.project).await,
            Command::Web(args) => web::web(context, args).await,
        }
    });
    // Do not wait for a request that no longer matters.
    runtime.shutdown_background();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_folder_is_the_one_of_the_app() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
        assert_eq!(config["identifier"], APP_IDENTIFIER);
        assert!(data_dir(None).unwrap().ends_with(APP_IDENTIFIER));
    }
}
