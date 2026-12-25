//! "Read the names", in the menu: the short list of the names of the game,
//! to correct one, add one or remove one, and the question about those that
//! contradict each other. Every change is a command of `glossary`.

use serde_json::Value;

use super::Menu;
use crate::cli::entries::Entry;
use crate::cli::guided::{say_error, Steps};
use crate::cli::output::{exit, printable, Block, CliError, Mark};

/// Names read at a time.
const PAGE: usize = 100;
/// Contradictions shown at a time: the next ones come once these are settled.
const PAIRS: usize = 10;

impl Menu<'_> {
    pub(super) fn names(&self, id: &str) -> Result<u8, dialoguer::Error> {
        let lang = self.lang();
        let (mut first, mut place) = (0, 0);
        loop {
            let data = match self.list_names(id, PAGE, first) {
                Ok(data) => data,
                Err(error) => {
                    say_error(self, &error);
                    return Ok(error.exit);
                }
            };
            let names = array(&data, "terms");
            if names.is_empty() && first > 0 {
                // The last name of the last page was removed.
                (first, place) = (0, 0);
                continue;
            }
            let last = first + names.len();
            let total = data["total"].as_u64().unwrap_or(0) as usize;
            let mut lines: Vec<String> = names.iter().map(|name| self.name_line(name)).collect();
            let more = last < total;
            if more {
                lines.push(lang.tr("Voir la suite", "Show the rest"));
            }
            lines.push(lang.tr("Ajouter un nom…", "Add a name…"));
            lines.push(lang.tr("Retour", "Back"));
            let prompt = if names.is_empty() {
                let entry = Entry::Scan.named(lang);
                lang.tr(
                    format!("Aucun nom. Pour les chercher : {entry}"),
                    format!("No name. To look for them: {entry}"),
                )
            } else {
                lang.tr(
                    format!(
                        "Noms {} à {last} sur {total}. Choisis un nom pour le corriger ou le retirer",
                        first + 1
                    ),
                    format!(
                        "Names {} to {last} of {total}. Choose a name to correct or remove it",
                        first + 1
                    ),
                )
            };
            let Some(chosen) = self.choose(prompt, &lines, place)? else {
                return Ok(exit::OK);
            };
            match chosen.checked_sub(names.len()) {
                None => {
                    place = chosen;
                    self.change_name(id, &names[chosen])?;
                }
                Some(0) if more => (first, place) = (last, 0),
                Some(entry) if entry == usize::from(more) => self.add_name(id)?,
                Some(_) => return Ok(exit::OK),
            }
        }
    }

    fn list_names(&self, id: &str, limit: usize, offset: usize) -> Result<Value, CliError> {
        let (limit, offset) = (limit.to_string(), offset.to_string());
        let page = [
            "glossary", "list", "--limit", &limit, "--offset", &offset, id,
        ];
        Ok(self.ask(&page)?.data)
    }

    /// `リン → Rin · 12 lines`, set back under the name it is linked to.
    fn name_line(&self, name: &Value) -> String {
        let lang = self.lang();
        let target = name["target"].as_str().map_or_else(
            || lang.tr("(sans traduction)", "(no translation)"),
            printable,
        );
        let source = printable(text(name, "source"));
        let lines = lang.lines(name["lines"].as_u64().unwrap_or(0) as usize);
        let linked = if name["linkedTo"].is_string() {
            "└ "
        } else {
            ""
        };
        format!("{linked}{source} → {target} · {lines}")
    }

    fn change_name(&self, id: &str, name: &Value) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let lines = [
            lang.tr("Corriger la traduction", "Correct the translation"),
            lang.tr("Retirer ce nom", "Remove this name"),
            lang.tr("Retour", "Back"),
        ];
        match self.choose(self.name_line(name), &lines, 0)? {
            Some(0) => self.correct_name(id, name),
            Some(1) => self.remove_name(id, text(name, "source")),
            _ => Ok(()),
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
        self.save_name(id, &["glossary", "edit", &option, "--", id, source])
    }

    fn add_name(&self, id: &str) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let source = self.typed(lang.tr(
            "Nom, écrit comme dans le jeu (vide : retour)",
            "Name, written as in the game (empty: back)",
        ))?;
        if source.is_empty() {
            return Ok(());
        }
        let shown = printable(&source);
        let target = self.typed(lang.tr(
            format!("Traduction de {shown} (vide : retour)"),
            format!("Translation of {shown} (empty: back)"),
        ))?;
        if target.is_empty() {
            return Ok(());
        }
        self.save_name(id, &["glossary", "add", "--", id, &source, &target])
    }

    /// Run the command that writes a name, then offer to translate again the
    /// lines that do not follow it.
    fn save_name(&self, id: &str, command: &[&str]) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let answer = self.command(command);
        let saved = answer.1.as_ref().ok().map(|outcome| outcome.data.clone());
        self.print(answer);
        let Some(saved) = saved else {
            return Ok(());
        };
        let count = |field: &str| saved[field].as_u64().unwrap_or(0) as usize;
        let (outdated, protected) = (count("linesToRedo"), count("linesProtected"));
        if protected > 0 {
            let lines = lang.lines(protected);
            self.say_line(
                Mark::Plain,
                lang.tr(
                    format!(
                        "Sans ce nom, mais peut-être écrites à la main : {lines}. Elles ne seront \
                         pas retraduites."
                    ),
                    format!(
                        "Without this name, but maybe written by hand: {lines}. They will not be \
                         translated again."
                    ),
                ),
            );
        }
        if outdated == 0 {
            return Ok(());
        }
        let target = printable(text(&saved["term"], "target"));
        let lines = lang.lines(outdated);
        let question = lang.tr(
            format!("Déjà traduites sans « {target} » : {lines}. Les retraduire maintenant ?"),
            format!("Already translated without \"{target}\": {lines}. Translate them again now?"),
        );
        if self.yes_or_no(question, false)? {
            if Steps::server_ready(self)?.is_ok() {
                let again = format!("--again={}", text(&saved["term"], "source"));
                self.run(&["translate", &again, id]);
            }
            return Ok(());
        }
        // A required name prevents the export of the lines without it.
        let entry = if saved["term"]["enforcement"] == "required" {
            Entry::Correct
        } else {
            Entry::PointedOut
        };
        let entry = entry.named(lang);
        self.say_line(
            Mark::Plain,
            lang.tr(
                format!("Laissées telles quelles. Pour les relire : {entry}."),
                format!("Left as they are. To read them: {entry}."),
            ),
        );
        Ok(())
    }

    fn remove_name(&self, id: &str, source: &str) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let shown = printable(source);
        self.say_line(
            Mark::Warn,
            lang.tr(
                format!(
                    "{shown} ne servira plus, dans aucun de tes jeux. Les lignes déjà traduites ne \
                     changent pas. L'ajouter de nouveau le remet en service."
                ),
                format!(
                    "{shown} will no longer be used, in any of your games. The lines already \
                     translated do not change. Adding it again brings it back."
                ),
            ),
        );
        let question = lang.tr(format!("Retirer {shown} ?"), format!("Remove {shown}?"));
        if self.yes_or_no(question, false)? {
            self.print(self.command(&["glossary", "archive", "--", id, source]));
        }
        Ok(())
    }

    /// Show the names that contradict each other, until they are corrected or
    /// accepted. False to stop there.
    pub(super) fn names_agree(&self, id: &str) -> Result<Result<bool, u8>, dialoguer::Error> {
        let lang = self.lang();
        loop {
            let data = match self.list_names(id, 1, 0) {
                Ok(data) => data,
                Err(error) => {
                    say_error(self, &error);
                    return Ok(Err(error.exit));
                }
            };
            let pairs = array(&data, "contradictions");
            if pairs.is_empty() {
                return Ok(Ok(true));
            }
            self.say(Block::Title(
                lang.tr("Des noms se contredisent", "Names contradict each other"),
            ));
            let mut names: Vec<&Value> = Vec::new();
            for pair in pairs.iter().take(PAIRS) {
                let (name, inside) = (&pair["name"], &pair["inside"]);
                let said = |name: &Value| {
                    let field = |field| printable(text(name, field));
                    format!("{} → {}", field("source"), field("target"))
                };
                self.say_line(Mark::Warn, format!("{} / {}", said(inside), said(name)));
                for name in [inside, name] {
                    if !names.iter().any(|known| known["id"] == name["id"]) {
                        names.push(name);
                    }
                }
            }
            if let Some(hidden @ 1..) = pairs.len().checked_sub(PAIRS) {
                let hidden = lang.number(hidden as i64);
                self.say_line(
                    Mark::Plain,
                    lang.tr(
                        format!("… et {hidden} de plus."),
                        format!("… and {hidden} more."),
                    ),
                );
            }
            let mut lines: Vec<String> = names
                .iter()
                .map(|name| {
                    let (source, target) = (text(name, "source"), text(name, "target"));
                    lang.tr(
                        format!("Corriger {source} → {target}"),
                        format!("Correct {source} → {target}"),
                    )
                })
                .collect();
            lines.push(lang.tr("Continuer ainsi", "Go on like this"));
            lines.push(lang.tr("Retour", "Back"));
            let question = lang.tr(
                "Le même nom aurait deux traductions dans le jeu. Que faire ?",
                "The same name would have two translations in the game. What to do?",
            );
            match self.choose(question, &lines, 0)? {
                Some(chosen) if chosen < names.len() => self.correct_name(id, names[chosen])?,
                Some(chosen) if chosen == names.len() => return Ok(Ok(true)),
                _ => return Ok(Ok(false)),
            }
        }
    }
}

fn text<'a>(name: &'a Value, field: &str) -> &'a str {
    name[field].as_str().unwrap_or_default()
}

fn array<'a>(data: &'a Value, field: &str) -> &'a [Value] {
    data[field].as_array().map_or(&[], Vec::as_slice)
}
