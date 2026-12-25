//! What a command answers, and how it is printed: readable text for a person,
//! or one JSON object on stdout for a program (CL-D3).
//!
//! Progress, notices and readable errors go to stderr. JSON keys and codes are
//! never translated.

use std::io::{IsTerminal, Write};
use std::sync::{Arc, Mutex, PoisonError};

use console::{measure_text_width, truncate_str, Style, Term};
use indicatif::ProgressBar;
use serde_json::{json, Value};

pub mod exit {
    pub const OK: u8 = 0;
    pub const ERROR: u8 = 1;
    pub const USAGE: u8 = 2;
    /// The translation ended with failed segments or segments to review.
    pub const TO_REVIEW: u8 = 3;
    pub const EXPORT_REFUSED: u8 = 4;
    pub const PROVIDER_UNAVAILABLE: u8 = 5;
    pub const BUSY: u8 = 6;
    pub const INTERRUPTED: u8 = 130;
}

/// Language of the readable text (setting `language`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    pub fn from_setting(language: &str) -> Self {
        if language == "en" {
            Self::En
        } else {
            Self::Fr
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
        }
    }

    pub fn tr(self, fr: impl Into<String>, en: impl Into<String>) -> String {
        match self {
            Self::Fr => fr.into(),
            Self::En => en.into(),
        }
    }

    /// `1 ligne`, `12 lignes`: the number and its words, `(one, several)`.
    pub fn count(self, count: usize, fr: (&str, &str), en: (&str, &str)) -> String {
        let words = match (self, count) {
            (Self::Fr, 0 | 1) => fr.0,
            (Self::Fr, _) => fr.1,
            (Self::En, 1) => en.0,
            (Self::En, _) => en.1,
        };
        format!("{} {words}", self.number(count as i64))
    }

    /// `1 ligne`, `12 lines`.
    pub fn lines(self, count: usize) -> String {
        self.count(count, ("ligne", "lignes"), ("line", "lines"))
    }

    /// `12 345` or `12,345`.
    pub fn number(self, value: i64) -> String {
        let digits = value.unsigned_abs().to_string();
        let separator = match self {
            Self::Fr => '\u{a0}',
            Self::En => ',',
        };
        let mut text = String::new();
        if value < 0 {
            text.push('-');
        }
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index).is_multiple_of(3) {
                text.push(separator);
            }
            text.push(digit);
        }
        text
    }
}

/// Meaning of a line. Always shown as a symbol, never as a colour alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Plain,
    Ok,
    Warn,
    Fail,
}

/// Readable text, laid out by [`Ui`].
#[derive(Debug, Clone)]
pub enum Block {
    Title(String),
    Fields(Vec<(String, String)>),
    /// A bar, laid out as a field.
    Progress(String, i64),
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Line(Mark, String),
    /// Several results on one line.
    Marks(Vec<(Mark, String)>),
    /// One item of a list whose texts are too long for a table.
    Entry {
        title: String,
        lines: Vec<(Mark, String)>,
    },
    /// Printed as it is (help).
    Raw(String),
}

#[derive(Debug, Clone)]
pub struct Notice {
    pub code: &'static str,
    pub message: String,
}

/// The answer of a command that did its work.
#[derive(Debug)]
pub struct Outcome {
    pub exit: u8,
    pub data: Value,
    pub text: Vec<Block>,
    pub warnings: Vec<Notice>,
    /// Useful next commands, without the program name.
    pub next: Vec<String>,
}

