//! "Do everything", for the menu: the commands of a whole game, one after the
//! other. What to do next is read from the data the commands answer.
//!
//! Nothing is remembered between two runs: each one looks at the project and
//! goes on from there. No prompt and no terminal here, see [`Steps`].

use std::collections::HashSet;

use serde_json::Value;

use crate::cli::entries::{self, Entry};
use crate::cli::output::{exit, Block, CliError, CommandResult, Lang, Mark};
use crate::cli::segments::{one_line, Blocked};

/// Lines of a batch shown at most, to be judged by the user.
const SHOWN: usize = 20;
/// Lines that prevent the export shown at most, before they are corrected.
const SHOWN_BLOCKED: usize = 10;
/// Lines read at a time, the most `segments` gives.
const PAGE: usize = 500;

/// How many of the lines left to translate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amount {
    Everything,
    /// At least one, and fewer than what is left.
    Lines(i64),
}

impl Amount {
    /// A typed number, for `left` lines. None if it is not one, or is zero.
    pub fn read(typed: &str, left: i64) -> Option<Self> {
        let digits: String = typed.chars().filter(|sign| !sign.is_whitespace()).collect();
        if digits.is_empty() || !digits.chars().all(|sign| sign.is_ascii_digit()) {
            return None;
        }
        // Too long to be read is more than what is left.
        match digits.parse().unwrap_or(i64::MAX) {
            0 => None,
            number if number >= left => Some(Self::Everything),
            number => Some(Self::Lines(number)),
        }
    }

    /// The options of `translate`.
    pub fn limit(self) -> Vec<String> {
        match self {
            Self::Everything => Vec::new(),
            Self::Lines(number) => vec!["--limit".to_string(), number.to_string()],
        }
    }
}

pub fn texts(texts: &[String]) -> Vec<&str> {
    texts.iter().map(String::as_str).collect()
}

/// Lines left to translate, from the data of `status`: also counts what an
/// older run left half done.
pub fn left(status: &Value) -> i64 {
    count(status, "/stats/resumableCount")
}

/// What a printed command left behind.
#[derive(Debug, Default)]
pub struct Reply {
    pub exit: u8,
    pub data: Value,
    /// The user asked to stop, even if the command could still finish.
    pub stopped: bool,
}

/// The commands and the user, as the sequence sees them.
pub trait Steps {
    fn lang(&self) -> Lang;
    /// Run a command without printing its answer.
    fn ask(&self, args: &[&str]) -> CommandResult;
    /// Run a command and print its answer.
    fn run(&self, args: &[&str]) -> Reply;
    fn say(&self, block: Block);
    /// Make sure that the server and its model can be used, with the user if
    /// need be. The error is an exit code, already explained.
    fn server_ready(&self) -> Result<Result<(), u8>, dialoguer::Error>;
    /// Let the user settle the names that contradict each other. False to stop
    /// there; the error is an exit code, already explained.
    fn names_agree(&self, id: &str) -> Result<Result<bool, u8>, dialoguer::Error>;
    /// How many of the `left` lines; none to stop. `again` after a batch.
    fn how_many(
        &self,
        id: &str,
        left: i64,
        again: bool,
    ) -> Result<Option<Amount>, dialoguer::Error>;
    /// What prevents the export of the project.
    fn blocked(&self, id: &str) -> Result<Blocked, CliError>;
    /// Offer to correct these lines now, here or in the page.
    fn correct(&self, id: &str) -> Result<Correcting, dialoguer::Error>;
}

/// What the user did with the lines that prevent the export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Correcting {
    /// Some may be correct now: check again.
    Done,
    /// None was corrected: stop there.
    Refused,
    /// Stopped after going to the page: they may no longer be the same.
    Stopped,
}

