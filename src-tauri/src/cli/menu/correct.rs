//! Lines that block or are pointed out, in the menu: corrected one at a time, saved by
//! the code of `set`. The verdict is the one of the export, not only of the
//! line: it also knows its neighbours and the same text elsewhere.

use super::Menu;
use crate::cli::entries::Entry;
use crate::cli::guided::{say_error, Steps};
use crate::cli::output::{exit, Block, CliError, Mark};
use crate::cli::quality::is_critical;
use crate::cli::segments::{self, one_line, BlockedLine};
use crate::cli::web::{Screen, Target};
use crate::cli::{reasons, runtime};
use crate::core::segments::{SegmentEdit, EXPORT_RUNNING};

/// Lines pointed out shown at a time.
const PAGE: usize = 8;

/// How the corrections ended.
pub(super) struct Corrected {
    /// At least one line was written.
    pub written: bool,
    pub exit: u8,
}

/// What the user did with one line.
enum Answer {
    Written(String),
    Skipped,
    Stopped,
}

impl Menu<'_> {
    pub(super) fn correct_lines(&self, id: &str) -> Result<Corrected, dialoguer::Error> {
        let lang = self.lang();
        let mut written = false;
        let ended = |written, exit| Ok(Corrected { written, exit });
        let failed = |written, error: &CliError| {
            say_error(self, error);
            ended(written, error.exit)
        };
        let mut blocked = match self.blocked(id) {
            Ok(blocked) => blocked,
            Err(error) => return failed(written, &error),
        };
        if blocked.lines.is_empty() {
            self.say_line(
                Mark::Ok,
                lang.tr("Aucune ligne à corriger.", "No line to correct."),
            );
            return ended(written, exit::OK);
        }
        let ids: Vec<String> = blocked.lines.iter().map(|line| line.id.clone()).collect();
        'lines: for (index, line_id) in ids.iter().enumerate() {
            let place = lang.tr(
                format!("Ligne {} sur {}", index + 1, ids.len()),
                format!("Line {} of {}", index + 1, ids.len()),
            );
            // Solved by the correction of another one: nothing to ask.
            while let Some(line) = blocked.lines.iter().find(|line| line.id == *line_id) {
                self.show_blocked(&place, line);
                let target = match self.correct_line(line)? {
                    Answer::Written(target) => target,
                    Answer::Skipped => break,
                    Answer::Stopped => break 'lines,
                };
                match self.write(id, line_id, target)? {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(error) => return failed(written, &error),
                }
                written = true;
                blocked = match self.blocked(id) {
                    Ok(blocked) => blocked,
                    Err(error) => return failed(written, &error),
                };
                if blocked.lines.iter().any(|line| line.id == *line_id) {
                    self.say_line(
                        Mark::Warn,
                        lang.tr(
                            "Enregistré, mais cette ligne bloque encore.",
                            "Saved, but this line still blocks.",
                        ),
                    );
                } else {
                    self.say_line(
                        Mark::Ok,
                        lang.tr(
                            "Enregistré : cette ligne ne bloque plus.",
                            "Saved: this line no longer blocks.",
                        ),
                    );
                }
            }
        }
        let left = lang.lines(blocked.total);
        let (exit, mark, text) = if blocked.lines.is_empty() {
            let text = lang.tr(
                "Plus aucune ligne ne bloque l'export.",
                "No line blocks the export any more.",
            );
            (exit::OK, Mark::Ok, text)
        } else {
            let text = lang.tr(
                format!("Bloque encore l'export : {left}."),
                format!("Still blocking the export: {left}."),
            );
            (exit::TO_REVIEW, Mark::Warn, text)
        };
        self.say_line(mark, text);
        ended(written, exit)
    }

    fn show_blocked(&self, place: &str, line: &BlockedLine) {
        let lang = self.lang();
        self.say(Block::Title(place.to_string()));
        let mut fields = vec![(lang.tr("Texte du jeu", "Game text"), one_line(&line.source))];
        if !line.target.trim().is_empty() {
            let name = lang.tr("Traduction", "Translation");
            fields.push((name, one_line(&line.target)));
        }
        self.say(Block::Fields(fields));
        for reason in line.reasons(lang) {
            self.say_line(Mark::Fail, reason);
        }
    }

    fn correct_line(&self, line: &BlockedLine) -> Result<Answer, dialoguer::Error> {
        let lang = self.lang();
        let lines = [
            lang.tr("Écrire la traduction", "Write the translation"),
            lang.tr("Passer cette ligne", "Skip this line"),
            lang.tr("Arrêter les corrections", "Stop correcting"),
        ];
        let prompt = lang.tr("Que faire de cette ligne ?", "What to do with this line?");
        match self.choose(prompt, &lines, 0)? {
            Some(0) => {}
            Some(2) => return Ok(Answer::Stopped),
            _ => return Ok(Answer::Skipped),
        }
        Ok(self
            .typed_translation(line)?
            .map_or(Answer::Skipped, Answer::Written))
    }

    /// Another translation for `line`; none if it is left as it is.
    fn typed_translation(&self, line: &BlockedLine) -> super::Answer<String> {
        let lang = self.lang();
        let text = Text::of(line);
        let mut typed = Vec::new();
        if text.current.len() == 1 {
            let prompt = lang.tr("Traduction (vide : passer)", "Translation (empty: skip)");
            typed.push(self.typed_over(prompt, &text.current[0])?);
        } else {
            let count = text.current.len();
            self.say_line(
                Mark::Plain,
                lang.tr(
                    format!("Ce texte a {count} lignes : écris-les l'une après l'autre."),
                    format!("This text has {count} lines: write them one after the other."),
                ),
            );
            for (index, current) in text.current.iter().enumerate() {
                let prompt = lang.tr(
                    format!("Ligne {} sur {count} du texte", index + 1),
                    format!("Line {} of {count} of the text", index + 1),
                );
                typed.push(self.typed_over(prompt, current)?);
            }
        }
        let target = text.written(&typed);
        if target.is_none() {
            self.say_line(
                Mark::Plain,
                lang.tr("Ligne laissée telle quelle.", "Line left as it is."),
            );
        }
        Ok(target)
    }

    /// Save a translation, by the code of `set`. During an export, what was
    /// typed is kept until it can be saved: false if the user gives it up.
    fn write(
        &self,
        id: &str,
        line_id: &str,
        target: String,
    ) -> Result<Result<bool, CliError>, dialoguer::Error> {
        let lang = self.lang();
        let edit = SegmentEdit {
            id: line_id.to_string(),
            target,
            expected: None,
        };
        loop {
            let written = runtime().and_then(|runtime| {
                runtime.block_on(segments::write(self.context, id, vec![edit.clone()]))
            });
            let error = match written {
                Ok(_) => return Ok(Ok(true)),
                Err(error) if error.code == EXPORT_RUNNING => error,
                Err(error) => return Ok(Err(error)),
            };
            say_error(self, &error);
            let lines = [
                lang.tr("Enregistrer maintenant", "Save now"),
                lang.tr("Laisser la ligne telle quelle", "Leave the line as it is"),
            ];
            let prompt = lang.tr("Que faire de ton texte ?", "What to do with your text?");
            if self.choose(prompt, &lines, 0)? != Some(0) {
                return Ok(Ok(false));
            }
        }
    }

    /// The lines pointed out without preventing the export, a page at a time:
    /// each one can be corrected, or left. Returns the exit code.
    pub(super) fn pointed_out(&self, id: &str) -> Result<u8, dialoguer::Error> {
        let lang = self.lang();
        let mut first = 0;
        loop {
            let lines = match self.blocked(id) {
                Ok(blocked) => blocked.pointed_out,
                Err(error) => {
                    say_error(self, &error);
                    return Ok(error.exit);
                }
            };
            if lines.is_empty() {
                self.say_line(
                    Mark::Ok,
                    lang.tr("Aucune ligne signalée.", "No line pointed out."),
                );
                return Ok(exit::OK);
            }
            // The last page may have been emptied by the corrections.
            if first >= lines.len() {
                first = (lines.len() - 1) / PAGE * PAGE;
            }
            let last = lines.len().min(first + PAGE);
            let page = &lines[first..last];
            let count = lines.len();
            self.say(Block::Title(lang.tr(
                format!("Lignes signalées {} à {last} sur {count}", first + 1),
                format!("Lines pointed out {} to {last} of {count}", first + 1),
            )));
            for line in page {
                let mut texts = vec![(Mark::Plain, one_line(&line.target))];
                texts.extend(
                    line.reasons(lang)
                        .into_iter()
                        .map(|text| (Mark::Warn, text)),
                );
                self.say(Block::Entry {
                    title: one_line(&line.source),
                    lines: texts,
                });
            }
            let mut choices: Vec<String> = page
                .iter()
                .map(|line| {
                    let source = one_line(&line.source);
                    lang.tr(format!("Corriger {source}"), format!("Correct {source}"))
                })
                .collect();
            let more = last < count;
            if more {
                choices.push(lang.tr("Voir la suite", "Show the rest"));
            }
            choices.push(lang.tr("Voir dans le navigateur", "Show in the browser"));
            choices.push(lang.tr("Garder ces lignes, retour", "Keep these lines, back"));
            let (page_entry, back) = (choices.len() - 2, choices.len() - 1);
            let default = if more { page.len() } else { back };
            let prompt = lang.tr(
                "Elles ne bloquent pas l'export. En corriger une ?",
                "They do not block the export. Correct one?",
            );
            match self.choose(prompt, &choices, default)? {
                Some(chosen) if chosen < page.len() => {
                    if let Err(error) = self.correct_pointed_out(id, &page[chosen])? {
                        say_error(self, &error);
                        return Ok(error.exit);
                    }
                }
                Some(chosen) if more && chosen == page.len() => first = last,
                Some(chosen) if chosen == page_entry => {
                    let _ = self.open_page(Target {
                        project_id: Some(id.to_string()),
                        screen: Screen::PointedOut,
                    });
                }
                _ => return Ok(exit::OK),
            }
        }
    }

    /// Correct one line, then say what the control now thinks of it.
    fn correct_pointed_out(
        &self,
        id: &str,
        line: &BlockedLine,
    ) -> Result<Result<(), CliError>, dialoguer::Error> {
        let lang = self.lang();
        let Some(target) = self.typed_translation(line)? else {
            return Ok(Ok(()));
        };
        match self.write(id, &line.id, target)? {
            Ok(true) => {}
            Ok(false) => return Ok(Ok(())),
            Err(error) => return Ok(Err(error)),
        }
        let after = match self.blocked(id) {
            Ok(after) => after,
            Err(error) => return Ok(Err(error)),
        };
        let same = |other: &&BlockedLine| other.id == line.id;
        let (mark, text, reasons) = if let Some(line) = after.lines.iter().find(same) {
            let text = lang.tr(
                format!(
                    "Enregistré, mais cette ligne bloque maintenant l'export. Pour la reprendre : {}.",
                    Entry::Correct.named(lang)
                ),
                format!(
                    "Saved, but this line now blocks the export. To correct it again: {}.",
                    Entry::Correct.named(lang)
                ),
            );
            (Mark::Fail, text, line.reasons(lang))
        } else if let Some(line) = after.pointed_out.iter().find(same) {
            let text = lang.tr(
                "Enregistré. Cette ligne est encore signalée, sans bloquer l'export :",
                "Saved. This line is still pointed out, without blocking the export:",
            );
            (Mark::Warn, text, line.reasons(lang))
        } else {
            let text = lang.tr(
                "Enregistré : cette ligne n'est plus signalée.",
                "Saved: this line is no longer pointed out.",
            );
            (Mark::Ok, text, Vec::new())
        };
        self.say_line(mark, text);
        for reason in reasons {
            self.say_line(Mark::Plain, reason);
        }
        Ok(Ok(()))
    }
}

