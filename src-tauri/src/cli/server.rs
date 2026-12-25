//! `config` and `models`, and the model server a run uses: the options of the
//! command, then the settings, then the defaults (CL-D5).

use serde_json::json;

use crate::cli::args::{ConfigAction, ModelArgs, ServerArgs};
use crate::cli::output::{exit, CliError, CommandResult, Lang, Mark, Notice, Outcome};
use crate::cli::{api_key, games, Context, API_KEY_VARIABLE};
use crate::commands::translate::get_provider_models;
use crate::core::settings::{
    check_batch_size, is_plain_server_url, provider_preset, Settings, SettingsError, SETTING_KEYS,
};
use crate::domain::types::{ProviderConfig, ResourceProfile};
use crate::llm::provider::model_matches;

pub fn config(context: &Context, action: Option<ConfigAction>) -> CommandResult {
    let lang = context.lang();
    let mut file = context.settings_file()?;
    let Some(ConfigAction::Set { pairs }) = action else {
        return Ok(shown(context, &file.settings(), lang)
            .next("config set <clé> <valeur>".replace("<clé> <valeur>", &pair_name(lang))));
    };
    let (pairs, rest) = pairs.as_chunks::<2>();
    if !rest.is_empty() {
        return Err(CliError::new(
            exit::USAGE,
            "missing_value",
            lang.tr(
                "Il manque la valeur du dernier réglage.",
                "The value of the last setting is missing.",
            ),
        ));
    }
    let changes: Vec<(String, String)> = pairs
        .iter()
        .map(|[key, value]| (key.clone(), value.clone()))
        .collect();
    let settings = file
        .set(&changes)
        .and_then(|settings| file.save().map(|()| settings))
        .map_err(|error| settings_error(context, error))?;
    // The next lines already follow a new language.
    let lang = Lang::from_setting(&settings.language);
    let mut outcome = shown(context, &settings, lang);
    outcome.text.insert(
        0,
        crate::cli::output::Block::Line(
            Mark::Ok,
            lang.tr("Réglages enregistrés.", "Settings saved."),
        ),
    );
    Ok(outcome.next("models"))
}

fn pair_name(lang: Lang) -> String {
    lang.tr("<clé> <valeur>", "<key> <value>")
}

fn shown(context: &Context, settings: &Settings, lang: Lang) -> Outcome {
    let mut values = json!(settings);
    // Written by hand or by another program: it could carry a password.
    if !settings.provider_url.is_empty() && !is_plain_server_url(&settings.provider_url) {
        values["provider_url"] = json!("***");
    }
    // The usual folder is not written in the file.
    let games_dir = games::folder(&settings.games_dir, dirs::home_dir().as_deref());
    values["games_dir"] = json!(games_dir.map(|dir| dir.to_string_lossy().into_owned()));
    let fields = values
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, value)| {
            let text = value.as_str().map_or(value.to_string(), str::to_string);
            (key.clone(), text)
        })
        .collect();
    let has_key = api_key().is_some();
    Outcome::new(json!({
        "path": context.data_dir.join("settings.json"),
        "settings": values,
        "apiKeySet": has_key,
    }))
    .title(lang.tr("Réglages", "Settings"))
    .fields(fields)
    .line(
        Mark::Plain,
        if has_key {
            lang.tr(
                format!("Clé API : lue dans {API_KEY_VARIABLE}."),
                format!("API key: read from {API_KEY_VARIABLE}."),
            )
        } else {
            lang.tr(
                format!("Clé API : aucune ({API_KEY_VARIABLE} n'est pas définie)."),
                format!("API key: none ({API_KEY_VARIABLE} is not set)."),
            )
        },
    )
}