impl Outcome {
    pub fn new(data: Value) -> Self {
        Self {
            exit: exit::OK,
            data,
            text: Vec::new(),
            warnings: Vec::new(),
            next: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.text.push(Block::Title(title.into()));
        self
    }

    pub fn fields(mut self, fields: Vec<(String, String)>) -> Self {
        self.text.push(Block::Fields(fields));
        self
    }

    pub fn progress(mut self, name: impl Into<String>, percent: i64) -> Self {
        self.text.push(Block::Progress(name.into(), percent));
        self
    }

    pub fn marks(mut self, marks: Vec<(Mark, String)>) -> Self {
        self.text.push(Block::Marks(marks));
        self
    }

    pub fn table(mut self, headers: Vec<String>, rows: Vec<Vec<String>>) -> Self {
        self.text.push(Block::Table { headers, rows });
        self
    }

    pub fn line(mut self, mark: Mark, line: impl Into<String>) -> Self {
        self.text.push(Block::Line(mark, line.into()));
        self
    }

    pub fn entry(mut self, title: impl Into<String>, lines: Vec<(Mark, String)>) -> Self {
        self.text.push(Block::Entry {
            title: title.into(),
            lines,
        });
        self
    }

    pub fn warn(&mut self, code: &'static str, message: impl Into<String>) {
        self.warnings.push(Notice {
            code,
            message: message.into(),
        });
    }

    pub fn next(mut self, command: impl Into<String>) -> Self {
        self.next.push(command.into());
        self
    }
}

/// A command that could not do its work.
#[derive(Debug)]
pub struct CliError {
    pub exit: u8,
    pub code: &'static str,
    pub message: String,
    pub hint: Option<String>,
    /// Boxed: errors travel in every result.
    pub details: Option<Box<Value>>,
    /// Readable text shown before the message.
    pub text: Vec<Block>,
}

impl CliError {
    pub fn new(exit: u8, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            exit,
            code,
            message: message.into(),
            hint: None,
            details: None,
            text: Vec::new(),
        }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn details(mut self, details: Value) -> Self {
        self.details = Some(Box::new(details));
        self
    }
}

pub type CommandResult = Result<Outcome, CliError>;

/// Width of the names of fields, so that successive blocks line up.
const NAME_WIDTH: usize = 16;
const BAR_WIDTH: usize = 32;
/// A column is never made narrower to fit the terminal.
const MIN_COLUMN: usize = 12;

/// Where a text goes: each stream has its own colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stream {
    Out,
    Err,
}

/// `CLICOLOR_FORCE` asks for colours outside a terminal; `NO_COLOR` and
/// `--no-color` win over everything (<https://no-color.org>).
fn colours(stream: Stream, no_color: bool) -> bool {
    let set = |name| std::env::var_os(name).filter(|value| !value.is_empty());
    if no_color || set("NO_COLOR").is_some() {
        return false;
    }
    match stream {
        Stream::Out => console::colors_enabled(),
        Stream::Err => console::colors_enabled_stderr(),
    }
}

/// `text` without the control characters a game could hold: they would give
/// orders to the terminal.
pub fn printable(text: &str) -> String {
    text.chars()
        .map(|character| match character {
            '\n' => '\n',
            character if character.is_control() => '\u{fffd}',
            character => character,
        })
        .collect()
}

/// `text` filled with spaces to `width` columns. A Japanese character takes two.
pub fn padded(text: &str, width: usize) -> String {
    let missing = width.saturating_sub(measure_text_width(text));
    format!("{text}{}", " ".repeat(missing))
}

/// The terminal, or whatever stands in for it.
#[derive(Debug, Clone)]
pub struct Ui {
    pub lang: Lang,
    pub json: bool,
    /// How to call this program again on the same data.
    pub program: String,
    /// Never printed, whatever message a server or a library puts it in.
    secret: Option<String>,
    no_color: bool,
    /// The bar being drawn, that a notice must not cut.
    bar: Arc<Mutex<Option<ProgressBar>>>,
}

impl Ui {
    pub fn new(
        lang: Lang,
        json: bool,
        no_color: bool,
        program: String,
        secret: Option<String>,
    ) -> Self {
        Self {
            lang,
            json,
            program,
            // A very short value would only blank out ordinary words.
            secret: secret.filter(|secret| secret.len() >= 6),
            no_color,
            bar: Arc::default(),
        }
    }

    /// Whether a person is in front of the screen to answer a question.
    pub fn is_interactive(&self) -> bool {
        !self.json
            && std::io::stdin().is_terminal()
            && std::io::stdout().is_terminal()
            && std::io::stderr().is_terminal()
    }

    /// Whether a bar can be drawn on stderr.
    pub fn can_draw(&self) -> bool {
        !self.json && Term::stderr().features().is_attended()
    }

    pub fn colours_on_stderr(&self) -> bool {
        colours(Stream::Err, self.no_color)
    }

    pub fn set_bar(&self, bar: Option<ProgressBar>) {
        *self.bar.lock().unwrap_or_else(PoisonError::into_inner) = bar;
    }

    /// Text on stderr. A closed terminal must not stop the work in progress.
    pub fn notice(&self, text: &str) {
        self.print_notice(&format!("{}\n", printable(text)));
    }

    pub fn notice_block(&self, block: Block) {
        self.print_notice(&self.render(&[block], Stream::Err));
    }

