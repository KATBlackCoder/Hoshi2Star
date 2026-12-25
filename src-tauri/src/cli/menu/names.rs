//! "Read the names", in the menu: the names of the game and their
//! translation, which can be corrected through `glossary edit`.

use serde_json::Value;

use super::Menu;
use crate::cli::entries::Entry;
use crate::cli::guided::{say_error, Steps};
use crate::cli::output::{exit, printable, Block, Mark};

/// Names read at a time.
const PAGE: usize = 100;

impl Menu<'_> {
    pub(super) fn names(&self, id: &str) -> Result<u8, dialoguer::Error> {
        let lang = self.lang();
        let (mut first, mut place) = (0, 0);
        loop {
            let (limit, offset) = (PAGE.to_string(), first.to_string());
            let page = [
                "glossary", "list", "--limit", &limit, "--offset", &offset, id,
            ];
            let answer = self.ask(&page);
            let data = match answer {
                Ok(outcome) => outcome.data,
                Err(error) => {
                    say_error(self, &error);
                    return Ok(error.exit);
                }
            };
            let names = data["terms"].as_array().map_or(&[][..], Vec::as_slice);
            if names.is_empty() {
                let entry = Entry::Scan.named(lang);
                self.say_line(
                    Mark::Plain,
                    lang.tr(
                        format!("Aucun nom. Pour les chercher : {entry}."),
                        format!("No name. To look for them: {entry}."),
                    ),
                );
                return Ok(exit::OK);
            }
            let last = first + names.len();
            let total = data["total"].as_u64().unwrap_or(0) as usize;
            let mut lines: Vec<String> = names
                .iter()
                .map(|name| {
                    let target = name["target"].as_str().map_or_else(
                        || lang.tr("(sans traduction)", "(no translation)"),
                        printable,
                    );
                    let count = lang.number(name["count"].as_i64().unwrap_or(0));
                    let source = printable(text(name, "source"));
                    lang.tr(
                        format!("{source} → {target} · {count} fois"),
                        format!("{source} → {target} · {count} times"),
                    )
                })
                .collect();
            let more = last < total;
            if more {
                lines.push(lang.tr("Voir la suite", "Show the rest"));
            }
            lines.push(lang.tr("Retour", "Back"));
            let prompt = lang.tr(
                format!(
                    "Noms {} à {last} sur {total}. Choisis un nom pour le corriger",
                    first + 1
                ),
                format!(
                    "Names {} to {last} of {total}. Choose a name to correct it",
                    first + 1
                ),
            );
            match self.choose(prompt, &lines, place)? {
                Some(chosen) if chosen < names.len() => {
                    place = chosen;
                    self.correct_name(id, &names[chosen])?;
                }
                Some(chosen) if more && chosen == names.len() => {
                    (first, place) = (last, 0);
                }
                _ => return Ok(exit::OK),
            }
        }
    }

    fn correct_name(&self, id: &str, name: &Value) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let (source, current) = (text(name, "source"), text(name, "target"));
        if let Some(example) = name["examples"][0].as_str() {
            let label = lang.tr("Dans le jeu", "In the game");
            self.say(Block::Fields(vec![(label, printable(example))]));
        }
        let shown = printable(source);
        let prompt = lang.tr(
            format!("Traduction de {shown} (vide : laisser)"),
            format!("Translation of {shown} (empty: leave)"),
        );
        let typed = self.typed_over(prompt, current)?;
        let target = typed.trim();
        if target.is_empty() || target == current {
            self.say_line(
                Mark::Plain,
                lang.tr("Nom laissé tel quel.", "Name left as it is."),
            );
            return Ok(());
        }
        let option = format!("--target={target}");
        let answer = self.command(&["glossary", "edit", &option, "--", id, source]);
        // Lines that hold it are counted by the command, and left alone.
        let to_look_at = answer.1.as_ref().is_ok_and(|outcome| {
            let mut warnings = outcome.warnings.iter();
            warnings.any(|warning| warning.code == "lines_already_translated")
        });
        // A required name prevents the export of the lines without it.
        let entry = if name["enforcement"] == "required" {
            Entry::Correct
        } else {
            Entry::PointedOut
        };
        self.print(answer);
        if to_look_at {
            let entry = entry.named(lang);
            self.say_line(
                Mark::Plain,
                lang.tr(
                    format!("Celles qui n'ont pas ce nom sont à relire dans {entry}."),
                    format!("Those without this name are to be read in {entry}."),
                ),
            );
        }
        Ok(())
    }
}

fn text<'a>(name: &'a Value, field: &str) -> &'a str {
    name[field].as_str().unwrap_or_default()
}