pub fn settings_error(context: &Context, error: SettingsError) -> CliError {
    let lang = context.lang();
    match error {
        SettingsError::Unreadable { .. } => CliError::new(
            exit::ERROR,
            "settings_unreadable",
            lang.tr(
                format!("Le fichier de réglages est illisible : {error}."),
                format!("The settings file is unreadable: {error}."),
            ),
        )
        .hint(lang.tr(
            "Répare-le ou renomme-le, puis relance. Rien n'a été écrit.",
            "Repair it or rename it, then try again. Nothing was written.",
        )),
        SettingsError::NotWritten { .. } => {
            CliError::new(exit::ERROR, "settings_not_written", error.to_string())
        }
        SettingsError::UnknownKey(_) => {
            let keys: Vec<&str> = SETTING_KEYS.iter().map(|(key, _)| *key).collect();
            CliError::new(
                exit::USAGE,
                "unknown_setting",
                lang.tr("Réglage inconnu.", "Unknown setting."),
            )
            .hint(lang.tr(
                format!("Réglages : {}.", keys.join(", ")),
                format!("Settings: {}.", keys.join(", ")),
            ))
        }
        SettingsError::InvalidValue { key, expected } => CliError::new(
            exit::USAGE,
            "invalid_value",
            lang.tr(
                format!("Valeur refusée pour {key}. Attendu : {expected}"),
                format!("Invalid value for {key}. Expected: {expected}"),
            ),
        ),
        SettingsError::ApiKey => CliError::new(
            exit::USAGE,
            "api_key_refused",
            lang.tr(
                "Une clé API n'est jamais enregistrée.",
                "An API key is never stored.",
            ),
        )
        .hint(lang.tr(
            format!("Mets-la dans la variable d'environnement {API_KEY_VARIABLE}."),
            format!("Put it in the environment variable {API_KEY_VARIABLE}."),
        )),
        SettingsError::BatchAboveCap {
            requested,
            cap,
            profile,
        } => CliError::new(
            exit::USAGE,
            "batch_size_above_cap",
            lang.tr(
                format!("{requested} lignes par requête : le profil {profile} s'arrête à {cap}."),
                format!("{requested} lines per request: the profile {profile} stops at {cap}."),
            ),
        )
        .hint(lang.tr(
            "Baisse ce nombre, ou choisis un autre profil : balanced (20) ou fast (100).",
            "Lower this number, or choose another profile: balanced (20) or fast (100).",
        ))
        .details(json!({ "requested": requested, "cap": cap, "profile": profile })),
    }
}

pub async fn models(context: &Context, args: ServerArgs) -> CommandResult {
    let lang = context.lang();
    let model_args = ModelArgs {
        server: args,
        ..ModelArgs::default()
    };
    let (config, _) = resolve(context, &model_args, false)?;
    let url = config.url.clone();
    let configured = config.model.clone();
    let models = get_provider_models(config)
        .await
        .map_err(|error| provider_error(context, &format!("{url} : {error}")))?;
    let mut outcome = Outcome::new(json!({ "url": url, "models": models }))
        .title(lang.tr(format!("Modèles de {url}"), format!("Models of {url}")));
    if models.is_empty() {
        outcome.warn(
            "no_model",
            lang.tr(
                "Le serveur répond, mais ne propose aucun modèle.",
                "The server answers, but offers no model.",
            ),
        );
    }
    for model in &models {
        let mark = if *model == configured {
            Mark::Ok
        } else {
            Mark::Plain
        };
        outcome = outcome.line(mark, model);
    }
    Ok(outcome.next(lang.tr("config set model <modèle>", "config set model <model>")))
}

/// Whether the server asks for another key. The number alone proves nothing: an
/// address may hold it.
fn is_denied(message: &str) -> bool {
    ["HTTP 401", "HTTP 403"]
        .iter()
        .any(|status| message.contains(status))
}

/// The server does not answer, or refuses to.
pub fn provider_error(context: &Context, message: &str) -> CliError {
    let lang = context.lang();
    let refused = is_denied(message);
    let hint = if refused {
        lang.tr(
            format!("Le serveur refuse l'accès : vérifie la clé dans {API_KEY_VARIABLE}."),
            format!("The server denies access: check the key in {API_KEY_VARIABLE}."),
        )
    } else {
        context.told(
            lang.tr(
                "Vérifie que le serveur est lancé, puis son adresse et le modèle dans « Réglages ».",
                "Check that the server is running, then its address and the model in \"Settings\".",
            ),
            lang.tr(
                "Vérifie que le serveur est lancé, son adresse (config) et le modèle (models).",
                "Check that the server is running, its address (config) and the model (models).",
            ),
        )
    };
    CliError::new(
        exit::PROVIDER_UNAVAILABLE,
        "provider_unavailable",
        lang.tr(
            format!("Le serveur du modèle ne répond pas : {message}"),
            format!("The model server does not answer: {message}"),
        ),
    )
    .hint(hint)
}

/// Whether an address is on this computer.
pub fn is_local(url: &str) -> bool {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .is_some_and(|host| ["localhost", "127.0.0.1", "[::1]"].contains(&host.as_str()))
}