    /// Text for the bar, which goes to stderr too.
    pub fn render_notice(&self, blocks: &[Block]) -> String {
        self.masked(&self.render(blocks, Stream::Err))
    }

    fn print_notice(&self, text: &str) {
        let print = || {
            let _ = write!(std::io::stderr().lock(), "{}", self.masked(text));
        };
        let bar = self.bar.lock().unwrap_or_else(PoisonError::into_inner);
        match bar.as_ref() {
            Some(bar) => bar.suspend(print),
            None => print(),
        }
    }

    /// Print the end of `command` and return the exit code.
    pub fn finish(&self, command: Option<&str>, result: CommandResult) -> u8 {
        let exit = match &result {
            Ok(outcome) => outcome.exit,
            Err(error) => error.exit,
        };
        if self.json {
            let object = self.envelope(command, exit, &result);
            let _ = writeln!(
                std::io::stdout().lock(),
                "{}",
                self.masked(&object.to_string())
            );
            return exit;
        }
        match result {
            Ok(outcome) => {
                let mut text = self.render(&outcome.text, Stream::Out);
                for warning in &outcome.warnings {
                    text.push_str(&self.marked(Mark::Warn, &warning.message, Stream::Out));
                }
                if !outcome.next.is_empty() {
                    text.push_str(&self.render_next(&outcome.next));
                }
                let _ = write!(std::io::stdout().lock(), "{}", self.masked(&text));
            }
            Err(error) => {
                let mut text = self.render(&error.text, Stream::Err);
                text.push_str(&self.marked(Mark::Fail, &error.message, Stream::Err));
                if let Some(hint) = &error.hint {
                    for line in printable(hint).lines() {
                        text.push_str(&format!("    {line}\n"));
                    }
                }
                let _ = write!(std::io::stderr().lock(), "{}", self.masked(&text));
            }
        }
        exit
    }

    fn paint(&self, style: Style, text: &str, stream: Stream) -> String {
        style
            .force_styling(colours(stream, self.no_color))
            .apply_to(text)
            .to_string()
    }

    fn render(&self, blocks: &[Block], stream: Stream) -> String {
        let mut text = String::new();
        let name = |name: &str, width: usize| {
            let name = padded(&printable(name), width);
            self.paint(Style::new().dim(), &name, stream)
        };
        for block in blocks {
            match block {
                Block::Title(title) => {
                    let star = self.paint(Style::new().yellow(), "★", stream);
                    let title = self.paint(Style::new().bold(), &printable(title), stream);
                    text.push_str(&format!("\n  {star} {title}\n\n"));
                }
                Block::Fields(fields) => {
                    let width = fields
                        .iter()
                        .map(|(name, _)| measure_text_width(name))
                        .fold(NAME_WIDTH, usize::max);
                    for (label, value) in fields {
                        let label = name(label, width);
                        text.push_str(&format!("  {label}  {}\n", printable(value)));
                    }
                }
                Block::Progress(label, percent) => {
                    let done = (*percent).clamp(0, 100) as usize * BAR_WIDTH / 100;
                    let done_bar = self.paint(Style::new().green(), &"━".repeat(done), stream);
                    let left = "─".repeat(BAR_WIDTH - done);
                    let left = self.paint(Style::new().dim(), &left, stream);
                    let label = name(label, NAME_WIDTH);
                    text.push_str(&format!("  {label}  {done_bar}{left}  {percent} %\n"));
                }
                Block::Table { headers, rows } => {
                    if !text.is_empty() && !text.ends_with("\n\n") {
                        text.push('\n');
                    }
                    text.push_str(&self.render_table(headers, rows, stream));
                }
                Block::Line(mark, line) => text.push_str(&self.marked(*mark, line, stream)),
                Block::Marks(marks) => {
                    let marks: Vec<String> = marks
                        .iter()
                        .map(|(mark, text)| {
                            format!("{} {}", self.symbol(*mark, stream), printable(text))
                        })
                        .collect();
                    text.push_str(&format!("  {}\n", marks.join("    ")));
                }
                Block::Entry { title, lines } => {
                    let title = self.paint(Style::new().dim(), &printable(title), stream);
                    text.push_str(&format!("  {title}\n"));
                    for (mark, line) in lines {
                        text.push_str(&self.marked(*mark, line, stream));
                    }
                }
                Block::Raw(raw) => text.push_str(raw),
            }
        }
        text
    }

