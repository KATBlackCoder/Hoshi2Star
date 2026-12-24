//! What a command answers, and how it is printed: readable text for a person,
//! or one JSON object on stdout for a program (CL-D3).
//!
//! Progress, notices and readable errors go to stderr. JSON keys and codes are
//! never translated.

use std::io::Write;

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
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Line(Mark, String),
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

/// The terminal, or whatever stands in for it.
#[derive(Debug, Clone)]
pub struct Ui {
    pub lang: Lang,
    pub json: bool,
    /// How to call this program again on the same data.
    pub program: String,
    /// Never printed, whatever message a server or a library puts it in.
    secret: Option<String>,
}

impl Ui {
    pub fn new(lang: Lang, json: bool, program: String, secret: Option<String>) -> Self {
        Self {
            lang,
            json,
            program,
            // A very short value would only blank out ordinary words.
            secret: secret.filter(|secret| secret.len() >= 6),
        }
    }

    /// A line on stderr. A closed terminal must not stop the work in progress.
    pub fn notice(&self, line: &str) {
        let _ = writeln!(std::io::stderr().lock(), "{}", self.masked(line));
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
                let mut text = self.render(&outcome.text);
                for warning in &outcome.warnings {
                    text.push_str(&self.render_line(Mark::Warn, &warning.message));
                }
                if !outcome.next.is_empty() {
                    text.push_str(&self.render_next(&outcome.next));
                }
                let _ = write!(std::io::stdout().lock(), "{}", self.masked(&text));
            }
            Err(error) => {
                let mut text = self.render(&error.text);
                text.push_str(&self.render_line(Mark::Fail, &error.message));
                if let Some(hint) = &error.hint {
                    for line in hint.lines() {
                        text.push_str(&format!("    {line}\n"));
                    }
                }
                let _ = write!(std::io::stderr().lock(), "{}", self.masked(&text));
            }
        }
        exit
    }

    fn render(&self, blocks: &[Block]) -> String {
        let mut text = String::new();
        for block in blocks {
            match block {
                Block::Title(title) => text.push_str(&format!("{title}\n")),
                Block::Fields(fields) => {
                    for (name, value) in fields {
                        text.push_str(&format!("  {name}: {value}\n"));
                    }
                }
                Block::Table { headers, rows } => {
                    for row in std::iter::once(headers).chain(rows) {
                        text.push_str(&format!("  {}\n", row.join("  ")));
                    }
                }
                Block::Line(mark, line) => text.push_str(&self.render_line(*mark, line)),
                Block::Entry { title, lines } => {
                    text.push_str(&format!("  {title}\n"));
                    for (mark, line) in lines {
                        text.push_str(&self.render_line(*mark, line));
                    }
                }
                Block::Raw(raw) => text.push_str(raw),
            }
        }
        text
    }

    fn render_line(&self, mark: Mark, line: &str) -> String {
        let symbol = match mark {
            Mark::Plain => " ",
            Mark::Ok => "✓",
            Mark::Warn => "!",
            Mark::Fail => "✗",
        };
        format!("  {symbol} {line}\n")
    }

    fn render_next(&self, next: &[String]) -> String {
        let mut text = format!("\n  {}\n", self.lang.tr("Ensuite :", "Next:"));
        for command in next {
            text.push_str(&format!("    {} {command}\n", self.program));
        }
        text
    }

    fn masked(&self, text: &str) -> String {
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
