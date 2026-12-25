//! The page of the browser, from the menu: one server, started by the first
//! opening and stopped with the menu.

use std::sync::Arc;

use super::Menu;
use crate::cli::entries::Entry;
use crate::cli::guided::{say_error, Correcting, Steps};
use crate::cli::output::{exit, Mark};
use crate::cli::runtime;
use crate::cli::web::link::{Waiting, WaitingFor};
use crate::cli::web::{open_page, Screen, Server, Target};

impl Menu<'_> {
    /// "Open in the browser". Returns the exit code.
    pub(super) fn show_page(&self, id: Option<&str>) -> u8 {
        self.open_page(self.context.target(id.map(str::to_string)))
    }

    pub(super) fn open_page(&self, target: Target) -> u8 {
        let mut page = self.page.borrow_mut();
        let server = match page.take() {
            Some(server) => Ok(server),
            None => runtime().and_then(|runtime| {
                runtime.block_on(Server::start(self.context, Arc::clone(&self.link)))
            }),
        };
        match server {
            Ok(server) => {
                open_page(self.context, page.insert(server), target);
                exit::OK
            }
            Err(error) => {
                say_error(self, &error);
                error.exit
            }
        }
    }

    /// A reminder above the main lists.
    pub(super) fn say_page(&self) {
        if self.page.borrow().is_none() {
            return;
        }
        let (lang, entry) = (self.lang(), Entry::Web.named(self.lang()));
        self.say_line(
            Mark::Plain,
            lang.tr(
                format!("La page du navigateur fonctionne. Pour la rouvrir : {entry}."),
                format!("The page of the browser is running. To open it again: {entry}."),
            ),
        );
    }

    /// Whether to leave, although the page can no longer save after that.
    pub(super) fn leaves_page(&self) -> Result<bool, dialoguer::Error> {
        let page = self.page.borrow();
        if !page.as_ref().is_some_and(Server::was_opened) {
            return Ok(true);
        }
        let lang = self.lang();
        self.say_line(
            Mark::Warn,
            lang.tr(
                "La page du navigateur ne pourra plus rien enregistrer après. Ce qui est déjà \
                 enregistré est gardé.",
                "The page of the browser will not be able to save anything after that. What is \
                 already saved is kept.",
            ),
        );
        self.yes_or_no(lang.tr("Quitter ?", "Quit?"), true)
    }

    fn is_page_exporting(&self, id: &str) -> bool {
        let page = self.page.borrow();
        page.as_ref().is_some_and(|page| page.is_exporting(id))
    }

    /// Send the user to a screen of the page. The page says that the terminal
    /// waits, as long as the returned value lives; none if it did not open.
    pub(super) fn send_to_page(&self, id: &str, screen: Screen) -> Option<InPage<'_>> {
        let known = self.known_projects().unwrap_or_default();
        let title = known
            .into_iter()
            .find_map(|project| (project.id == id).then_some(project.title));
        let waiting = self.link.wait_for(Waiting {
            project_id: id.to_string(),
            title: title.unwrap_or_default(),
            screen,
        });
        let target = Target {
            project_id: Some(id.to_string()),
            screen,
        };
        (self.open_page(target.clone()) == exit::OK).then_some(InPage {
            _waiting: waiting,
            target,
        })
    }

    /// Whether to go on after the page; false to stop there.
    pub(super) fn is_back(&self, page: &InPage<'_>) -> Result<bool, dialoguer::Error> {
        let lang = self.lang();
        let lines = [
            lang.tr("Continuer", "Go on"),
            lang.tr("Rouvrir la page", "Open the page again"),
            lang.tr("S'arrêter là", "Stop here"),
        ];
        let id = page.target.project_id.as_deref().unwrap_or_default();
        loop {
            let prompt = lang.tr(
                "Corrige dans la page, puis appuie sur Entrée pour continuer",
                "Correct in the page, then press Enter to go on",
            );
            match self.choose(prompt, &lines, 0)? {
                Some(0) if self.is_page_exporting(id) => self.say_line(
                    Mark::Warn,
                    lang.tr(
                        "La page exporte ce jeu : attends la fin, puis continue.",
                        "The page is exporting this game: wait for the end, then go on.",
                    ),
                ),
                Some(0) => return Ok(true),
                Some(1) => {
                    self.open_page(page.target.clone());
                }
                _ => return Ok(false),
            }
        }
    }

    /// Wait for the lines that prevent the export to be corrected in the page.
    pub(super) fn correct_in_page(&self, id: &str) -> Result<Correcting, dialoguer::Error> {
        let lang = self.lang();
        let Some(page) = self.send_to_page(id, Screen::ToCorrect) else {
            return Ok(Correcting::Refused);
        };
        while self.is_back(&page)? {
            match self.blocked(id) {
                Ok(blocked) if blocked.total == 0 => return Ok(Correcting::Done),
                Ok(blocked) => {
                    let left = lang.lines(blocked.total);
                    self.say_line(
                        Mark::Warn,
                        lang.tr(
                            format!("Reste à corriger : {left}."),
                            format!("Still to correct: {left}."),
                        ),
                    );
                }
                Err(error) => say_error(self, &error),
            }
        }
        Ok(Correcting::Stopped)
    }
}

/// The user is in the page.
pub(super) struct InPage<'a> {
    _waiting: WaitingFor<'a>,
    target: Target,
}