    fn render_table(&self, headers: &[String], rows: &[Vec<String>], stream: Stream) -> String {
        let cells: Vec<Vec<String>> = std::iter::once(headers)
            .chain(rows.iter().map(Vec::as_slice))
            .map(|row| {
                row.iter()
                    .map(|cell| printable(cell).replace('\n', "⏎"))
                    .collect()
            })
            .collect();
        let mut widths = vec![0; headers.len()];
        for row in &cells {
            for (width, cell) in widths.iter_mut().zip(row) {
                *width = (*width).max(measure_text_width(cell));
            }
        }
        // A program reading the output gets the whole texts.
        let term = Term::stdout();
        if let Some((_, columns)) = term.size_checked().filter(|_| term.is_term()) {
            shrink(&mut widths, usize::from(columns));
        }
        let mut text = String::new();
        for (index, row) in cells.iter().enumerate() {
            let line = row
                .iter()
                .zip(&widths)
                .map(|(cell, width)| padded(&truncate_str(cell, *width, "…"), *width))
                .collect::<Vec<_>>()
                .join("  ");
            let line = line.trim_end();
            if index == 0 {
                let line = self.paint(Style::new().dim(), line, stream);
                text.push_str(&format!("  {line}\n"));
            } else {
                text.push_str(&format!("  {line}\n"));
            }
        }
        text
    }

    fn symbol(&self, mark: Mark, stream: Stream) -> String {
        let (symbol, style) = match mark {
            Mark::Plain => (" ", Style::new()),
            Mark::Ok => ("✓", Style::new().green()),
            Mark::Warn => ("!", Style::new().yellow()),
            Mark::Fail => ("✗", Style::new().red()),
        };
        self.paint(style, symbol, stream)
    }

    fn marked(&self, mark: Mark, text: &str, stream: Stream) -> String {
        let text = printable(text).replace('\n', "\n    ");
        match mark {
            Mark::Plain => format!("    {text}\n"),
            _ => format!("  {} {text}\n", self.symbol(mark, stream)),
        }
    }

    fn render_next(&self, next: &[String]) -> String {
        let mut text = format!("\n  {}\n", self.lang.tr("Ensuite :", "Next:"));
        for command in next {
            let command = printable(&format!("{} {command}", self.program));
            let command = self.paint(Style::new().cyan(), &command, Stream::Out);
            text.push_str(&format!("    {command}\n"));
        }
        text
    }

    /// `text` without the API key, whatever put it there.
    pub fn masked(&self, text: &str) -> String {
        match &self.secret {
            Some(secret) => text.replace(secret, "***"),
            None => text.to_string(),
        }
    }

    fn envelope(&self, command: Option<&str>, exit: u8, result: &CommandResult) -> Value {
        match result {
            Ok(outcome) => json!({
                "ok": true,
                "command": command,
                "exitCode": exit,
                "data": outcome.data,
                "warnings": outcome
                    .warnings
                    .iter()
                    .map(|warning| json!({ "code": warning.code, "message": warning.message }))
                    .collect::<Vec<_>>(),
                "next": outcome
                    .next
                    .iter()
                    .map(|command| format!("{} {command}", self.program))
                    .collect::<Vec<_>>(),
            }),
            Err(error) => json!({
                "ok": false,
                "command": command,
                "exitCode": exit,
                "error": {
                    "code": error.code,
                    "message": error.message,
                    "hint": error.hint,
                    "details": error.details,
                },
            }),
        }
    }
}

/// Narrow the widest columns until the table fits in `columns`.
fn shrink(widths: &mut [usize], columns: usize) {
    loop {
        // Two spaces before each column.
        let total: usize = widths.iter().map(|width| width + 2).sum();
        let Some(widest) = widths.iter_mut().max().filter(|width| **width > MIN_COLUMN) else {
            return;
        };
        if total <= columns {
            return;
        }
        *widest -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_is_narrowed_to_the_terminal() {
        let mut widths = [8, 60, 40];
        shrink(&mut widths, 80);
        assert_eq!(widths.iter().map(|width| width + 2).sum::<usize>(), 80);
        assert_eq!(widths[0], 8);
        // Better a line that wraps than a column nobody can read.
        shrink(&mut widths, 10);
        assert_eq!(widths, [8, MIN_COLUMN, MIN_COLUMN]);
    }

    #[test]
    fn a_japanese_character_takes_two_columns() {
        assert_eq!(padded("星", 4), "星  ");
        assert_eq!(padded("ab", 4), "ab  ");
    }
}
