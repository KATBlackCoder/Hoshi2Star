//! One project of the list, in the menu: its game may no longer be there, and
//! it can be removed. Nothing is ever removed without a yes.

use std::path::Path;

use super::{Answer, Ended, Menu};
use crate::cli::entries::Entry;
use crate::cli::guided::{say_error, Steps};
use crate::cli::output::{exit, printable, CliError, Mark};
use crate::cli::{projects, runtime};
use crate::core::projects::delete_project_core;
use crate::domain::types::Project;

/// A project, as the lists show it.
pub(super) struct Known {
    pub id: String,
    pub title: String,
    pub path: String,
}

impl Known {
    /// The projects of the list, with titles that tell them apart.
    pub fn all(projects: &[Project]) -> Vec<Self> {
        let titles = projects::titles(projects);
        projects
            .iter()
            .zip(titles)
            .map(|(project, title)| Self {
                id: project.id.clone(),
                title,
                path: project.game_path.clone(),
            })
            .collect()
    }

    pub fn is_missing(&self) -> bool {
        !Path::new(&self.path).is_dir()
    }
}

impl Menu<'_> {
    /// What can be done with a project, once its game is there.
    pub(super) fn project(&self, project: &Known) -> Result<Ended, dialoguer::Error> {
        let lang = self.lang();
        while project.is_missing() {
            let path = printable(&project.path);
            self.say_line(
                Mark::Warn,
                lang.tr(
                    format!("Dossier du jeu introuvable : {path}"),
                    format!("Game folder not found: {path}"),
                ),
            );
            self.say_line(
                Mark::Plain,
                lang.tr(
                    "Remets-le à sa place, ou branche son disque, puis réessaie. Les traductions \
                     sont gardées.",
                    "Put it back, or connect its disk, then try again. The translations are kept.",
                ),
            );
            let lines = [
                lang.tr("Réessayer", "Try again"),
                Entry::Remove.label(lang),
                lang.tr("Retour", "Back"),
            ];
            let prompt = lang.tr("Que faire ?", "What to do?");
            match self.choose(prompt, &lines, 0)? {
                Some(0) => {}
                Some(1) => {
                    if let Some(ended) = self.remove(project)? {
                        return Ok(ended);
                    }
                }
                _ => return Ok(Ended::back(exit::OK)),
            }
        }
        self.actions(project)
    }

    /// Remove a project after a yes. None: it is still there.
    pub(super) fn remove(&self, project: &Known) -> Answer<Ended> {
        let lang = self.lang();
        let translated = match self.ask(&["status", &project.id]) {
            Ok(status) => {
                let count = |name: &str| status.data["stats"][name].as_i64().unwrap_or(0);
                count("totalSegments") - count("untranslatedCount")
            }
            Err(error) => {
                say_error(self, &error);
                return Ok(None);
            }
        };
        let lines = lang.lines(usize::try_from(translated).unwrap_or(0));
        self.say_line(
            Mark::Warn,
            lang.tr(
                format!(
                    "Perdu pour de bon dans Hoshi2Star : les traductions de ce projet ({lines}), \
                     ses noms traduits, ses options, et la copie des fichiers d'origine du jeu \
                     gardée pour l'export."
                ),
                format!(
                    "Lost for good in Hoshi2Star: the translations of this project ({lines}), its \
                     translated names, its options, and the copy of the original files of the \
                     game kept for the export."
                ),
            ),
        );
        self.say_line(
            Mark::Plain,
            lang.tr(
                "Gardé : le dossier du jeu et le zip (seul le petit fichier .hoshi2star.json est \
                 enlevé), les lignes que tu as corrigées toi-même (mémoire de traduction) et les \
                 noms partagés avec tous les projets.",
                "Kept: the game folder and the zip (only the small file .hoshi2star.json is \
                 removed), the lines you corrected yourself (translation memory), and the names \
                 shared with every project.",
            ),
        );
        let title = printable(&project.title);
        let question = lang.tr(format!("Retirer {title} ?"), format!("Remove {title}?"));
        if !self.yes_or_no(question, false)? {
            self.say_line(Mark::Plain, lang.tr("Projet gardé.", "Project kept."));
            return Ok(None);
        }
        if let Err(error) = self.delete(&project.id) {
            say_error(self, &error);
            return Ok(None);
        }
        self.say_line(
            Mark::Ok,
            lang.tr(
                "Projet retiré. Le dossier du jeu n'a pas été supprimé.",
                "Project removed. The game folder was not deleted.",
            ),
        );
        Ok(Some(Ended::back(exit::OK)))
    }

    fn delete(&self, id: &str) -> Result<(), CliError> {
        runtime()?.block_on(async {
            let state = self.context.state().await?;
            delete_project_core(&state, id)
                .await
                .map_err(|error| self.context.engine_error(error))
        })
    }
}
