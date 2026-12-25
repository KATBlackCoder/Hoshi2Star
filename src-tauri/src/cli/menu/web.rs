//! The page of the browser, from the menu: one server, started by the first
//! opening and stopped with the menu.

use std::cell::Cell;
use std::sync::Arc;

use super::Menu;
use crate::cli::entries::Entry;
use crate::cli::guided::{say_error, Correcting, Steps};
use crate::cli::output::{exit, Mark};
use crate::cli::runtime;
use crate::cli::web::link::{Waiting, WaitingFor};
use crate::cli::web::{open_page, Screen, Server, Target};

impl Menu<'_> {
    /// "Open in the browser", from the list of projects. Returns the exit code.
    pub(super) fn show_page(&self) -> u8 {
        self.open_page(self.context.target(None))
            .err()
            .unwrap_or(exit::OK)
    }

    /// "Read and correct in the browser": the lines to correct if some are
    /// known, else the last line read. Returns the exit code.
    pub(super) fn review(&self, id: &str) -> u8 {
        let mut target = self.context.target(Some(id.to_string()));
        // Not the number of the list: the page may have changed it since.
        let blocked = self.link.blocked().unwrap_or(0);
        if target.screen == Screen::Lines && blocked > 0 {
            target.screen = Screen::ToCorrect;
        }
        let opened = self.open_page(target);
        if opened != Ok(true) {
            let (lang, entry) = (self.lang(), Entry::Here.named(self.lang()));
            self.say_line(
                Mark::Plain,
                lang.tr(
                    format!("Sans navigateur : {entry}."),
                    format!("Without a browser: {entry}."),
                ),
            );
        }
        opened.err().unwrap_or(exit::OK)
    }

    /// Whether the browser opened: its address is given otherwise. The error is
    /// an exit code, already explained.
    pub(super) fn open_page(&self, target: Target) -> Result<bool, u8> {
        let mut page = self.page.borrow_mut();
        let server = match page.take() {
            Some(server) => Ok(server),
            None => runtime().and_then(|runtime| {
                runtime.block_on(Server::start(self.context, Arc::clone(&self.link)))
            }),
        };
        match server {
            Ok(server) => Ok(open_page(self.context, page.insert(server), target)),
            Err(error) => {
                say_error(self, &error);
                Err(error.exit)
            }
        }
    }

    /// A reminder above the main lists, with their entry that opens the page.
    pub(super) fn say_page(&self, entry: Entry) {
        if self.page.borrow().is_none() {
            return;
        }
        let (lang, entry) = (self.lang(), entry.named(self.lang()));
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
        let is_open = self.open_page(target.clone()).ok()?;
        Some(InPage {
            _waiting: waiting,
            target,
            is_open: Cell::new(is_open),
        })
    }

    /// Wait for the user, who is in the page. If the browser did not open, they
    /// may use the address, or correct here.
    pub(super) fn is_back(&self, page: &InPage<'_>) -> Result<Back, dialoguer::Error> {
        let lang = self.lang();
        let id = page.target.project_id.as_deref().unwrap_or_default();
        let go_on = lang.tr("Continuer", "Go on");
        let again = lang.tr("Rouvrir la page", "Open the page again");
        let stop = lang.tr("S'arrêter là", "Stop here");
        loop {
            let (prompt, lines) = if page.is_open.get() {
                (
                    lang.tr(
                        "Corrige dans la page, puis appuie sur Entrée pour continuer",
                        "Correct in the page, then press Enter to go on",
                    ),
                    vec![go_on.clone(), again.clone(), stop.clone()],
                )
            } else {
                (
                    lang.tr(
                        "Le navigateur ne s'est pas ouvert. Que faire ?",
                        "The browser did not open. What to do?",
                    ),
                    vec![
                        lang.tr("Corriger ici", "Correct here"),
                        lang.tr(
                            "Continuer : j'ai corrigé avec cette adresse",
                            "Go on: I corrected with this address",
                        ),
                        lang.tr("Donner une nouvelle adresse", "Give another address"),
                        stop.clone(),
                    ],
                )
            };
            let mut chosen = self.choose(prompt, &lines, 0)?;
            if !page.is_open.get() {
                if chosen == Some(0) {
                    return Ok(Back::Here);
                }
                chosen = chosen.map(|chosen| chosen - 1);
            }
            match chosen {
                Some(0) if self.is_page_exporting(id) => self.say_line(
                    Mark::Warn,
                    lang.tr(
                        "La page exporte ce jeu : attends la fin, puis continue.",
                        "The page is exporting this game: wait for the end, then go on.",
                    ),
                ),
                Some(0) => return Ok(Back::GoOn),
                Some(1) => {
                    let is_open = self.open_page(page.target.clone());
                    page.is_open.set(is_open == Ok(true));
                }
                _ => return Ok(Back::Stop),
            }
        }
    }

    /// Wait for the lines that prevent the export to be corrected in the page.
    pub(super) fn correct_in_page(&self, id: &str) -> Result<Correcting, dialoguer::Error> {
        let lang = self.lang();
        let Some(page) = self.send_to_page(id, Screen::ToCorrect) else {
            let question = lang.tr("Corriger ces lignes ici ?", "Correct these lines here?");
            let is_done = self.yes_or_no(question, true)? && self.correct_lines(id)?.written;
            return Ok(if is_done {
                Correcting::Done
            } else {
                Correcting::Refused
            });
        };
        loop {
            match self.is_back(&page)? {
                Back::GoOn => {}
                Back::Here if self.correct_lines(id)?.written => return Ok(Correcting::Done),
                Back::Here | Back::Stop => return Ok(Correcting::Stopped),
            }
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
    }
}

/// The user is in the page.
pub(super) struct InPage<'a> {
    _waiting: WaitingFor<'a>,
    target: Target,
    is_open: Cell<bool>,
}

/// What the user does after the page.
pub(super) enum Back {
    GoOn,
    /// Correct in the terminal: the browser did not open.
    Here,
    Stop,
}