impl BlockedLine {
    /// What is wrong, in plain words: only what must change before the
    /// export if there is such an error.
    pub fn reasons(&self, lang: crate::cli::output::Lang) -> Vec<String> {
        if self.errors.is_empty() {
            return vec![lang.tr("Pas encore de traduction.", "No translation yet.")];
        }
        let blocks = is_critical(&self.errors);
        let errors = self.errors.iter();
        errors
            .filter(|error| error.is_critical() || !blocks)
            .map(|error| reasons::reason(lang, error))
            .collect()
    }
}

/// A translation to write, line by line: a line break cannot be typed in a
/// prompt, and a mark standing for it could be a code of the game.
struct Text {
    /// As many as in the game, or in the translation if it has more.
    current: Vec<String>,
    line_break: &'static str,
}

impl Text {
    fn of(line: &BlockedLine) -> Self {
        // Control characters would give orders to the terminal.
        let clean =
            |text: &str| -> String { text.chars().filter(|sign| !sign.is_control()).collect() };
        let source = line.source.trim_end().split('\n').count();
        let mut current: Vec<String> = line.target.trim_end().split('\n').map(clean).collect();
        current.resize(current.len().max(source), String::new());
        Self {
            current,
            line_break: if line.source.contains("\r\n") {
                "\r\n"
            } else {
                "\n"
            },
        }
    }

