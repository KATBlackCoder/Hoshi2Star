//! The end of a successful export, in the menu: it stays on screen until the
//! user chooses what to do next.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::{Ended, Menu};
use crate::cli::guided::Steps;
use crate::cli::output::{exit, Block, Mark};
use crate::cli::API_KEY_VARIABLE;

/// A file manager that has not failed by then is open.
const PATIENCE: Duration = Duration::from_millis(1500);

impl Menu<'_> {
    /// Say that the game is ready, from the data of `export`. None: back to
    /// the menu of the game.
    pub(super) fn end(&self, id: &str, title: &str, export: &Value) -> super::Answer<Ended> {
        let lang = self.lang();
        let zip = export["zipPath"].as_str().unwrap_or_default();
        let total = self.ask(&["status", id]).ok().and_then(|status| {
            // The export is refused as long as one is missing.
            status.data["stats"]["totalSegments"].as_i64()
        });
        self.say(Block::Raw(format!("\n  {}\n", "─".repeat(60))));
        self.say(Block::Title(lang.tr(
            format!("Le jeu est traduit : {title}"),
            format!("The game is translated: {title}"),
        )));
        let mut fields = Vec::new();
        if let Some(total) = total {
            let total = lang.number(total);
            fields.push((
                lang.tr("Lignes", "Lines"),
                lang.tr(
                    format!("{total} sur {total}"),
                    format!("{total} of {total}"),
                ),
            ));
        }
        fields.push(("Zip".to_string(), zip.to_string()));
        self.say(Block::Fields(fields));
        if export["unchanged"] == true {
            self.say_line(
                Mark::Ok,
                lang.tr(
                    "Rien de nouveau depuis le dernier zip : celui-ci a le même contenu.",
                    "Nothing new since the last zip: this one has the same content.",
                ),
            );
        } else {
            self.say_line(Mark::Ok, lang.tr("Le zip est prêt.", "The zip is ready."));
        }
        self.say_line(
            Mark::Plain,
            lang.tr(
                "Pour jouer : extrais ce zip dans une copie du jeu, en remplaçant les fichiers.",
                "To play: extract this zip in a copy of the game, replacing the files.",
            ),
        );
        self.say(Block::Raw(format!("  {}\n\n", "─".repeat(60))));

        let lines = [
            lang.tr("Ouvrir le dossier du zip", "Open the folder of the zip"),
            lang.tr("Retour au menu", "Back to the menu"),
            lang.tr("Quitter", "Quit"),
        ];
        let mut default = 0;
        loop {
            let prompt = lang.tr("C'est fini. Et maintenant ?", "All done. What now?");
            match self.choose(prompt, &lines, default)? {
                Some(0) => {
                    self.open_folder(zip);
                    default = 1;
                }
                Some(2) => {
                    return Ok(Some(Ended {
                        code: exit::OK,
                        quit: true,
                    }))
                }
                _ => return Ok(None),
            }
        }
    }

    fn open_folder(&self, zip: &str) {
        let lang = self.lang();
        let folder = Path::new(zip).parent().unwrap_or(Path::new(zip));
        let shown = folder.display();
        if show_in_file_manager(folder) {
            self.say_line(
                Mark::Ok,
                lang.tr(
                    format!("Dossier ouvert : {shown}"),
                    format!("Folder open: {shown}"),
                ),
            );
        } else {
            self.say_line(
                Mark::Warn,
                lang.tr(
                    format!("Impossible d'ouvrir le dossier d'ici. Le voici : {shown}"),
                    format!("The folder cannot be opened from here. It is: {shown}"),
                ),
            );
        }
    }
}

/// Open `folder` in the file manager of the system, without waiting for it to
/// be closed. The folder is an argument: no shell reads it.
fn show_in_file_manager(folder: &Path) -> bool {
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        // Without a screen, it would look for a browser in this terminal.
        let has_screen = ["DISPLAY", "WAYLAND_DISPLAY"]
            .iter()
            .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()));
        if !has_screen {
            return false;
        }
        "xdg-open"
    };
    let mut command = Command::new(program);
    command
        .arg(folder)
        .env_remove(API_KEY_VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Ctrl+C in this terminal is not for it.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    let started = Instant::now();
    while started.elapsed() < PATIENCE {
        match child.try_wait() {
            // The one of Windows also says 1 when all is well.
            Ok(Some(status)) => return status.success() || cfg!(target_os = "windows"),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
    // Still open: its end is waited for elsewhere.
    std::thread::spawn(move || child.wait());
    true
}
