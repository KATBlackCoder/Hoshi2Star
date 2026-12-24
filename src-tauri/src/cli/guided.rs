//! "Do everything", for the menu: the commands of a whole game, one after the
//! other. What to do next is read from the data the commands answer.
//!
//! Nothing is remembered between two runs: each one looks at the project and
//! goes on from there. No prompt and no terminal here, see [`Steps`].

use serde_json::Value;

use crate::cli::output::{exit, Block, CliError, CommandResult, Lang, Mark};
use crate::cli::segments::one_line;
use crate::cli::server;

/// Lines translated first, to be judged by the user.
pub const TRIAL: i64 = 20;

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
    fn confirm(&self, question: String) -> Result<bool, dialoguer::Error>;
}

/// Why the sequence ended before the zip. The user has already been told.
#[derive(Debug, thiserror::Error)]
enum Halt {
    #[error("stopped with the exit code {0}")]
    Stopped(u8),
    #[error(transparent)]
    Prompt(#[from] dialoguer::Error),
}

/// From the project as it is to the zip of the game. Returns the exit code of
/// what stopped it, 0 at the end or when the user said no.
pub fn translate_everything(steps: &dyn Steps, id: &str) -> Result<u8, dialoguer::Error> {
    let sequence = Sequence {
        steps,
        lang: steps.lang(),
        id,
    };
    match sequence.run() {
        Ok(()) => Ok(exit::OK),
        Err(Halt::Stopped(code)) => Ok(code),
        Err(Halt::Prompt(error)) => Err(error),
    }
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

fn count(data: &Value, pointer: &str) -> i64 {
    data.pointer(pointer).and_then(Value::as_i64).unwrap_or(0)
}

impl Sequence<'_> {
    fn run(&self) -> Result<(), Halt> {
        let status = self.ask(&["status", self.id])?;
        // Also counts what an older run left half done.
        let left = count(&status, "/stats/resumableCount");
        if left > 0 {
            // Without a line to translate, neither the server nor the names matter.
            self.check_server()?;
            self.names()?;
            let done = count(&status, "/stats/totalSegments") - left;
            self.lines(done, left)?;
        }
        self.check()?;
        self.export()
    }

    fn check_server(&self) -> Result<(), Halt> {
        let lang = self.lang;
        let config = self.ask(&["config"])?;
        let setting = |name: &str| {
            let value = config["settings"][name].as_str();
            value.unwrap_or_default().to_string()
        };
        let (provider, url) = (setting("provider_id"), setting("provider_url"));
        let model = setting("provider_model");
        let answer = self
            .steps
            .ask(&["models"])
            .map_err(|error| self.refuse(&server::in_plain_words(lang, &provider, &url, error)))?;
        let models: Vec<String> =
            serde_json::from_value(answer.data["models"].clone()).unwrap_or_default();
        if server::offers(&models, &provider, &model) {
            return Ok(());
        }
        let message = if model.is_empty() {
            lang.tr("Aucun modèle n'est choisi.", "No model is chosen.")
        } else {
            lang.tr(
                format!("Le modèle choisi, {model}, n'est pas sur le serveur."),
                format!("The chosen model, {model}, is not on the server."),
            )
        };
        let error = CliError::new(exit::USAGE, "model_not_found", message).hint(lang.tr(
            "Choisis-en un dans « Réglages », au premier écran du menu, puis recommence.",
            "Choose one in \"Settings\", on the first screen of the menu, then try again.",
        ));
        Err(self.refuse(&error))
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
                "Écris leur traduction dans l'app (Glossaire), puis choisis de nouveau « Tout \
                 faire » : la suite reprendra ici.",
                "Write their translation in the app (Glossary), then choose \"Do everything\" \
                 again: it will go on from here.",
            ),
        )
    }

    /// Translate the `left` lines, after a trial if hardly any is `done`.
    fn lines(&self, done: i64, left: i64) -> Result<(), Halt> {
        let trial = TRIAL - done;
        let mut left = left;
        // A trial that is the whole game would leave nothing to decide.
        if trial > 0 && left > trial {
            let reply = self.step(
                self.lang.tr(
                    "Traduire quelques lignes, pour essayer",
                    "Translate a few lines, as a trial",
                ),
                &["translate", self.id, "--limit", &trial.to_string()],
            )?;
            let written = ["/summary/translated", "/summary/needsReview"]
                .iter()
                .map(|pointer| count(&reply.data, pointer))
                .sum::<i64>();
            if written == 0 {
                return self.halt(
                    exit::TO_REVIEW,
                    self.lang.tr(
                        "Arrêté : le modèle n'a traduit aucune ligne de l'essai.",
                        "Stopped: the model translated no line of the trial.",
                    ),
                    self.lang.tr(
                        "Essaie un autre modèle dans « Réglages ».",
                        "Try another model in \"Settings\".",
                    ),
                );
            }
            self.show_trial()?;
            left = count(&reply.data, "/stats/resumableCount");
            if left > 0 && !self.go_on()? {
                return Err(Halt::Stopped(exit::OK));
            }
        }
        if left > 0 {
            self.step(
                self.lang
                    .tr("Traduire tout ce qui reste", "Translate all that is left"),
                &["translate", self.id],
            )?;
        }
        Ok(())
    }

    fn show_trial(&self) -> Result<(), Halt> {
        self.steps.say(Block::Title(
            self.lang.tr("Lignes de l'essai", "Lines of the trial"),
        ));
        let limit = TRIAL.to_string();
        for (status, mark) in [("translated", Mark::Ok), ("needs_review", Mark::Warn)] {
            let found = self.ask(&["segments", self.id, "--status", status, "--limit", &limit])?;
            for line in found["segments"].as_array().into_iter().flatten() {
                let text = |name: &str| one_line(line[name].as_str().unwrap_or_default());
                self.steps.say(Block::Entry {
                    title: text("source"),
                    lines: vec![(mark, text("target"))],
                });
            }
        }
        Ok(())
    }

    fn go_on(&self) -> Result<bool, Halt> {
        let lang = self.lang;
        self.steps.say(Block::Line(
            Mark::Plain,
            lang.tr(
                "Pour corriger un nom ou une ligne, utilise l'app, de préférence avant de \
                 continuer.",
                "To correct a name or a line, use the app, preferably before you go on.",
            ),
        ));
        let question = lang.tr("Continuer avec le reste ?", "Go on with the rest?");
        let yes = self.steps.confirm(question)?;
        if !yes {
            self.steps.say(Block::Line(
                Mark::Plain,
                lang.tr(
                    "Arrêté. Les lignes de l'essai sont gardées. « Réglages » permet de changer de \
                     modèle ; « Tout faire » traduira le reste sans refaire l'essai.",
                    "Stopped. The lines of the trial are kept. \"Settings\" lets you change the \
                     model; \"Do everything\" will translate the rest without a new trial.",
                ),
            ));
        }
        Ok(yes)
    }

    /// The same check as the export, to say what is left to do.
    fn check(&self) -> Result<(), Halt> {
        let lang = self.lang;
        let qa = self.step(lang.tr("Contrôler", "Check"), &["qa", self.id])?;
        let untranslated = count(&qa.data, "/untranslatedCount");
        let critical = count(&qa.data, "/report/criticalCount");
        if untranslated == 0 && critical == 0 {
            return Ok(());
        }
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
                "Corrige-les dans l'app, puis choisis de nouveau « Tout faire » pour finir.",
                "Correct them in the app, then choose \"Do everything\" again to finish.",
            ),
        )
    }

    fn export(&self) -> Result<(), Halt> {
        let lang = self.lang;
        let export = self.step(
            lang.tr("Exporter le jeu", "Export the game"),
            &["export", self.id],
        )?;
        let zip = export.data["zipPath"].as_str().unwrap_or_default();
        self.steps.say(Block::Line(
            Mark::Ok,
            lang.tr(
                format!("Terminé. Le jeu traduit est ici : {zip}"),
                format!("Done. The translated game is here: {zip}"),
            ),
        ));
        Ok(())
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

    /// A project and its server, reduced to counts.
    struct Fake {
        total: i64,
        left: Cell<i64>,
        names: Cell<i64>,
        names_failing: i64,
        lines_failing: i64,
        critical: i64,
        models: Option<Vec<&'static str>>,
        yes: bool,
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
                critical: 0,
                models: Some(vec!["m"]),
                yes: true,
                stop_at: Cell::new(None),
                broken: None,
                ran: RefCell::default(),
                said: RefCell::default(),
            }
        }

        /// Exit code, then the commands printed and the questions.
        fn play(&self) -> (u8, Vec<String>) {
            self.said.borrow_mut().clear();
            let code = translate_everything(self, "id").unwrap();
            (code, self.ran.take())
        }

        fn says(&self, text: &str) -> bool {
            self.said.borrow().contains(text)
        }

        fn stats(&self) -> Value {
            json!({ "totalSegments": self.total, "resumableCount": self.left.get() })
        }

        fn translate(&self, limit: i64) -> (u8, Value) {
            let asked = self.left.get().min(limit);
            let failed = asked.min(self.lines_failing);
            self.left.set(self.left.get() - asked + failed);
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
                "config" => json!({ "settings": {
                    "provider_id": "ollama",
                    "provider_url": "http://localhost:11434/v1",
                    "provider_model": "m",
                } }),
                "models" => match &self.models {
                    Some(models) => json!({ "models": models }),
                    None => {
                        return Err(CliError::new(
                            exit::PROVIDER_UNAVAILABLE,
                            "provider_unavailable",
                            "http://localhost:11434/v1 : refused",
                        ))
                    }
                },
                "segments" => json!({ "segments": [{ "source": "犬", "target": "Chien" }] }),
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
                "qa" => (
                    exit::OK,
                    json!({
                        "untranslatedCount": self.left.get(),
                        "report": { "criticalCount": self.critical },
                    }),
                ),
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

        fn confirm(&self, _question: String) -> Result<bool, dialoguer::Error> {
            self.ran.borrow_mut().push("?".to_string());
            Ok(self.yes)
        }
    }

    const NAMES: [&str; 2] = ["glossary scan", "glossary translate"];

    #[test]
    fn from_the_names_to_the_zip() {
        let game = Fake::new(100);
        let (code, ran) = game.play();
        assert_eq!(code, exit::OK);
        let lines = ["translate --limit 20", "?", "translate", "qa", "export"];
        assert_eq!(ran, [&NAMES[..], &lines].concat());
        assert!(game.says("Chien"));
        assert!(game.says("/jeu/hoshi2star.zip"));
        // Again: nothing is translated twice, only a new zip.
        assert_eq!(game.play(), (exit::OK, vec!["qa".into(), "export".into()]));
    }

    #[test]
    fn a_small_game_has_no_trial() {
        let (code, ran) = Fake::new(20).play();
        assert_eq!(code, exit::OK);
        assert_eq!(ran, [&NAMES[..], &["translate", "qa", "export"]].concat());
    }

    #[test]
    fn a_no_after_the_trial_is_not_asked_again() {
        let mut game = Fake::new(100);
        game.yes = false;
        let (code, ran) = game.play();
        assert_eq!(code, exit::OK);
        assert_eq!(ran.last().unwrap(), "?");
        // Names are translated: only the scan is run again, and it skips them.
        game.names.set(0);
        let (code, ran) = game.play();
        assert_eq!(code, exit::OK);
        assert_eq!(ran, ["glossary scan", "translate", "qa", "export"]);
    }

    #[test]
    fn an_unfinished_trial_is_finished_first() {
        let game = Fake::new(100);
        game.left.set(92);
        let (_, ran) = game.play();
        assert_eq!(ran[2..4], ["translate --limit 12", "?"]);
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
            ("qa", exit::ERROR),
            ("export", exit::EXPORT_REFUSED),
        ] {
            let mut game = Fake::new(100);
            game.broken = Some((step, exit));
            let (code, ran) = game.play();
            assert_eq!((code, ran.last().unwrap().as_str()), (exit, step));
            assert!(!game.says("Terminé"));
        }
    }

    #[test]
    fn the_server_is_checked_before_anything_is_run() {
        let mut game = Fake::new(100);
        game.models = None;
        assert_eq!(game.play(), (exit::PROVIDER_UNAVAILABLE, vec![]));
        assert!(game.says("Démarre Ollama"));
        game.models = Some(vec!["other"]);
        assert_eq!(game.play(), (exit::USAGE, vec![]));
        assert!(game.says("Réglages"));
        // Not needed any more once every line is translated.
        game.models = None;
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
            (exit::TO_REVIEW, "qa")
        );
        assert_eq!(ran.iter().filter(|step| *step == "translate").count(), 1);
        assert!(lines.says("4 lignes sans traduction"));

        let mut critical = Fake::new(100);
        critical.critical = 1;
        let (code, ran) = critical.play();
        assert_eq!(
            (code, ran.last().unwrap().as_str()),
            (exit::TO_REVIEW, "qa")
        );
        assert!(critical.says("1 ligne avec une erreur critique"));
    }

    #[test]
    fn a_trial_without_any_translation_asks_nothing() {
        let mut game = Fake::new(100);
        game.lines_failing = 20;
        let (code, ran) = game.play();
        assert_eq!(code, exit::TO_REVIEW);
        assert_eq!(ran.last().unwrap(), "translate --limit 20");
        assert!(game.says("autre modèle"));
    }
}
