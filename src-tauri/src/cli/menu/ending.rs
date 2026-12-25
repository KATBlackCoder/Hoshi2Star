//! The end of a successful export, in the menu: it stays on screen until the
//! user chooses what to do next.

use std::path::Path;

use serde_json::Value;

use super::{Ended, Menu};
use crate::cli::guided::Steps;
use crate::cli::opening;
use crate::cli::output::{exit, Block, Mark};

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
        if opening::folder(folder) {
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
