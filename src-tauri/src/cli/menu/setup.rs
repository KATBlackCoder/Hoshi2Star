//! The server and its model, chosen in the menu: on the first launch, in
//! "Settings", or when "Do everything" finds that something is missing.
//! Nothing is written before a model that is there is chosen.

use super::{provider_name, Answer, Menu};
use crate::cli::guided::{say_error, Steps};
use crate::cli::output::{exit, printable, CliError, Mark};
use crate::cli::{ollama, server, API_KEY_VARIABLE};
use crate::core::settings::{is_plain_server_url, provider_preset, Settings, PROVIDER_PRESETS};
use crate::llm::ollama::SUGGESTED_MODELS;

/// How a question about the server or its model ended.
enum Choice<T> {
    Done(T),
    OtherServer,
    /// The user gave up: the exit code of what was wrong.
    Left(u8),
}

/// A line of the list of models.
#[derive(Clone)]
enum Line<'a> {
    Use(&'a str),
    Download(&'static str, u64),
    OtherServer,
    Leave,
}

/// The rests offered: minutes of work, then minutes of rest.
const RESTS: [(u64, u64); 3] = [(20, 3), (10, 5), (20, 0)];

/// Which of [`RESTS`] the settings hold, if none was set by hand.
fn known_rest(settings: &Settings) -> Option<usize> {
    let (every, rest) = (settings.rest_every_mins, settings.rest_mins);
    RESTS
        .iter()
        .position(|known| *known == (every, rest) || (known.1 == 0 && rest == 0))
}

impl Menu<'_> {
    /// Show the settings, then change the server, the games folder or the
    /// rests.
    pub(super) fn settings(&self) -> Result<u8, dialoguer::Error> {
        let code = self.print(self.command(&["config"]));
        if code != exit::OK {
            return Ok(code);
        }
        let lang = self.lang();
        let lines = [
            lang.tr("Le serveur et son modèle", "The server and its model"),
            lang.tr("Le dossier des jeux", "The games folder"),
            lang.tr("Les pauses", "The rests"),
            lang.tr("Ne rien changer", "Change nothing"),
        ];
        let prompt = lang.tr("Que changer ?", "What to change?");
        match self.choose(prompt, &lines, 0)? {
            Some(0) => {}
            Some(1) => return self.change_games_folder(),
            Some(2) => return self.change_rests(),
            _ => return Ok(exit::OK),
        }
        let done = self.change_server()?;
        if done.is_err() {
            self.say_line(
                Mark::Plain,
                self.lang().tr(
                    "Les réglages n'ont pas changé.",
                    "The settings have not changed.",
                ),
            );
        }
        Ok(done.err().unwrap_or(exit::OK))
    }

    /// Choose how often a translation rests. Values set elsewhere are shown,
    /// and kept unless another choice is made.
    fn change_rests(&self) -> Result<u8, dialoguer::Error> {
        let lang = self.lang();
        let settings = match self.context.settings() {
            Ok(settings) => settings,
            Err(error) => {
                say_error(self, &error);
                return Ok(error.exit);
            }
        };
        self.say_line(
            Mark::Plain,
            lang.tr(
                "Une longue traduction chauffe la machine : le programme s'arrête de temps en \
                 temps, puis repart tout seul.",
                "A long translation heats the computer: the program stops now and then, and goes \
                 on by itself.",
            ),
        );
        let current = known_rest(&settings);
        let names = [
            lang.tr("Normal", "Normal"),
            lang.tr("Doux", "Gentle"),
            lang.tr("Sans pause", "No rest"),
        ];
        let mut lines: Vec<String> = names
            .into_iter()
            .zip(RESTS)
            .map(|(name, (every, rest))| match rest {
                0 => lang.tr(
                    format!("{name} (pour un serveur loué)"),
                    format!("{name} (for a rented server)"),
                ),
                _ => lang.tr(
                    format!("{name} ({rest} min toutes les {every} min)"),
                    format!("{name} ({rest} min every {every} min)"),
                ),
            })
            .collect();
        let now = current.map_or_else(
            || {
                let (every, rest) = (settings.rest_every_mins, settings.rest_mins);
                lang.tr(
                    format!("{rest} min toutes les {every} min"),
                    format!("{rest} min every {every} min"),
                )
            },
            |current| lines[current].clone(),
        );
        self.say_line(
            Mark::Plain,
            lang.tr(
                format!("Réglage actuel : {now}."),
                format!("Current setting: {now}."),
            ),
        );
        lines.push(lang.tr("Ne rien changer", "Change nothing"));
        let prompt = lang.tr("Quelles pauses ?", "Which rests?");
        let chosen = self.choose(prompt, &lines, current.unwrap_or(RESTS.len()))?;
        let Some((every, rest)) = chosen.and_then(|chosen| RESTS.get(chosen)) else {
            return Ok(exit::OK);
        };
        let (every, rest) = (every.to_string(), rest.to_string());
        let pairs = ["rest_every_mins", &every, "rest_mins", &rest];
        Ok(self.print(self.command(&[&["config", "set", "--"], &pairs[..]].concat())))
    }

    /// Before the first game: lead to a server that can translate, unless the
    /// one of the settings already can.
    pub(super) fn first_steps(&self) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        // Settings that cannot be read are told by the commands.
        if self.context.settings().is_err() || self.usable_server() {
            return Ok(());
        }
        self.say_line(
            Mark::Plain,
            lang.tr(
                "Bienvenue. Pour traduire, il faut d'abord un modèle, sur ce PC ou sur un autre \
                 serveur.",
                "Welcome. To translate, a model is needed first, on this computer or on another \
                 server.",
            ),
        );
        let skip = lang.tr("Passer cette étape", "Skip this step");
        if self.server_ready(&skip)?.is_err() {
            self.say_line(
                Mark::Plain,
                lang.tr(
                    "Tu pourras le faire plus tard, dans « Réglages ».",
                    "You can do it later, in \"Settings\".",
                ),
            );
        }
        Ok(())
    }

    fn usable_server(&self) -> bool {
        let Ok(settings) = self.context.settings() else {
            return false;
        };
        let (provider, model) = (&settings.provider_id, &settings.provider_model);
        self.models(provider, &settings.provider_url)
            .is_ok_and(|models| server::offers(&models, provider, model))
    }

    /// Make sure that the server of the settings answers and has its model,
    /// or help to get there. The error is the exit code of what is missing.
    pub(super) fn server_ready(&self, leave: &str) -> Result<Result<(), u8>, dialoguer::Error> {
        let lang = self.lang();
        let settings = match self.context.settings() {
            Ok(settings) => settings,
            Err(error) => {
                say_error(self, &error);
                return Ok(Err(error.exit));
            }
        };
        let (provider, url) = (&settings.provider_id, &settings.provider_url);
        let models = match self.answering(provider, url, leave)? {
            Choice::Done(models) => models,
            Choice::OtherServer => return self.change_server(),
            Choice::Left(code) => return Ok(Err(code)),
        };
        let model = &settings.provider_model;
        if server::offers(&models, provider, model) {
            return Ok(Ok(()));
        }
        // An empty server is told with the list.
        if !models.is_empty() {
            let missing = if model.is_empty() {
                lang.tr("Aucun modèle n'est choisi.", "No model is chosen.")
            } else {
                lang.tr(
                    format!("Le modèle choisi, {model}, n'est pas sur le serveur."),
                    format!("The chosen model, {model}, is not on the server."),
                )
            };
            self.say_line(Mark::Warn, missing);
        }
        match self.model(provider, url, models, model, leave)? {
            Choice::Done(model) => Ok(self.save(provider, url, &model)),
            Choice::OtherServer => self.change_server(),
            Choice::Left(code) => Ok(Err(code)),
        }
    }

    /// Choose a server, its address and one of its models, then save them. The
    /// error is the exit code of what was wrong, 0 if the user gave up.
    fn change_server(&self) -> Result<Result<(), u8>, dialoguer::Error> {
        let lang = self.lang();
        let settings = match self.context.settings() {
            Ok(settings) => settings,
            Err(error) => {
                say_error(self, &error);
                return Ok(Err(error.exit));
            }
        };
        let mut lines: Vec<String> = PROVIDER_PRESETS
            .iter()
            .map(|preset| provider_name(lang, preset.id))
            .collect();
        lines.push(lang.tr("Ne rien changer", "Change nothing"));
        let current = PROVIDER_PRESETS
            .iter()
            .position(|preset| preset.id == settings.provider_id);
        let leave = lang.tr("Retour", "Back");
        loop {
            let prompt = lang.tr("Quel serveur ?", "Which server?");
            let chosen = self.choose(prompt, &lines, current.unwrap_or(0))?;
            let Some(preset) = chosen.and_then(|chosen| PROVIDER_PRESETS.get(chosen)) else {
                return Ok(Err(exit::OK));
            };
            let Some(url) = self.address(preset.id, &settings)? else {
                return Ok(Err(exit::OK));
            };
            let models = match self.answering(preset.id, &url, &leave)? {
                Choice::Done(models) => models,
                Choice::OtherServer => continue,
                Choice::Left(code) => return Ok(Err(code)),
            };
            let usual = if preset.id == settings.provider_id {
                settings.provider_model.as_str()
            } else {
                preset.model
            };
            let leave = lang.tr("Ne rien changer", "Change nothing");
            match self.model(preset.id, &url, models, usual, &leave)? {
                Choice::Done(model) => return Ok(self.save(preset.id, &url, &model)),
                Choice::OtherServer => {}
                Choice::Left(code) => return Ok(Err(code)),
            }
        }
    }

    fn save(&self, provider: &str, url: &str, model: &str) -> Result<(), u8> {
        let pairs = ["provider", provider, "url", url, "model", model];
        let saved = self.command(&[&["config", "set", "--"], &pairs[..]].concat());
        match self.print(saved) {
            exit::OK => Ok(()),
            code => Err(code),
        }
    }

    fn models(&self, provider: &str, url: &str) -> Result<Vec<String>, CliError> {
        let answer = self.ask(&["models", "--provider", provider, "--url", url])?;
        Ok(serde_json::from_value(answer.data["models"].clone()).unwrap_or_default())
    }

    /// The models of a server, once it answers.
    fn answering(
        &self,
        provider: &str,
        url: &str,
        leave: &str,
    ) -> Result<Choice<Vec<String>>, dialoguer::Error> {
        let lang = self.lang();
        loop {
            let error = match self.models(provider, url) {
                Ok(models) => return Ok(Choice::Done(models)),
                Err(error) => error,
            };
            let error = server::in_plain_words(lang, provider, url, error);
            let mut retry = lang.tr("Réessayer", "Try again");
            let error = if error.code == "provider_silent" && ollama::is_local(provider, url) {
                let found = ollama::is_found();
                if !found {
                    retry = lang.tr("C'est fait, réessayer", "Done, try again");
                }
                ollama::silent(lang, url, found)
            } else {
                error
            };
            say_error(self, &error);
            let lines = [
                retry,
                lang.tr("Choisir un autre serveur", "Choose another server"),
                leave.to_string(),
            ];
            let prompt = lang.tr("Que faire ?", "What to do?");
            match self.choose(prompt, &lines, 0)? {
                Some(0) => {}
                Some(1) => return Ok(Choice::OtherServer),
                _ => return Ok(Choice::Left(error.exit)),
            }
        }
    }

    /// One of the `models` of a server, or one downloaded now. `usual` is
    /// suggested if it is there.
    fn model(
        &self,
        provider: &str,
        url: &str,
        mut models: Vec<String>,
        usual: &str,
        leave: &str,
    ) -> Result<Choice<String>, dialoguer::Error> {
        let lang = self.lang();
        let can_download = ollama::is_local(provider, url);
        let mut code = exit::USAGE;
        loop {
            if models.is_empty() {
                code = exit::ERROR;
                let next = if can_download {
                    lang.tr("télécharge-en un ici.", "download one here.")
                } else {
                    lang.tr(
                        "installe ou charge un modèle d'abord.",
                        "install or load a model first.",
                    )
                };
                self.say_line(
                    Mark::Warn,
                    lang.tr(
                        format!("Le serveur répond, mais n'a aucun modèle : {next}"),
                        format!("The server answers, but has no model: {next}"),
                    ),
                );
            }
            let offers = |model: &str| server::offers(&models, provider, model);
            let mut lines: Vec<Line> = models.iter().map(|model| Line::Use(model)).collect();
            if can_download {
                let missing = SUGGESTED_MODELS.iter().filter(|(model, _)| !offers(model));
                lines.extend(missing.map(|(model, size)| Line::Download(model, *size)));
            }
            lines.extend([Line::OtherServer, Line::Leave]);
            let default = models
                .iter()
                .position(|model| server::offers(std::slice::from_ref(model), provider, usual));
            let texts: Vec<String> = lines
                .iter()
                .map(|line| self.model_line(line, leave))
                .collect();
            let prompt = lang.tr("Quel modèle ?", "Which model?");
            let chosen = self.choose(prompt, &texts, default.unwrap_or(0))?;
            let (model, size) = match chosen.map(|chosen| &lines[chosen]) {
                Some(Line::Use(model)) => return Ok(Choice::Done(model.to_string())),
                Some(Line::Download(model, size)) => (*model, *size),
                Some(Line::OtherServer) => return Ok(Choice::OtherServer),
                Some(Line::Leave) | None => return Ok(Choice::Left(code)),
            };
            if !self.accepts_download(model, size)? {
                continue;
            }
            if let Err(error) = ollama::download(self.context, url, model) {
                say_error(self, &error);
                code = error.exit;
                continue;
            }
            // Only what the server lists can be used, whatever was said.
            match self.models(provider, url) {
                Ok(listed) if server::offers(&listed, provider, model) => {
                    self.say_line(
                        Mark::Ok,
                        lang.tr(
                            format!("{model} est téléchargé."),
                            format!("{model} is downloaded."),
                        ),
                    );
                    return Ok(Choice::Done(model.to_string()));
                }
                Ok(listed) => {
                    self.say_line(
                        Mark::Warn,
                        lang.tr(
                            format!("Ollama ne montre pas encore {model}."),
                            format!("Ollama does not show {model} yet."),
                        ),
                    );
                    models = listed;
                }
                Err(error) => {
                    say_error(self, &server::in_plain_words(lang, provider, url, error));
                }
            }
        }
    }

    fn model_line(&self, line: &Line, leave: &str) -> String {
        let lang = self.lang();
        match line {
            Line::Use(model) => printable(model),
            Line::Download(model, size) => {
                let size = ollama::size(lang, *size);
                let advice = if *model == SUGGESTED_MODELS[0].0 {
                    lang.tr("conseillé", "advised")
                } else {
                    lang.tr("plus petit, moins fiable", "smaller, less reliable")
                };
                lang.tr(
                    format!("Télécharger {model} (environ {size}, {advice})"),
                    format!("Download {model} (about {size}, {advice})"),
                )
            }
            Line::OtherServer => lang.tr("Choisir un autre serveur", "Choose another server"),
            Line::Leave => leave.to_string(),
        }
    }

    fn accepts_download(&self, model: &str, size: u64) -> Result<bool, dialoguer::Error> {
        let lang = self.lang();
        let size = ollama::size(lang, size);
        self.yes_or_no(
            lang.tr(
                format!("Télécharger {model}, environ {size}, sur ce PC ?"),
                format!("Download {model}, about {size}, on this computer?"),
            ),
            false,
        )
    }

    /// The address of a server: the usual one, unless the user has another.
    fn address(&self, provider: &str, settings: &Settings) -> Answer<String> {
        let lang = self.context.lang();
        let usual = if provider == settings.provider_id {
            settings.provider_url.as_str()
        } else {
            provider_preset(provider).map_or("", |preset| preset.url)
        };
        // One written by hand could hold a password: it is not shown.
        if is_plain_server_url(usual) {
            let lines = [
                lang.tr(format!("Garder {usual}"), format!("Keep {usual}")),
                lang.tr("Donner une autre adresse", "Give another address"),
            ];
            let prompt = lang.tr("Quelle adresse ?", "Which address?");
            match self.choose(prompt, &lines, 0)? {
                Some(0) => return Ok(Some(usual.to_string())),
                Some(_) => {}
                None => return Ok(None),
            }
        }
        loop {
            let url = self.typed(lang.tr(
                "Adresse du serveur, par exemple http://localhost:8000/v1 (vide : retour)",
                "Address of the server, for example http://localhost:8000/v1 (empty: back)",
            ))?;
            if url.is_empty() {
                return Ok(None);
            }
            if is_plain_server_url(&url) {
                return Ok(Some(url));
            }
            // Not repeated: a key may have been pasted here.
            self.say_line(
                Mark::Fail,
                lang.tr(
                    format!(
                        "Adresse refusée : elle commence par http:// ou https://, sans mot de passe \
                         ni clé. Une clé API se met dans la variable {API_KEY_VARIABLE}."
                    ),
                    format!(
                        "Address refused: it starts with http:// or https://, without password or \
                         key. An API key goes in the variable {API_KEY_VARIABLE}."
                    ),
                ),
            );
        }
    }
}
