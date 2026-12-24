//! The menu shown without a command, in a real terminal: a project, then an
//! action. It only builds command lines: every action is a command.

use std::ffi::OsString;

use dialoguer::theme::{ColorfulTheme, SimpleTheme, Theme};
use dialoguer::{Input, Select};

use crate::cli::output::{exit, CliError};
use crate::cli::{projects, Context};
use crate::commands::project::list_projects_core;

type Answer<T> = Result<Option<T>, dialoguer::Error>;

struct Menu<'a> {
    context: &'a Context,
    theme: Box<dyn Theme>,
    /// Runs a command line, prints its answer and returns its exit code.
    run: &'a dyn Fn(&[OsString]) -> u8,
}

/// Ask until the user leaves. Returns the exit code of the last command.
pub fn show(context: &Context, run: &dyn Fn(&[OsString]) -> u8) -> u8 {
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
        run,
    };
    let code = menu.projects().unwrap_or(exit::INTERRUPTED);
    // Hidden by the lists, and left so after Ctrl+C.
    let _ = console::Term::stderr().show_cursor();
    code
}

impl Menu<'_> {
    /// The index of the chosen line; none with Esc or q.
    fn choose(&self, prompt: String, lines: &[String]) -> Answer<usize> {
        Select::with_theme(self.theme.as_ref())
            .with_prompt(prompt)
            .items(lines)
            .default(0)
            .interact_opt()
    }

    fn run(&self, args: &[&str]) -> u8 {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let code = (self.run)(&args);
        eprintln!();
        code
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
            lines.push(lang.tr("Voir les réglages", "Show the settings"));
            lines.push(lang.tr("Quitter", "Quit"));
            let title = lang.tr("Quel projet ?", "Which project?");
            let Some(chosen) = self.choose(title, &lines)? else {
                return Ok(code);
            };
            code = match chosen.checked_sub(projects.len()) {
                None => self.actions(&projects[chosen])?,
                Some(0) => {
                    let folder: String = Input::with_theme(self.theme.as_ref())
                        .with_prompt(lang.tr("Dossier du jeu", "Game folder"))
                        .interact_text()?;
                    self.run(&["open", "--", folder.trim()])
                }
                Some(1) => self.run(&["config"]),
                Some(_) => return Ok(code),
            };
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
        let mut lines: Vec<String> = actions.iter().map(|(line, _)| line.clone()).collect();
        lines.push(lang.tr("Changer de projet", "Change project"));
        let mut code = exit::OK;
        loop {
            match self.choose(title.clone(), &lines)? {
                Some(chosen) if chosen < actions.len() => {
                    code = self.run(&[actions[chosen].1, &[id.as_str()]].concat());
                }
                _ => return Ok(code),
            }
        }
    }
}