/// Why the sequence ended before the zip. The user has already been told.
#[derive(Debug, thiserror::Error)]
enum Halt {
    #[error("stopped with the exit code {0}")]
    Stopped(u8),
    #[error(transparent)]
    Prompt(#[from] dialoguer::Error),
}

/// How the sequence ended.
#[derive(Debug, PartialEq)]
pub struct Done {
    /// Of what stopped it, 0 at the end or when the user said no.
    pub exit: u8,
    /// The data of `export`, if it got there.
    pub export: Option<Value>,
}

/// From the project as it is to the zip of the game.
pub fn translate_everything(steps: &dyn Steps, id: &str) -> Result<Done, dialoguer::Error> {
    let sequence = Sequence {
        steps,
        lang: steps.lang(),
        id,
    };
    match sequence.run() {
        Ok(export) => Ok(Done {
            exit: exit::OK,
            export: Some(export),
        }),
        Err(Halt::Stopped(exit)) => Ok(Done { exit, export: None }),
        Err(Halt::Prompt(error)) => Err(error),
    }
}

/// "Check", and the lines that prevent the export. Returns the exit code.
pub fn check(steps: &dyn Steps, id: &str) -> u8 {
    let lang = steps.lang();
    let qa = steps.run(&["qa", id]);
    if qa.exit != exit::OK {
        return qa.exit;
    }
    if !is_blocked(&qa.data) {
        let lines = count(&qa.data, "/segmentsTotal") as usize;
        say_pointed_out(steps, lines, Entry::PointedOut);
        return qa.exit;
    }
    if let Err(error) = show_blocked(steps, id, Entry::PointedOut) {
        say_error(steps, &error);
        return error.exit;
    }
    steps.say(Block::Line(
        Mark::Plain,
        lang.tr(
            format!("Pour les corriger ici : {}.", Entry::Correct.named(lang)),
            format!("To correct them here: {}.", Entry::Correct.named(lang)),
        ),
    ));
    qa.exit
}

/// Whether the export would be refused, from the data of `qa`.
fn is_blocked(qa: &Value) -> bool {
    count(qa, "/untranslatedCount") > 0 || count(qa, "/report/criticalCount") > 0
}

/// Show the lines whose translation prevents the export, and why. `see`: the
/// entry that shows those only pointed out.
fn show_blocked(steps: &dyn Steps, id: &str, see: Entry) -> Result<(), CliError> {
    let lang = steps.lang();
    let blocked = steps.blocked(id)?;
    let critical: Vec<_> = blocked
        .lines
        .iter()
        .filter(|line| !line.errors.is_empty())
        .collect();
    if !critical.is_empty() {
        steps.say(Block::Title(lang.tr(
            "Lignes à corriger avant l'export",
            "Lines to correct before the export",
        )));
        for line in critical.iter().take(SHOWN_BLOCKED) {
            let mut lines = vec![(Mark::Plain, one_line(&line.target))];
            lines.extend(
                line.reasons(lang)
                    .into_iter()
                    .map(|text| (Mark::Fail, text)),
            );
            steps.say(Block::Entry {
                title: one_line(&line.source),
                lines,
            });
        }
        if let Some(hidden @ 1..) = critical.len().checked_sub(SHOWN_BLOCKED) {
            let hidden = lang.lines(hidden);
            steps.say(Block::Line(
                Mark::Plain,
                lang.tr(
                    format!("… et {hidden} de plus."),
                    format!("… and {hidden} more."),
                ),
            ));
        }
    }
    say_pointed_out(steps, blocked.pointed_out.len(), see);
    Ok(())
}

fn say_pointed_out(steps: &dyn Steps, lines: usize, see: Entry) {
    if lines == 0 {
        return;
    }
    let lang = steps.lang();
    let (lines, entry) = (lang.lines(lines), see.named(lang));
    steps.say(Block::Line(
        Mark::Plain,
        lang.tr(
            format!("Seulement signalé, sans bloquer l'export : {lines}. Pour voir : {entry}."),
            format!("Only pointed out, without blocking the export: {lines}. To see: {entry}."),
        ),
    ));
}

/// An error of a command, said without ending the menu.
pub fn say_error(steps: &dyn Steps, error: &CliError) {
    steps.say(Block::Line(Mark::Fail, error.message.clone()));
    if let Some(hint) = &error.hint {
        steps.say(Block::Line(Mark::Plain, hint.clone()));
    }
}

struct Sequence<'a> {
    steps: &'a dyn Steps,
    lang: Lang,
    id: &'a str,
}

/// A translated line, from the data of `segments`.
struct Written {
    id: String,
    source: String,
    target: String,
    mark: Mark,
}

impl Written {
    fn read(line: &Value, mark: Mark) -> Self {
        let text = |name: &str| line[name].as_str().unwrap_or_default();
        Self {
            id: text("id").to_string(),
            source: one_line(text("source")),
            target: one_line(text("target")),
            mark,
        }
    }
}

