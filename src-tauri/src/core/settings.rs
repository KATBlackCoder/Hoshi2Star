//! `settings.json`, shared by the app and the command-line tool (plan CL,
//! CL-D5).
//!
//! The app reads and writes the same file through `src/stores/settings.ts`:
//! same keys, same fallback to the former `ollama_*` keys, same defaults. The
//! two must change together. A key this version does not know is kept.
//!
//! An API key is never stored: the app keeps it in memory, the command-line
//! tool reads it from the environment (CL-D6).

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Map, Value};
use thiserror::Error;

use crate::domain::types::ResourceProfile;
use crate::llm::provider::{DEFAULT_BATCH_SIZE, DEFAULT_OLLAMA_MODEL, DEFAULT_OLLAMA_URL};
use crate::utils::atomic;
use crate::utils::language::normalize_language;

/// A server the app offers by name (`PROVIDER_PRESETS`, `src/lib/constants.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderPreset {
    pub id: &'static str,
    /// Empty when there is no usual address or model.
    pub url: &'static str,
    pub model: &'static str,
}

pub const PROVIDER_PRESETS: [ProviderPreset; 5] = [
    ProviderPreset {
        id: "ollama",
        url: DEFAULT_OLLAMA_URL,
        model: DEFAULT_OLLAMA_MODEL,
    },
    ProviderPreset {
        id: "lmstudio",
        url: "http://localhost:1234/v1",
        model: "",
    },
    ProviderPreset {
        id: "huggingface",
        url: "https://router.huggingface.co/v1",
        model: "Qwen/Qwen3-8B",
    },
    ProviderPreset {
        id: "openai",
        url: "https://api.openai.com/v1",
        model: "",
    },
    ProviderPreset {
        id: "custom",
        url: "",
        model: "",
    },
];

pub fn provider_preset(id: &str) -> Option<ProviderPreset> {
    PROVIDER_PRESETS.into_iter().find(|preset| preset.id == id)
}

/// Languages offered by name, code then own name (`GAME_LANGUAGES`,
/// `src/lib/constants.ts`). Any other valid code is accepted too.
pub const GAME_LANGUAGES: [(&str, &str); 9] = [
    ("ja", "日本語"),
    ("en", "English"),
    ("fr", "Français"),
    ("es", "Español"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("pt", "Português"),
    ("ko", "한국어"),
    ("zh", "中文"),
];

impl ResourceProfile {
    /// Every profile, with its name in the file.
    pub const NAMES: [(&'static str, Self); 3] = [
        ("eco", Self::Eco),
        ("balanced", Self::Balanced),
        ("fast", Self::Fast),
    ];

    pub fn from_name(name: &str) -> Option<Self> {
        Self::NAMES
            .into_iter()
            .find_map(|(known, profile)| (known == name).then_some(profile))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Eco => "eco",
            Self::Balanced => "balanced",
            Self::Fast => "fast",
        }
    }

    /// Batch size chosen with the profile (`RESOURCE_PROFILES`, `constants.ts`).
    pub fn default_batch_size(self) -> usize {
        match self {
            Self::Eco => 8,
            Self::Balanced => DEFAULT_BATCH_SIZE,
            Self::Fast => 50,
        }
    }
}

/// Field names are the keys of the file.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Settings {
    pub provider_id: String,
    pub provider_url: String,
    pub provider_model: String,
    pub batch_size: usize,
    pub resource_profile: ResourceProfile,
    pub theme: String,
    pub language: String,
    pub default_source_lang: String,
    pub default_target_lang: String,
    pub developer_tools: bool,
    /// Minutes of work before an automatic rest.
    pub rest_every_mins: u64,
    /// Length of a rest; 0 disables it.
    pub rest_mins: u64,
    /// Folder of the games to translate, empty for the usual one. Only the
    /// menu of the command-line tool uses it: the app keeps it untouched.
    pub games_dir: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            provider_id: "ollama".into(),
            provider_url: DEFAULT_OLLAMA_URL.into(),
            provider_model: DEFAULT_OLLAMA_MODEL.into(),
            batch_size: DEFAULT_BATCH_SIZE,
            resource_profile: ResourceProfile::Balanced,
            theme: "dark".into(),
            language: "fr".into(),
            default_source_lang: "ja".into(),
            default_target_lang: "fr".into(),
            developer_tools: false,
            rest_every_mins: 20,
            rest_mins: 3,
            games_dir: String::new(),
        }
    }
}

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("cannot read {path}: {reason}")]
    Unreadable { path: PathBuf, reason: String },
    #[error("cannot write {path}: {source}")]
    NotWritten {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("unknown setting: {0}")]
    UnknownKey(String),
    /// The value is never repeated: it may be a secret put in the wrong place.
    #[error("invalid value for {key}: expected {expected}")]
    InvalidValue { key: &'static str, expected: String },
    /// The setting looks like an API key.
    #[error("an API key is never stored")]
    ApiKey,
    #[error("batch size {requested} is above the limit of the profile {profile} ({cap})")]
    BatchAboveCap {
        requested: usize,
        cap: usize,
        profile: &'static str,
    },
}