    /// The whole text, or none if it is empty or as before.
    fn written(&self, typed: &[String]) -> Option<String> {
        if typed.iter().all(|line| line.trim().is_empty()) || typed == self.current.as_slice() {
            return None;
        }
        let kept = typed.iter().rposition(|line| !line.trim().is_empty())?;
        Some(typed[..=kept].join(self.line_break))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(source: &str, target: &str) -> Text {
        Text::of(&BlockedLine {
            id: String::new(),
            source: source.to_string(),
            target: target.to_string(),
            errors: Vec::new(),
        })
    }

    fn typed(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| line.to_string()).collect()
    }

    #[test]
    fn a_text_is_typed_line_by_line() {
        let one = text("犬", "Chien");
        assert_eq!(one.current, ["Chien"]);
        assert_eq!(one.written(&typed(&["  Le chien"])).unwrap(), "  Le chien");
        // As before, or emptied: nothing to write.
        assert_eq!(one.written(&typed(&["Chien"])), None);
        assert_eq!(one.written(&typed(&[" "])), None);

        let three = text("犬\n\n猫", "");
        assert_eq!(three.current, ["", "", ""]);
        let written = three.written(&typed(&["Chien", "", "Chat"]));
        assert_eq!(written.unwrap(), "Chien\n\nChat");
        assert_eq!(three.written(&typed(&["Chien", "", ""])).unwrap(), "Chien");

        let windows = text("犬\r\n猫\r\n", "Un\u{1b}[2J chien");
        assert_eq!(windows.current, ["Un[2J chien", ""]);
        let written = windows.written(&typed(&["Chien", "Chat"]));
        assert_eq!(written.unwrap(), "Chien\r\nChat");
    }
}