/// The error of `models` in plain words, for the menu. Its code is
/// `provider_silent` when nothing answers at all.
pub fn in_plain_words(lang: Lang, provider: &str, url: &str, error: CliError) -> CliError {
    if matches!(error.code, "missing_url" | "invalid_url") {
        return error.hint(lang.tr(
            "Choisis le serveur dans « Réglages ».",
            "Choose the server in \"Settings\".",
        ));
    }
    if error.code != "provider_unavailable" {
        return error;
    }
    // After the address, which may hold any number.
    let detail = error
        .message
        .split_once(&format!("{url} : "))
        .map_or(error.message.as_str(), |(_, detail)| detail);
    let local = is_local(url);
    let mut code = error.code;
    let (message, action) = if is_denied(detail) {
        (
            lang.tr(
                format!("Le serveur refuse l'accès : {url}"),
                format!("The server denies access: {url}"),
            ),
            lang.tr(
                format!(
                    "Il demande une clé API valable. Quitte le menu, mets la clé dans la variable \
                     {API_KEY_VARIABLE}, puis relance. Elle n'est jamais enregistrée."
                ),
                format!(
                    "It asks for a valid API key. Quit the menu, put the key in the variable \
                     {API_KEY_VARIABLE}, then start again. It is never stored."
                ),
            ),
        )
    } else {
        let action = match provider {
            "lmstudio" if local => lang.tr(
                "Ouvre LM Studio, démarre son serveur local, puis recommence.",
                "Open LM Studio, start its local server, then try again.",
            ),
            _ => lang.tr(
                "Vérifie que le serveur est démarré, son adresse dans « Réglages » et ta connexion.",
                "Check that the server is started, its address in \"Settings\" and your connection.",
            ),
        };
        let message = if detail.contains("HTTP ") {
            lang.tr(
                format!("Le serveur répond par une erreur : {url}"),
                format!("The server answers with an error: {url}"),
            )
        } else {
            code = "provider_silent";
            lang.tr(
                format!("Le serveur ne répond pas : {url}"),
                format!("The server does not answer: {url}"),
            )
        };
        (message, action)
    };
    let detail = lang.tr(format!("Détail : {detail}"), format!("Detail: {detail}"));
    CliError::new(error.exit, code, message).hint(format!("{action}\n{detail}"))
}

/// Whether `model` is one of those the server lists.
pub fn offers(models: &[String], provider: &str, model: &str) -> bool {
    // Hugging Face lists a model without the host chosen after it (`model:host`).
    let listed_as = match model.split_once(':') {
        Some((name, _)) if provider == "huggingface" => name,
        _ => model,
    };
    models.iter().any(|listed| model_matches(listed, listed_as))
}