/// The keys [`SettingsFile::set`] accepts, and what each one takes.
pub const SETTING_KEYS: [(&str, &str); 13] = [
    ("provider_id", "ollama|lmstudio|huggingface|openai|custom"),
    ("provider_url", "http(s)://…/v1"),
    ("provider_model", "…"),
    ("batch_size", "1-100"),
    ("resource_profile", "eco|balanced|fast"),
    ("theme", "light|dark"),
    ("language", "fr|en"),
    ("default_source_lang", "ja, en, zh…"),
    ("default_target_lang", "fr, en, es…"),
    ("developer_tools", "true|false"),
    ("rest_every_mins", "1-1440"),
    ("rest_mins", "0-1440"),
    ("games_dir", "/…"),
];

/// Full key of a setting, from the key itself or its short name.
fn canonical_key(name: &str) -> Result<&'static str, SettingsError> {
    let name = name.trim().to_ascii_lowercase().replace('-', "_");
    let full = match name.as_str() {
        "provider" => "provider_id",
        "url" => "provider_url",
        "model" => "provider_model",
        "profile" => "resource_profile",
        "from" => "default_source_lang",
        "to" => "default_target_lang",
        "rest_every" => "rest_every_mins",
        "rest" => "rest_mins",
        "games" => "games_dir",
        other => other,
    };
    if let Some((key, _)) = SETTING_KEYS.into_iter().find(|(key, _)| *key == full) {
        return Ok(key);
    }
    let compact = full.replace('_', "");
    if ["key", "token", "secret", "password"]
        .iter()
        .any(|word| compact.contains(word))
    {
        return Err(SettingsError::ApiKey);
    }
    Err(SettingsError::UnknownKey(name))
}

/// A server address as it may be stored and shown: `http(s)`, and nothing that
/// could carry a secret (`user:password@`, `?key=…`).
pub fn is_plain_server_url(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
    })
}

/// Refuse a batch size the profile would reduce without saying so.
pub fn check_batch_size(requested: usize, profile: ResourceProfile) -> Result<(), SettingsError> {
    let cap = profile.batch_size_cap();
    if requested > cap {
        return Err(SettingsError::BatchAboveCap {
            requested,
            cap,
            profile: profile.name(),
        });
    }
    Ok(())
}

/// The file as it is on disk, unknown keys included.
#[derive(Debug)]
pub struct SettingsFile {
    path: PathBuf,
    values: Map<String, Value>,
}