fn count(data: &Value, pointer: &str) -> i64 {
    data.pointer(pointer).and_then(Value::as_i64).unwrap_or(0)
}

impl Sequence<'_> {
    fn run(&self) -> Result<Value, Halt> {
        let status = self.ask(&["status", self.id])?;
        let left = left(&status);
        if left > 0 {
            // Without a line to translate, neither the server nor the names matter.
            self.steps.server_ready()?.map_err(Halt::Stopped)?;
            self.names()?;
            // Before the lines: each of them would follow one or the other.
            if !self.steps.names_agree(self.id)?.map_err(Halt::Stopped)? {
                return Err(self.stopped_here());
            }
            self.lines(left)?;
        }
        self.check()?;
        self.export()
    }

    fn names(&self) -> Result<(), Halt> {
        let lang = self.lang;
        // Lines already read are skipped: cheap the next times.
        let scan = self.step(
            lang.tr("Chercher les noms", "Look for the names"),
            &["glossary", "scan", self.id],
        )?;
        if count(&scan.data, "/untranslatedNames") == 0 {
            return Ok(());
        }
        let names = self.step(
            lang.tr("Traduire les noms", "Translate the names"),
            &["glossary", "translate", self.id],
        )?;
        let failed = count(&names.data, "/failed");
        if failed == 0 {
            return Ok(());
        }
        // Before the lines: each of them would invent its own version.
        let names = lang.count(failed as usize, ("nom", "noms"), ("name", "names"));
        self.halt(
            exit::TO_REVIEW,
            lang.tr(
                format!("Arrêté : {names} sans traduction."),
                format!("Stopped: {names} without a translation."),
            ),
            lang.tr(
                format!(
                    "Écris leur traduction ({}), puis choisis de nouveau « Tout faire » : la suite \
                     reprendra ici.",
                    entries::names_in_page(lang)
                ),
                format!(
                    "Write their translation ({}), then choose \"Do everything\" again: it will \
                     go on from here.",
                    entries::names_in_page(lang)
                ),
            ),
        )
    }

    /// The user wants to go no further for now.
    fn stopped_here(&self) -> Halt {
        self.steps.say(Block::Line(
            Mark::Plain,
            self.lang.tr(
                "Arrêté ici. Tout ce qui est traduit est gardé : « Tout faire » reprendra la suite.",
                "Stopped here. Everything translated is kept: \"Do everything\" will go on from \
                 there.",
            ),
        ));
        Halt::Stopped(exit::OK)
    }

    /// Translate the `left` lines, as many at a time as the user wants.
    fn lines(&self, mut left: i64) -> Result<(), Halt> {
        let lang = self.lang;
        let mut again = false;
        while left > 0 {
            let Some(amount) = self.steps.how_many(self.id, left, again)? else {
                return Err(self.stopped_here());
            };
            let Amount::Lines(number) = amount else {
                let label = lang.tr("Traduire tout ce qui reste", "Translate all that is left");
                self.step(label, &["translate", self.id])?;
                return Ok(());
            };
            left = self.batch(number)?;
            again = true;
        }
        Ok(())
    }

    /// Translate `number` lines and show them. Returns what is left.
    fn batch(&self, number: i64) -> Result<i64, Halt> {
        let lang = self.lang;
        let before: HashSet<String> = self.written()?.into_iter().map(|line| line.id).collect();
        let lines = lang.lines(usize::try_from(number).unwrap_or(0));
        let label = lang.tr(format!("Traduire {lines}"), format!("Translate {lines}"));
        let limit = number.to_string();
        let reply = self.step(label, &["translate", self.id, "--limit", &limit])?;
        let mut batch = self.written()?;
        batch.retain(|line| !before.contains(&line.id));
        if batch.is_empty() {
            self.halt(
                exit::TO_REVIEW,
                lang.tr(
                    "Arrêté : le modèle n'a traduit aucune de ces lignes.",
                    "Stopped: the model translated none of these lines.",
                ),
                lang.tr(
                    "Essaie un autre modèle dans « Réglages ».",
                    "Try another model in \"Settings\".",
                ),
            )?;
        }
        self.show(&batch);
        Ok(left(&reply.data))
    }

    /// Every line with a translation, those to review first.
    fn written(&self) -> Result<Vec<Written>, Halt> {
        let limit = PAGE.to_string();
        let mut written = Vec::new();
        for (status, mark) in [("needs_review", Mark::Warn), ("translated", Mark::Ok)] {
            for page in 0.. {
                let offset = (page * PAGE).to_string();
                let page = ["--limit", &limit, "--offset", &offset];
                let found =
                    self.ask(&[&["segments", self.id, "--status", status], &page[..]].concat())?;
                let lines = found["segments"].as_array().map_or(&[][..], Vec::as_slice);
                written.extend(lines.iter().map(|line| Written::read(line, mark)));
                if lines.len() < PAGE {
                    break;
                }
            }
        }
        Ok(written)
    }

    fn show(&self, batch: &[Written]) {
        let lang = self.lang;
        let title = lang.tr("Lignes de ce lot", "Lines of this batch");
        self.steps.say(Block::Title(title));
        for line in batch.iter().take(SHOWN) {
            self.steps.say(Block::Entry {
                title: line.source.clone(),
                lines: vec![(line.mark, line.target.clone())],
            });
        }
        if let Some(hidden @ 1..) = batch.len().checked_sub(SHOWN) {
            let hidden = lang.lines(hidden);
            self.steps.say(Block::Line(
                Mark::Plain,
                lang.tr(
                    format!("… et {hidden} de plus dans ce lot, pas montrées ici."),
                    format!("… and {hidden} more in this batch, not shown here."),
                ),
            ));
        }
        self.steps.say(Block::Line(
            Mark::Plain,
            lang.tr(
                format!(
                    "Un nom à corriger ? De préférence avant de continuer : {}. Une ligne qui \
                     bloque l'export pourra être corrigée après le contrôle ; pour une autre, \
                     même endroit, écran Lignes.",
                    entries::names_in_page(lang)
                ),
                format!(
                    "A name to correct? Preferably before you go on: {}. A line that blocks the \
                     export can be corrected after the check; for another one, same place, screen \
                     Lines.",
                    entries::names_in_page(lang)
                ),
            ),
        ));
    }

    /// The same check as the export, to say what is left to do.
    fn check(&self) -> Result<(), Halt> {
        let lang = self.lang;
        let qa = loop {
            let qa = self
                .step(lang.tr("Contrôler", "Check"), &["qa", self.id])?
                .data;
            if !is_blocked(&qa) {
                let lines = count(&qa, "/segmentsTotal") as usize;
                say_pointed_out(self.steps, lines, Entry::Review);
                return Ok(());
            }
            show_blocked(self.steps, self.id, Entry::Review)
                .map_err(|error| self.refuse(&error))?;
            match self.steps.correct(self.id)? {
                Correcting::Done => {}
                Correcting::Refused => break qa,
                Correcting::Stopped => {
                    let qa = self.ask(&["qa", self.id])?;
                    if !is_blocked(&qa) {
                        return Err(self.stopped_here());
                    }
                    break qa;
                }
            }
        };
        let untranslated = count(&qa, "/untranslatedCount");
        let critical = count(&qa, "/report/criticalCount");
        let mut reasons = Vec::new();
        if untranslated > 0 {
            let lines = lang.lines(untranslated as usize);
            reasons.push(lang.tr(
                format!("{lines} sans traduction"),
                format!("{lines} without a translation"),
            ));
        }
        if critical > 0 {
            let lines = lang.lines(critical as usize);
            reasons.push(lang.tr(
                format!("{lines} avec une erreur critique"),
                format!("{lines} with a critical error"),
            ));
        }
        let reasons = reasons.join(", ");
        self.halt(
            exit::TO_REVIEW,
            lang.tr(
                format!("Arrêté avant l'export : {reasons}."),
                format!("Stopped before the export: {reasons}."),
            ),
            lang.tr(
                format!(
                    "Corrige-les ({}), puis choisis de nouveau « Tout faire » pour finir.",
                    Entry::Review.named(lang)
                ),
                format!(
                    "Correct them ({}), then choose \"Do everything\" again to finish.",
                    Entry::Review.named(lang)
                ),
            ),
        )
    }

    /// The menu then says where the zip is.
    fn export(&self) -> Result<Value, Halt> {
        let lang = self.lang;
        let export = self.step(
            lang.tr("Exporter le jeu", "Export the game"),
            &["export", self.id],
        )?;
        Ok(export.data)
    }

    /// One printed command. Lines or names to review are left to the caller;
    /// anything else than a success ends the sequence.
    fn step(&self, label: String, args: &[&str]) -> Result<Reply, Halt> {
        let lang = self.lang;
        self.steps.say(Block::Raw(format!("\n  → {label}\n")));
        let reply = self.steps.run(args);
        if reply.stopped || reply.exit == exit::INTERRUPTED {
            self.halt(
                exit::INTERRUPTED,
                lang.tr("Arrêté à ta demande.", "Stopped at your request."),
                lang.tr(
                    "Ce qui est fait est enregistré : « Tout faire » reprendra la suite.",
                    "What is done is saved: \"Do everything\" will go on from there.",
                ),
            )?;
        }
        if !matches!(reply.exit, exit::OK | exit::TO_REVIEW) {
            self.halt(
                reply.exit,
                lang.tr(
                    format!("Arrêté à l'étape « {label} » : la raison est juste au-dessus."),
                    format!("Stopped at the step \"{label}\": the reason is just above."),
                ),
                lang.tr(
                    "Ce qui est fait est enregistré. Une fois le problème réglé, choisis de \
                     nouveau « Tout faire ».",
                    "What is done is saved. Once the problem is solved, choose \"Do everything\" \
                     again.",
                ),
            )?;
        }
        Ok(reply)
    }

    fn ask(&self, args: &[&str]) -> Result<Value, Halt> {
        match self.steps.ask(args) {
            Ok(outcome) => Ok(outcome.data),
            Err(error) => Err(self.refuse(&error)),
        }
    }

    fn refuse(&self, error: &CliError) -> Halt {
        say_error(self.steps, error);
        Halt::Stopped(error.exit)
    }

    fn halt(&self, code: u8, reason: String, next: String) -> Result<(), Halt> {
        self.steps.say(Block::Line(Mark::Warn, reason));
        self.steps.say(Block::Line(Mark::Plain, next));
        Err(Halt::Stopped(code))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use serde_json::json;

    use super::*;
    use crate::cli::output::Outcome;
    use crate::cli::segments::BlockedLine;
    use crate::core::qa::QaError;

    /// A project and its server, reduced to counts.
    struct Fake {
        total: i64,
        left: Cell<i64>,
        names: Cell<i64>,
        names_failing: i64,
        lines_failing: i64,
        critical: Cell<i64>,
        /// Critical lines corrected each time it is offered.
        corrects: i64,
        stops_after_the_page: bool,
        /// What is wrong with the server, as an exit code.
        server: Result<(), u8>,
        /// Answers to come; everything once there is none left.
        amounts: RefCell<Vec<Option<Amount>>>,
        /// Whether to go on with the names as they are.
        names_agree: bool,
        /// Lines translated, the first ones of the game.
        written: Cell<i64>,
        /// The step at which Ctrl+C comes, too late to cut the command.
        stop_at: Cell<Option<&'static str>>,
        /// Exit code imposed on one step.
        broken: Option<(&'static str, u8)>,
        ran: RefCell<Vec<String>>,
        said: RefCell<String>,
    }

    impl Fake {
        fn new(total: i64) -> Self {
            Self {
                total,
                left: Cell::new(total),
                names: Cell::new(3),
                names_failing: 0,
                lines_failing: 0,
                critical: Cell::new(0),
                corrects: 0,
                stops_after_the_page: false,
                server: Ok(()),
                amounts: RefCell::default(),
                names_agree: true,
                written: Cell::new(0),
                stop_at: Cell::new(None),
                broken: None,
                ran: RefCell::default(),
                said: RefCell::default(),
            }
        }

        /// Exit code, then the commands printed and the questions.
        fn play(&self) -> (u8, Vec<String>) {
            self.said.borrow_mut().clear();
            let done = translate_everything(self, "id").unwrap();
            assert_eq!(
                done.export.is_some(),
                self.ran.borrow().iter().any(|step| step == "export") && done.exit == exit::OK
            );
            (done.exit, self.ran.take())
        }

        fn says(&self, text: &str) -> bool {
            self.said.borrow().contains(text)
        }

        fn stats(&self) -> Value {
            json!({ "totalSegments": self.total, "resumableCount": self.left.get() })
        }

        fn qa(&self) -> Value {
            json!({
                "untranslatedCount": self.left.get(),
                "report": { "criticalCount": self.critical.get() },
                "segmentsTotal": self.critical.get() + 4,
            })
        }

        fn translate(&self, limit: i64) -> (u8, Value) {
            let asked = self.left.get().min(limit);
            let failed = asked.min(self.lines_failing);
            self.left.set(self.left.get() - asked + failed);
            self.written.set(self.written.get() + asked - failed);
            let summary = json!({ "translated": asked - failed, "needsReview": 0 });
            let exit = if failed > 0 {
                exit::TO_REVIEW
            } else {
                exit::OK
            };
            (exit, json!({ "summary": summary, "stats": self.stats() }))
        }
    }

    impl Steps for Fake {
        fn lang(&self) -> Lang {
            Lang::Fr
        }

        fn ask(&self, args: &[&str]) -> CommandResult {
            let data = match args[0] {
                "status" => json!({ "stats": self.stats() }),
                // Nothing is ever to review here.
                "segments" => {
                    let number = |name: &str| -> i64 {
                        let at = args.iter().position(|arg| *arg == name).unwrap();
                        args[at + 1].parse().unwrap()
                    };
                    let (first, size) = (number("--offset"), number("--limit"));
                    let end = if args.contains(&"translated") {
                        self.written.get().min(first + size)
                    } else {
                        0
                    };
                    let line = |id| {
                        json!({
                            "id": format!("{id}"),
                            "source": format!("犬{id}."),
                            "target": format!("Chien {id}."),
                        })
                    };
                    json!({ "segments": (first..end).map(line).collect::<Vec<_>>() })
                }
                "qa" => self.qa(),
                other => panic!("{other}"),
            };
            Ok(Outcome::new(data))
        }

        fn run(&self, args: &[&str]) -> Reply {
            let command = args.join(" ").replace(" id", "");
            self.ran.borrow_mut().push(command.clone());
            if let Some((_, exit)) = self.broken.filter(|(step, _)| *step == command) {
                return Reply {
                    exit,
                    ..Reply::default()
                };
            }
            let (exit, data) = match command.as_str() {
                "glossary scan" => (exit::OK, json!({ "untranslatedNames": self.names.get() })),
                "glossary translate" => {
                    self.names.set(self.names_failing);
                    let failed = self.names_failing;
                    let code = if failed > 0 {
                        exit::TO_REVIEW
                    } else {
                        exit::OK
                    };
                    (code, json!({ "failed": failed }))
                }
                "translate" => self.translate(i64::MAX),
                "qa" => (exit::OK, self.qa()),
                "export" => (exit::OK, json!({ "zipPath": "/jeu/hoshi2star.zip" })),
                trial => {
                    let limit = trial.strip_prefix("translate --limit ").unwrap();
                    self.translate(limit.parse().unwrap())
                }
            };
            let stopped = self.stop_at.get() == Some(command.as_str());
            if stopped {
                self.stop_at.set(None);
            }
            Reply {
                exit,
                data,
                stopped,
            }
        }

        fn say(&self, block: Block) {
            self.said.borrow_mut().push_str(&format!("{block:?}\n"));
        }

        fn server_ready(&self) -> Result<Result<(), u8>, dialoguer::Error> {
            Ok(self.server)
        }

        fn names_agree(&self, _: &str) -> Result<Result<bool, u8>, dialoguer::Error> {
            Ok(Ok(self.names_agree))
        }

        fn blocked(&self, _: &str) -> Result<Blocked, CliError> {
            let line = |id| BlockedLine {
                id: format!("{id}"),
                source: format!("猫{id}."),
                target: format!("Chat {id}."),
                errors: vec![QaError::MissingPlaceholder {
                    placeholder: "\\V[1]".to_string(),
                }],
            };
            Ok(Blocked {
                lines: (0..self.critical.get()).map(line).collect(),
                total: self.critical.get() as usize,
                pointed_out: (100..104).map(line).collect(),
            })
        }

        fn correct(&self, _: &str) -> Result<Correcting, dialoguer::Error> {
            self.ran.borrow_mut().push("correct".to_string());
            self.critical.set(self.critical.get() - self.corrects);
            Ok(match self.corrects {
                0 => Correcting::Refused,
                _ if self.stops_after_the_page => Correcting::Stopped,
                _ => Correcting::Done,
            })
        }

        fn how_many(
            &self,
            _: &str,
            left: i64,
            again: bool,
        ) -> Result<Option<Amount>, dialoguer::Error> {
            let question = if again { "again" } else { "how many" };
            self.ran.borrow_mut().push(format!("{question} {left}"));
            let mut amounts = self.amounts.borrow_mut();
            if amounts.is_empty() {
                return Ok(Some(Amount::Everything));
            }
            Ok(amounts.remove(0))
        }
    }

    const NAMES: [&str; 2] = ["glossary scan", "glossary translate"];

    const END: [&str; 2] = ["qa", "export"];

    #[test]
    fn everything_at_once_asks_only_once() {
        let game = Fake::new(100);
        let (code, ran) = game.play();
        assert_eq!(code, exit::OK);
        assert_eq!(
            ran,
            [&NAMES[..], &["how many 100", "translate"], &END].concat()
        );
        // Again: nothing is translated twice, only a new zip.
        assert_eq!(game.play(), (exit::OK, END.map(String::from).into()));
    }

    #[test]
    fn each_batch_is_shown_and_the_rest_asked_again() {
        let game = Fake::new(100);
        game.amounts
            .replace(vec![Some(Amount::Lines(3)), Some(Amount::Lines(2)), None]);
        let (code, ran) = game.play();
        assert_eq!(code, exit::OK);
        let asked = [
            "how many 100",
            "translate --limit 3",
            "again 97",
            "translate --limit 2",
            "again 95",
        ];
        assert_eq!(ran, [&NAMES[..], &asked].concat());
        // Each line once: a batch does not show the one before.
        let said = game.said.borrow().clone();
        for id in 0..5 {
            assert_eq!(said.matches(&format!("Chien {id}.")).count(), 1, "{id}");
        }
        assert!(!said.contains("de plus dans ce lot"));

        // Later: nothing is remembered, the question comes back.
        game.names.set(0);
        let (code, ran) = game.play();
        assert_eq!(code, exit::OK);
        let rest = ["glossary scan", "how many 95", "translate"];
        assert_eq!(ran, [&rest[..], &END].concat());
    }

    #[test]
    fn a_big_batch_is_shown_in_part() {
        let game = Fake::new(3000);
        // More lines already translated than `segments` gives at a time.
        game.left.set(1800);
        game.written.set(1200);
        game.amounts.replace(vec![Some(Amount::Lines(620)), None]);
        game.play();
        assert!(!game.says("Chien 1199."));
        assert!(game.says("Chien 1200.") && game.says("Chien 1219."));
        assert!(!game.says("Chien 1220."));
        assert!(game.says("600 lignes de plus dans ce lot"));
    }

    #[test]
    fn names_are_settled_before_the_lines() {
        let mut game = Fake::new(100);
        game.names_agree = false;
        let (code, ran) = game.play();
        assert_eq!((code, ran), (exit::OK, NAMES.map(String::from).into()));
        assert!(game.says("Arrêté ici"));
    }

    #[test]
    fn a_batch_that_leaves_nothing_asks_nothing_more() {
        let game = Fake::new(10);
        game.amounts.replace(vec![Some(Amount::Lines(10))]);
        let (code, ran) = game.play();
        assert_eq!(code, exit::OK);
        assert_eq!(
            ran[2..],
            ["how many 10", "translate --limit 10", "qa", "export"]
        );
    }

    #[test]
    fn a_number_of_lines_is_read_as_it_is_typed() {
        for (typed, amount) in [
            ("1", Some(Amount::Lines(1))),
            (" 1 000 ", Some(Amount::Lines(1000))),
            ("1999", Some(Amount::Lines(1999))),
            ("2000", Some(Amount::Everything)),
            ("99999999999999999999999", Some(Amount::Everything)),
            ("0", None),
            ("-5", None),
            ("+5", None),
            ("2,5", None),
            ("vingt", None),
            (" ", None),
        ] {
            assert_eq!(Amount::read(typed, 2000), amount, "{typed}");
        }
    }

    #[test]
    fn a_stop_too_late_for_a_command_still_ends_the_sequence() {
        for step in ["glossary scan", "glossary translate", "translate"] {
            let game = Fake::new(100);
            game.stop_at.set(Some(step));
            let (code, ran) = game.play();
            assert_eq!(code, exit::INTERRUPTED, "{step}");
            assert_eq!(ran.last().unwrap(), step);
            assert_eq!(game.play().0, exit::OK, "{step}");
        }
    }

    #[test]
    fn any_failure_ends_the_sequence() {
        for (step, exit) in [
            ("glossary scan", exit::BUSY),
            ("translate --limit 20", exit::PROVIDER_UNAVAILABLE),
            ("translate", exit::PROVIDER_UNAVAILABLE),
            ("qa", exit::ERROR),
            ("export", exit::EXPORT_REFUSED),
        ] {
            let mut game = Fake::new(100);
            game.broken = Some((step, exit));
            if step.contains("--limit") {
                game.amounts.replace(vec![Some(Amount::Lines(20))]);
            }
            let (code, ran) = game.play();
            assert_eq!((code, ran.last().unwrap().as_str()), (exit, step));
            assert!(!game.says("Terminé"));
        }
    }

    #[test]
    fn the_server_is_needed_only_with_lines_to_translate() {
        let mut game = Fake::new(100);
        game.server = Err(exit::PROVIDER_UNAVAILABLE);
        assert_eq!(game.play(), (exit::PROVIDER_UNAVAILABLE, vec![]));
        game.left.set(0);
        assert_eq!(game.play().0, exit::OK);
    }

    #[test]
    fn what_is_left_in_failure_stops_before_the_export() {
        let mut names = Fake::new(100);
        names.names_failing = 2;
        let (code, ran) = names.play();
        assert_eq!(
            (code, ran),
            (exit::TO_REVIEW, NAMES.map(String::from).into())
        );
        assert!(names.says("2 noms sans traduction"));

        let mut lines = Fake::new(100);
        lines.lines_failing = 4;
        let (code, ran) = lines.play();
        assert_eq!(
            (code, ran.last().unwrap().as_str()),
            (exit::TO_REVIEW, "correct")
        );
        assert_eq!(ran.iter().filter(|step| *step == "translate").count(), 1);
        assert!(lines.says("4 lignes sans traduction"));

        let critical = Fake::new(100);
        critical.critical.set(1);
        let (code, ran) = critical.play();
        assert_eq!(
            (code, ran.last().unwrap().as_str()),
            (exit::TO_REVIEW, "correct")
        );
        assert!(critical.says("1 ligne avec une erreur critique"));
    }

    #[test]
    fn corrected_lines_are_checked_again_then_exported() {
        let mut game = Fake::new(0);
        game.critical.set(12);
        game.corrects = 6;
        let (code, ran) = game.play();
        assert_eq!(code, exit::OK);
        assert_eq!(ran, ["qa", "correct", "qa", "correct", "qa", "export"]);
        // In plain words, and in part.
        assert!(game.says("Chat 9.") && !game.says("Chat 10."));
        assert!(game.says("2 lignes de plus"));
        assert!(game.says("Il manque le code du jeu") && !game.says("missing_placeholder"));
        assert!(game.says("sans bloquer l'export : 4 lignes"));
    }

    #[test]
    fn a_stop_after_the_page_counts_the_lines_again() {
        let mut game = Fake::new(0);
        game.critical.set(12);
        game.corrects = 6;
        game.stops_after_the_page = true;
        let (code, ran) = game.play();
        assert_eq!(
            (code, ran),
            (exit::TO_REVIEW, vec!["qa".into(), "correct".into()])
        );
        assert!(game.says("Arrêté avant l'export : 6 lignes avec une erreur critique."));
        // All corrected, but the user stopped: no zip, and no reproach.
        let (code, ran) = game.play();
        assert_eq!((code, ran), (exit::OK, vec!["qa".into(), "correct".into()]));
        assert!(game.says("Arrêté ici.") && !game.says("avant l'export :"));
    }

    #[test]
    fn the_check_alone_names_the_entry_that_corrects() {
        let game = Fake::new(0);
        assert_eq!(check(&game, "id"), exit::OK);
        assert!(!game.says("Corriger les lignes"));
        game.critical.set(1);
        assert_eq!(check(&game, "id"), exit::OK);
        assert!(game.says("Chat 0.") && game.says("Corriger les lignes bloquées"));
        assert_eq!(game.ran.take(), ["qa", "qa"]);
    }

    #[test]
    fn a_batch_without_any_translation_asks_nothing() {
        let mut game = Fake::new(100);
        game.lines_failing = 20;
        game.amounts.replace(vec![Some(Amount::Lines(20))]);
        let (code, ran) = game.play();
        assert_eq!(code, exit::TO_REVIEW);
        assert_eq!(ran.last().unwrap(), "translate --limit 20");
        assert!(game.says("autre modèle"));
    }
}