/// The server, model and batch to use, with what must be said about them.
pub fn resolve(
    context: &Context,
    args: &ModelArgs,
    needs_model: bool,
) -> Result<(ProviderConfig, Vec<Notice>), CliError> {
    let lang = context.lang();
    let usage = |code, fr: &str, en: &str| CliError::new(exit::USAGE, code, lang.tr(fr, en));
    let settings = context.settings()?;
    let mut warnings = Vec::new();

    let ServerArgs { provider, url } = &args.server;
    if url.is_some() && provider.is_none() {
        // An address alone does not say how to talk to the server.
        return Err(usage(
            "url_without_provider",
            "--url demande aussi --provider.",
            "--url also needs --provider.",
        )
        .hint(lang.tr(
            "Ollama, même sur un pod : --provider ollama. vLLM ou autre : --provider custom.",
            "Ollama, even on a pod: --provider ollama. vLLM or other: --provider custom.",
        )));
    }
    let provider_id = provider
        .clone()
        .unwrap_or_else(|| settings.provider_id.clone());
    let same_server = provider_id == settings.provider_id;
    let preset = provider_preset(&provider_id);
    let usual = |stored: &str, preset: Option<&str>| {
        if same_server {
            stored.to_string()
        } else {
            preset.unwrap_or_default().to_string()
        }
    };
    let url = url
        .clone()
        .unwrap_or_else(|| usual(&settings.provider_url, preset.map(|preset| preset.url)));
    let model = args
        .model
        .clone()
        .unwrap_or_else(|| usual(&settings.provider_model, preset.map(|preset| preset.model)));
    if url.trim().is_empty() && context.in_menu {
        return Err(usage(
            "missing_url",
            "Ce serveur n'a pas d'adresse : donne-la dans « Réglages ».",
            "This server has no address: give it in \"Settings\".",
        ));
    }
    if url.trim().is_empty() {
        return Err(usage(
            "missing_url",
            "Ce serveur n'a pas d'adresse habituelle : ajoute --url, ou config set url <adresse>.",
            "This server has no usual address: add --url, or config set url <address>.",
        ));
    }
    if !is_plain_server_url(&url) {
        return Err(usage(
            "invalid_url",
            "Adresse de serveur refusée. Attendu : http(s)://hôte[:port]/v1, sans identifiant, \
             mot de passe ni paramètre.",
            "Invalid server address. Expected: http(s)://host[:port]/v1, without user, password \
             or parameter.",
        ));
    }
    if needs_model && model.trim().is_empty() && context.in_menu {
        return Err(usage(
            "missing_model",
            "Aucun modèle choisi : choisis-en un dans « Réglages ».",
            "No model chosen: choose one in \"Settings\".",
        ));
    }
    if needs_model && model.trim().is_empty() {
        return Err(usage(
            "missing_model",
            "Aucun modèle choisi : ajoute --model, ou config set model <modèle>.",
            "No model chosen: add --model, or config set model <model>.",
        )
        .hint(lang.tr(
            "La commande « models » liste ceux du serveur.",
            "The command \"models\" lists those of the server.",
        )));
    }

    let profile = args
        .profile
        .as_deref()
        .and_then(ResourceProfile::from_name)
        .unwrap_or(settings.resource_profile);
    let batch_size = match args.batch_size {
        Some(asked) => {
            let asked = asked as usize;
            check_batch_size(asked, profile).map_err(|error| settings_error(context, error))?;
            asked
        }
        None if profile != settings.resource_profile => profile.default_batch_size(),
        None => settings.batch_size,
    };
    let mut config = ProviderConfig {
        provider_id,
        url,
        model,
        api_key: api_key(),
        batch_size,
        resource_profile: profile,
    };
    let effective = config.effective_batch_size();
    if needs_model && effective != batch_size {
        warnings.push(Notice {
            code: "batch_size_reduced",
            message: lang.tr(
                format!(
                    "Les réglages demandent {batch_size} lignes par requête, le profil {} en \
                     permet {effective} : {effective} seront envoyées.",
                    profile.name()
                ),
                format!(
                    "The settings ask for {batch_size} lines per request, the profile {} allows \
                     {effective}: {effective} will be sent.",
                    profile.name()
                ),
            ),
        });
    }
    config.batch_size = effective;
    Ok((config, warnings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_is_found_as_the_servers_list_it() {
        let models = ["gemma4:latest".to_string(), "Qwen/Qwen3-8B".to_string()];
        assert!(offers(&models, "ollama", "gemma4"));
        assert!(offers(&models, "ollama", "gemma4:latest"));
        assert!(!offers(&models, "ollama", "gemma4:e4b"));
        assert!(offers(&models, "huggingface", "Qwen/Qwen3-8B:nscale"));
        assert!(!offers(&models, "ollama", ""));
    }

    #[test]
    fn a_refused_key_is_not_a_silent_server() {
        let url = "http://localhost:4010/v1";
        let plain = |detail: &str| {
            let error = CliError::new(
                exit::PROVIDER_UNAVAILABLE,
                "provider_unavailable",
                format!("Le serveur du modèle ne répond pas : {url} : {detail}"),
            );
            in_plain_words(Lang::Fr, "ollama", url, error)
        };
        let refused = plain("HTTP 401 Unauthorized");
        assert!(refused.message.contains("refuse l'accès"), "{refused:?}");
        assert!(refused.hint.unwrap().contains(API_KEY_VARIABLE));
        let silent = plain("connection refused");
        assert!(silent.message.contains("ne répond pas"), "{silent:?}");
        assert_eq!(silent.code, "provider_silent");
        let error = plain("HTTP 502 Bad Gateway");
        assert_eq!(error.code, "provider_unavailable");
        assert!(is_local(url) && !is_local("https://pod.example/v1"));
    }

    #[test]
    fn an_address_that_holds_403_is_not_a_refusal() {
        for (message, denied) in [
            ("HTTP 401 Unauthorized", true),
            ("HTTP 403 Forbidden", true),
            (
                "error sending request for url (http://127.0.0.1:40359/v1/models)",
                false,
            ),
            ("https://pod401x.example/v1 : HTTP 502 Bad Gateway", false),
        ] {
            assert_eq!(is_denied(message), denied, "{message}");
        }
    }
}