impl SettingsFile {
    /// A missing file is an empty one. A damaged one is an error: writing it
    /// again would erase what the user could still repair.
    pub fn load(data_dir: &Path) -> Result<Self, SettingsError> {
        let path = data_dir.join("settings.json");
        let unreadable = |reason: String| SettingsError::Unreadable {
            path: path.clone(),
            reason,
        };
        let values = match std::fs::read(&path) {
            Ok(bytes) => {
                serde_json::from_slice(&bytes).map_err(|error| unreadable(error.to_string()))?
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Map::new(),
            Err(error) => return Err(unreadable(error.to_string())),
        };
        Ok(Self { path, values })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The effective settings. A value of the wrong type counts as absent.
    pub fn settings(&self) -> Settings {
        let text = |keys: &[&str], default: String| {
            keys.iter()
                .find_map(|key| self.values.get(*key).and_then(Value::as_str))
                .map_or(default, str::to_string)
        };
        let number = |key: &str, default: u64| {
            self.values
                .get(key)
                .and_then(|value| value.as_u64().or_else(|| value.as_f64().map(|n| n as u64)))
                .unwrap_or(default)
        };
        let default = Settings::default();
        Settings {
            provider_id: text(&["provider_id"], default.provider_id),
            provider_url: text(&["provider_url", "ollama_url"], default.provider_url),
            provider_model: text(&["provider_model", "ollama_model"], default.provider_model),
            batch_size: number("batch_size", default.batch_size as u64) as usize,
            resource_profile: self
                .values
                .get("resource_profile")
                .and_then(Value::as_str)
                .and_then(ResourceProfile::from_name)
                .unwrap_or_default(),
            theme: text(&["theme"], default.theme),
            language: text(&["language"], default.language),
            default_source_lang: text(&["default_source_lang"], default.default_source_lang),
            default_target_lang: text(&["default_target_lang"], default.default_target_lang),
            developer_tools: self
                .values
                .get("developer_tools")
                .and_then(Value::as_bool)
                .unwrap_or(default.developer_tools),
            rest_every_mins: number("rest_every_mins", default.rest_every_mins),
            rest_mins: number("rest_mins", default.rest_mins),
            games_dir: text(&["games_dir"], default.games_dir),
        }
    }

    /// Change several settings at once, or none if one of them is refused.
    ///
    /// Like in the app, choosing a server brings its usual address and model,
    /// and choosing a profile brings its batch size, unless they are given too.
    pub fn set(&mut self, changes: &[(String, String)]) -> Result<Settings, SettingsError> {
        let changes = changes
            .iter()
            .map(|(name, value)| Ok((canonical_key(name)?, value.trim())))
            .collect::<Result<Vec<_>, SettingsError>>()?;
        let given = |key: &str| changes.iter().any(|(changed, _)| *changed == key);
        let mut settings = self.settings();

        for (key, value) in &changes {
            set_one(&mut settings, key, value)?;
        }
        if given("provider_id") && settings.provider_id != self.settings().provider_id {
            if let Some(preset) = provider_preset(&settings.provider_id) {
                if !given("provider_url") {
                    settings.provider_url = preset.url.into();
                }
                if !given("provider_model") {
                    settings.provider_model = preset.model.into();
                }
            }
        }
        if given("resource_profile") && !given("batch_size") {
            settings.batch_size = settings.resource_profile.default_batch_size();
        }
        if given("resource_profile") || given("batch_size") {
            check_batch_size(settings.batch_size, settings.resource_profile)?;
        }

        // Only what changed is written, but a server always as a whole: the
        // app must never pair the address of one with the model of another.
        let server = ["provider_id", "provider_url", "provider_model"];
        let server_changed = server.iter().any(|key| given(key));
        let batch_changed = given("resource_profile") || given("batch_size");
        let Ok(Value::Object(all)) = serde_json::to_value(&settings) else {
            unreachable!("settings are a plain structure");
        };
        for (key, value) in all {
            if given(&key)
                || (server_changed && server.contains(&key.as_str()))
                || (batch_changed && key == "batch_size")
            {
                self.values.insert(key, value);
            }
        }
        Ok(settings)
    }

    pub fn save(&self) -> Result<(), SettingsError> {
        let not_written = |source| SettingsError::NotWritten {
            path: self.path.clone(),
            source,
        };
        let bytes = serde_json::to_vec_pretty(&self.values)
            .map_err(|error| not_written(std::io::Error::from(error)))?;
        atomic::write(&self.path, &bytes).map_err(not_written)
    }
}

fn set_one(settings: &mut Settings, key: &'static str, value: &str) -> Result<(), SettingsError> {
    let invalid = || SettingsError::InvalidValue {
        key,
        expected: SETTING_KEYS
            .iter()
            .find(|(known, _)| *known == key)
            .map(|(_, expected)| expected.to_string())
            .unwrap_or_default(),
    };
    let one_of = |accepted: &[&str]| {
        accepted
            .contains(&value)
            .then(|| value.to_string())
            .ok_or_else(invalid)
    };
    let number = |min: u64, max: u64| {
        value
            .parse::<u64>()
            .ok()
            .filter(|number| (min..=max).contains(number))
            .ok_or_else(invalid)
    };
    let language = || normalize_language(Some(value.to_string()), "").map_err(|_| invalid());
    match key {
        "provider_id" => {
            settings.provider_id = provider_preset(value).ok_or_else(invalid)?.id.into();
        }
        "provider_url" if is_plain_server_url(value) => settings.provider_url = value.into(),
        "provider_model" if !value.is_empty() => settings.provider_model = value.into(),
        "batch_size" => settings.batch_size = number(1, 100)? as usize,
        "resource_profile" => {
            settings.resource_profile = ResourceProfile::from_name(value).ok_or_else(invalid)?;
        }
        "theme" => settings.theme = one_of(&["light", "dark"])?,
        "language" => settings.language = one_of(&["fr", "en"])?,
        "default_source_lang" => settings.default_source_lang = language()?,
        "default_target_lang" => settings.default_target_lang = language()?,
        "developer_tools" => settings.developer_tools = one_of(&["true", "false"])? == "true",
        "rest_every_mins" => settings.rest_every_mins = number(1, 1440)?,
        "rest_mins" => settings.rest_mins = number(0, 1440)?,
        // Read from any current folder, so never a relative one.
        "games_dir" if value.is_empty() || Path::new(value).is_absolute() => {
            settings.games_dir = value.into();
        }
        _ => return Err(invalid()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP_SETTINGS: &str = include_str!("../../../src/stores/settings.ts");
    const APP_CONSTANTS: &str = include_str!("../../../src/lib/constants.ts");

    fn pairs(changes: &[(&str, &str)]) -> Vec<(String, String)> {
        changes
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    fn empty() -> (tempfile::TempDir, SettingsFile) {
        let dir = tempfile::tempdir().unwrap();
        let file = SettingsFile::load(dir.path()).unwrap();
        (dir, file)
    }

    /// The TypeScript side cannot be called from here: compare its text.
    #[test]
    fn keys_and_defaults_match_the_app() {
        for (key, _) in SETTING_KEYS {
            // Unknown to the app, which keeps it (`settings.test.ts`).
            if key == "games_dir" {
                continue;
            }
            assert!(APP_SETTINGS.contains(&format!("\"{key}\"")), "{key}");
        }
        for line in [
            "providerId: \"ollama\"",
            "batchSize: DEFAULT_BATCH_SIZE",
            "resourceProfile: \"balanced\"",
            "theme: \"dark\"",
            "language: \"fr\"",
            "defaultSourceLang: \"ja\"",
            "defaultTargetLang: \"fr\"",
            "developerTools: false",
            "restEveryMins: 20",
            "restMins: 3",
        ] {
            assert!(APP_SETTINGS.contains(line), "{line}");
        }
        let default = Settings::default();
        assert!(APP_CONSTANTS.contains(&format!("\"{}\"", default.provider_url)));
        assert!(APP_CONSTANTS.contains(&format!("\"{}\"", default.provider_model)));
        for (name, profile) in ResourceProfile::NAMES {
            assert_eq!(profile.name(), name);
            let size = match profile {
                ResourceProfile::Balanced => "DEFAULT_BATCH_SIZE".to_string(),
                other => other.default_batch_size().to_string(),
            };
            assert!(
                APP_CONSTANTS.contains(&format!("{{ id: \"{name}\", batchSize: {size} }}")),
                "{name}"
            );
        }
    }

    #[test]
    fn languages_match_the_app() {
        let start = APP_CONSTANTS.find("GAME_LANGUAGES").unwrap();
        let end = start + APP_CONSTANTS[start..].find("] as const").unwrap();
        let block = &APP_CONSTANTS[start..end];
        assert_eq!(block.matches("code: \"").count(), GAME_LANGUAGES.len());
        for (code, label) in GAME_LANGUAGES {
            let entry = format!("{{ code: \"{code}\", label: \"{label}\" }}");
            assert!(block.contains(&entry), "{code}");
        }
    }

    #[test]
    fn server_presets_match_the_app() {
        let start = APP_CONSTANTS.find("PROVIDER_PRESETS").unwrap();
        let end = start + APP_CONSTANTS[start..].find("] as const").unwrap();
        let block = &APP_CONSTANTS[start..end];
        assert_eq!(block.matches("id: \"").count(), PROVIDER_PRESETS.len());
        for preset in PROVIDER_PRESETS {
            let from = block.find(&format!("id: \"{}\"", preset.id)).unwrap();
            let entry = &block[from..from + block[from..].find('}').unwrap()];
            // Ollama's values are the constants checked above.
            if preset.id != "ollama" {
                assert!(entry.contains(&format!("url: \"{}\"", preset.url)));
                assert!(entry.contains(&format!("model: \"{}\"", preset.model)));
            }
        }
    }

    #[test]
    fn another_server_brings_its_address_and_model() {
        let (_dir, mut file) = empty();
        let settings = file.set(&pairs(&[("provider", "huggingface")])).unwrap();
        assert_eq!(settings.provider_url, "https://router.huggingface.co/v1");
        assert_eq!(settings.provider_model, "Qwen/Qwen3-8B");
        // The same one again keeps what the user chose for it.
        file.set(&pairs(&[("model", "autre")])).unwrap();
        let settings = file.set(&pairs(&[("provider", "huggingface")])).unwrap();
        assert_eq!(settings.provider_model, "autre");
    }

    #[test]
    fn a_profile_brings_its_batch_size() {
        let (_dir, mut file) = empty();
        assert_eq!(
            file.set(&pairs(&[("profile", "eco")])).unwrap().batch_size,
            8
        );
        assert!(matches!(
            file.set(&pairs(&[("batch_size", "9")])),
            Err(SettingsError::BatchAboveCap { cap: 8, .. })
        ));
        let settings = file
            .set(&pairs(&[("batch_size", "100"), ("profile", "fast")]))
            .unwrap();
        assert_eq!(settings.batch_size, 100, "the order does not matter");
    }

    #[test]
    fn a_refused_value_changes_nothing() {
        let (dir, mut file) = empty();
        for (key, value) in [
            ("url", "pod.test"),
            ("url", "ftp://pod.test/v1"),
            ("url", "https://pod.test/v1?key=abc"),
            ("model", " "),
            ("batch_size", "0"),
            ("language", "de"),
            ("to", "français"),
            ("rest", "-1"),
            ("games", "Jeux"),
        ] {
            let error = file
                .set(&pairs(&[("theme", "light"), (key, value)]))
                .unwrap_err();
            assert!(matches!(error, SettingsError::InvalidValue { .. }), "{key}");
        }
        assert!(matches!(
            file.set(&pairs(&[("nimporte", "x")])),
            Err(SettingsError::UnknownKey(_))
        ));
        file.save().unwrap();
        let file = SettingsFile::load(dir.path()).unwrap();
        assert_eq!(file.settings(), Settings::default());
    }
}
