//! "Correct the lines that block", in the menu: one line at a time, saved by
//! the code of `set`. The verdict is the one of the export, not only of the
//! line: it also knows its neighbours and the same text elsewhere.

use super::Menu;
use crate::cli::guided::{say_error, Steps};
use crate::cli::output::{exit, Block, CliError, Mark};
use crate::cli::segments::{self, one_line, BlockedLine};
use crate::cli::{reasons, runtime};
use crate::commands::project::SegmentEdit;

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
            Ok(blocked) => blocked.lines,
            Err(error) => return failed(written, &error),
        };
        if blocked.is_empty() {
            self.say_line(
                Mark::Ok,
                lang.tr("Aucune ligne à corriger.", "No line to correct."),
            );
            return ended(written, exit::OK);
        }
        let ids: Vec<String> = blocked.iter().map(|line| line.id.clone()).collect();
        'lines: for (index, line_id) in ids.iter().enumerate() {
            let place = lang.tr(
                format!("Ligne {} sur {}", index + 1, ids.len()),
                format!("Line {} of {}", index + 1, ids.len()),
            );
            // Solved by the correction of another one: nothing to ask.
            while let Some(line) = blocked.iter().find(|line| line.id == *line_id) {
                self.show_blocked(&place, line);
                let target = match self.correct_line(line)? {
                    Answer::Written(target) => target,
                    Answer::Skipped => break,
                    Answer::Stopped => break 'lines,
                };
                let edit = SegmentEdit {
                    id: line_id.clone(),
                    target,
                };
                let saved = runtime().and_then(|runtime| {
                    runtime.block_on(segments::write(self.context, id, vec![edit]))
                });
                if let Err(error) = saved {
                    return failed(written, &error);
                }
                written = true;
                blocked = match self.blocked(id) {
                    Ok(blocked) => blocked.lines,
                    Err(error) => return failed(written, &error),
                };
                if blocked.iter().any(|line| line.id == *line_id) {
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
        let left = lang.lines(blocked.len());
        let (exit, mark, text) = if blocked.is_empty() {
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
        Ok(match text.written(&typed) {
            Some(target) => Answer::Written(target),
            None => {
                self.say_line(
                    Mark::Plain,
                    lang.tr("Ligne laissée telle quelle.", "Line left as it is."),
                );
                Answer::Skipped
            }
        })
    }
}

impl BlockedLine {
    /// What must change before the export, in plain words.
    pub fn reasons(&self, lang: crate::cli::output::Lang) -> Vec<String> {
        let critical = self.errors.iter().filter(|error| error.is_critical());
        let reasons: Vec<String> = critical.map(|error| reasons::reason(lang, error)).collect();
        if reasons.is_empty() {
            return vec![lang.tr("Pas encore de traduction.", "No translation yet.")];
        }
        reasons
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
