//! "Open a game…", in the menu: a game of the games folder, or another one.
//! Also the choice of that folder, in "Settings".

use std::path::{Path, PathBuf};

use super::{typed_folder, Answer, Ended, Menu};
use crate::cli::games::{self, Found, Game};
use crate::cli::guided::{say_error, Steps};
use crate::cli::output::{exit, printable, CliError, Mark};
use crate::cli::projects;
use crate::domain::types::Project;

/// Ignored folders named at most.
const NAMED_IGNORED: usize = 5;

/// What to do when the folder has no game to offer.
enum Next {
    Again,
    Other,
    Back,
}

impl Menu<'_> {
    pub(super) fn open(&self) -> Result<Ended, dialoguer::Error> {
        let lang = self.lang();
        loop {
            let dir = match self.games_folder() {
                Ok(dir) => dir,
                Err(error) => {
                    say_error(self, &error);
                    return Ok(Ended::back(error.exit));
                }
            };
            let next = match dir {
                // No home folder: a path is the only way.
                None => {
                    return self
                        .open_other()
                        .map(|ended| ended.unwrap_or(Ended::back(0)))
                }
                Some(dir) if !dir.exists() => self.offer_to_create(&dir)?,
                Some(dir) => match games::scan(&dir) {
                    Ok(found) if !found.games.is_empty() => {
                        self.say_folder(&dir);
                        self.say_ignored(&found);
                        match self.pick(&found.games)? {
                            Some(ended) => return Ok(ended),
                            None => Next::Other,
                        }
                    }
                    Ok(found) => {
                        self.say_folder(&dir);
                        self.say_ignored(&found);
                        self.say_line(
                            Mark::Warn,
                            lang.tr(
                                "Aucun jeu à traduire ici. Mets une copie de ton jeu dans ce \
                                 dossier : un dossier par jeu.",
                                "No game to translate here. Put a copy of your game in this \
                                 folder: one folder for each game.",
                            ),
                        );
                        self.try_again()?
                    }
                    Err(error) => {
                        self.say_folder(&dir);
                        self.say_line(
                            Mark::Fail,
                            lang.tr(
                                format!("Ce dossier ne peut pas être lu : {error}"),
                                format!("This folder cannot be read: {error}"),
                            ),
                        );
                        self.try_again()?
                    }
                },
            };
            match next {
                Next::Again => {}
                Next::Back => return Ok(Ended::back(exit::OK)),
                Next::Other => {
                    if let Some(ended) = self.open_other()? {
                        return Ok(ended);
                    }
                }
            }
        }
    }

    fn games_folder(&self) -> Result<Option<PathBuf>, CliError> {
        let settings = self.context.settings()?;
        Ok(games::folder(
            &settings.games_dir,
            dirs::home_dir().as_deref(),
        ))
    }

    fn say_folder(&self, dir: &Path) {
        let dir = printable(&dir.to_string_lossy());
        self.say_line(
            Mark::Plain,
            self.lang().tr(
                format!("Dossier des jeux : {dir}"),
                format!("Games folder: {dir}"),
            ),
        );
    }

    fn say_ignored(&self, found: &Found) {
        let count = found.ignored.len();
        if count == 0 {
            return;
        }
        let names = found.ignored.iter().take(NAMED_IGNORED);
        let mut names: Vec<String> = names.map(|name| printable(name)).collect();
        if count > NAMED_IGNORED {
            names.push("…".to_string());
        }
        let names = names.join(", ");
        self.say_line(
            Mark::Plain,
            self.lang().tr(
                format!(
                    "Pas reconnu comme un jeu pris en charge : {count} ({names}). Une archive doit \
                     d'abord être extraite."
                ),
                format!(
                    "Not recognised as a supported game: {count} ({names}). An archive must be \
                     extracted first."
                ),
            ),
        );
    }

    fn try_again(&self) -> Result<Next, dialoguer::Error> {
        let lang = self.lang();
        let lines = [
            lang.tr("Réessayer", "Try again"),
            lang.tr("Autre dossier…", "Another folder…"),
            lang.tr("Retour", "Back"),
        ];
        let prompt = lang.tr("Que faire ?", "What to do?");
        Ok(match self.choose(prompt, &lines, 0)? {
            Some(0) => Next::Again,
            Some(1) => Next::Other,
            _ => Next::Back,
        })
    }

    fn offer_to_create(&self, dir: &Path) -> Result<Next, dialoguer::Error> {
        let lang = self.lang();
        self.say_line(
            Mark::Plain,
            lang.tr(
                "Tes jeux à traduire peuvent être réunis dans un seul dossier, pour les choisir \
                 ici sans écrire leur chemin. Mets-y une copie de chaque jeu, pas l'original.",
                "Your games to translate can be kept in one folder, to choose them here without \
                 typing their path. Put a copy of each game there, not the original.",
            ),
        );
        self.say_folder(dir);
        let lines = [
            lang.tr("Créer ce dossier", "Create this folder"),
            lang.tr("Autre dossier…", "Another folder…"),
            lang.tr("Retour", "Back"),
        ];
        let prompt = lang.tr("Ce dossier n'existe pas.", "This folder does not exist.");
        Ok(match self.choose(prompt, &lines, 0)? {
            Some(0) if self.create(dir) => Next::Again,
            Some(1) => Next::Other,
            _ => Next::Back,
        })
    }

    fn create(&self, dir: &Path) -> bool {
        let lang = self.lang();
        match std::fs::create_dir_all(dir) {
            Ok(()) => {
                self.say_line(Mark::Ok, lang.tr("Dossier créé.", "Folder created."));
                true
            }
            Err(error) => {
                self.say_line(
                    Mark::Fail,
                    lang.tr(
                        format!("Ce dossier ne peut pas être créé : {error}"),
                        format!("This folder cannot be created: {error}"),
                    ),
                );
                false
            }
        }
    }

    /// Open one of the `games`. None: the user has another folder.
    fn pick(&self, games: &[Game]) -> Answer<Ended> {
        let lang = self.lang();
        let projects = match self.all_projects() {
            Ok(projects) => projects,
            Err(error) => {
                say_error(self, &error);
                return Ok(Some(Ended::back(error.exit)));
            }
        };
        let known: Vec<Option<&Project>> = games
            .iter()
            .map(|game| {
                let path = game.path.canonicalize().ok()?;
                projects.iter().find(|project| {
                    let opened = Path::new(&project.game_path).canonicalize();
                    opened.is_ok_and(|opened| opened == path)
                })
            })
            .collect();
        let mut lines: Vec<String> = games
            .iter()
            .zip(&known)
            .map(|(game, project)| {
                let engine = projects::engine_name(game.engine.db_str());
                let mut line = format!("{} · {engine}", printable(&game.name));
                if game.packed {
                    line += &lang.tr(" · à déchiffrer", " · to decrypt");
                }
                if project.is_some() {
                    line += &lang.tr(" · déjà dans les projets", " · already in the projects");
                }
                line
            })
            .collect();
        lines.push(lang.tr("Autre dossier…", "Another folder…"));
        lines.push(lang.tr("Retour", "Back"));
        let prompt = lang.tr("Quel jeu ?", "Which game?");
        let chosen = self.choose(prompt, &lines, 0)?;
        let Some(chosen) = chosen.filter(|chosen| *chosen <= games.len()) else {
            return Ok(Some(Ended::back(exit::OK)));
        };
        let Some(game) = games.get(chosen) else {
            return Ok(None);
        };
        if let Some(project) = known[chosen] {
            let title = projects::project_title(project);
            return self.actions(&(project.id.clone(), title)).map(Some);
        }
        self.open_game(&game.path.to_string_lossy()).map(Some)
    }

    /// A game elsewhere, from its path. None: nothing typed.
    fn open_other(&self) -> Answer<Ended> {
        let typed = self.typed(self.lang().tr(
            "Dossier du jeu (vide : retour)",
            "Game folder (empty: back)",
        ))?;
        if typed.is_empty() {
            return Ok(None);
        }
        let folder = typed_folder(&typed, dirs::home_dir().as_deref());
        self.open_game(&folder).map(Some)
    }

    /// Choose where the games are. Returns the exit code.
    pub(super) fn change_games_folder(&self) -> Result<u8, dialoguer::Error> {
        let lang = self.lang();
        match self.games_folder() {
            Ok(Some(dir)) => self.say_folder(&dir),
            Ok(None) => {}
            Err(error) => {
                say_error(self, &error);
                return Ok(error.exit);
            }
        }
        let dir = loop {
            let typed = self.typed(lang.tr(
                "Nouveau dossier des jeux (vide : ne rien changer)",
                "New games folder (empty: change nothing)",
            ))?;
            if typed.is_empty() {
                return Ok(exit::OK);
            }
            let typed = typed_folder(&typed, dirs::home_dir().as_deref());
            let refused = match std::path::absolute(&typed) {
                Ok(dir) if dir.is_dir() => break dir,
                Ok(dir) if !dir.exists() => {
                    self.say_folder(&dir);
                    let question = lang.tr(
                        "Ce dossier n'existe pas. Le créer ?",
                        "This folder does not exist. Create it?",
                    );
                    if self.yes_or_no(question, true)? && self.create(&dir) {
                        break dir;
                    }
                    continue;
                }
                Ok(_) => lang.tr("Ce n'est pas un dossier.", "This is not a folder."),
                Err(error) => error.to_string(),
            };
            self.say_line(Mark::Fail, refused);
        };
        let saved = self.ask(&["config", "set", "--", "games_dir", &dir.to_string_lossy()]);
        if let Err(error) = saved {
            say_error(self, &error);
            return Ok(error.exit);
        }
        self.say_line(
            Mark::Ok,
            lang.tr(
                "Dossier des jeux enregistré. Les jeux déjà présents dans l'ancien dossier n'ont \
                 pas été déplacés.",
                "Games folder saved. The games already in the former folder were not moved.",
            ),
        );
        self.say_folder(&dir);
        Ok(exit::OK)
    }
}
