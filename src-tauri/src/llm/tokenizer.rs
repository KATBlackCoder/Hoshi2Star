//! Placeholder tokenizer — protects RPG Maker escape codes from LLM corruption.
//!
//! Reference: `docs/engines/mv-mz-placeholders.md`
//!
//! ## Workflow
//! ```text
//! Source : "Vous avez \V[12] pièces et \N[1] vous attend."
//!   ① tokenize  → "Vous avez ⟦ph_0⟧ pièces et ⟦ph_1⟧ vous attend."
//!   ② LLM       → "You have ⟦ph_0⟧ coins and ⟦ph_1⟧ is waiting."
//!   ③ validate  → all tokens present, none duplicated ✓
//!   ④ restore   → "You have \V[12] coins and \N[1] is waiting."
//! ```
//!
//! If a token is missing, duplicated or invented in the LLM response,
//! [`Tokenized::restore`] returns an error and the segment must be retried.

use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::engines::wolf::layout::is_fitted_key;
use crate::engines::wolf::layout::text::split_face_prefix;
use crate::engines::wolf::line_breaks::{self, LinePlan};

// ---------------------------------------------------------------------------
// Regex patterns (compiled once at first use)
// ---------------------------------------------------------------------------

/// Groupe G — Yanfly name box `\n<Name>`. Handled in a dedicated FIRST pass:
/// only the structure (`\n<` and `>`) becomes tokens, the name stays inline so
/// the LLM can translate it (and terminology rules apply). The main engine regex
/// then runs on the result, which also tokenizes codes nested inside the name
/// box (e.g. `\n<\C[6]ハルカ>`).
static RE_NAMEBOX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\n<([^>]+)>").expect("RE_NAMEBOX regex must compile"));

/// MV/MZ combined: Groupe A + Groupe B + Groupe D (MV `[%n]` form) + Groupe E + Groupe F (plugins).
/// NOTE: `\PX/\PY/\FS` (Groupe C) are NOT included — they are MZ-only.
/// NOTE: Groupe G (`\n<Name>`) is NOT here — consumed by the RE_NAMEBOX pass beforehand.
static RE_MVMZ: LazyLock<Regex> = LazyLock::new(|| {
    // Inside a character class [..], only \\ needs escaping — other chars are literal.
    // Characters matched after the leading backslash: G \ $ . | ! > < ^ { } #
    // Groupe E MUST come before Groupe A to avoid partial matches on \+word.
    // Groupe F MUST come before Groupe A — multi-letter plugin codes (\FF[a_0_001], \AA[FF])
    // that carry an alphanumeric argument not matched by Groupe A's \d+ restriction.
    // \n (literal newline U+000A) is tokenized last — preserves structural line breaks
    // in multi-line fields (description, profile) so the segment stays on one line.
    Regex::new(
        r"(?x)
          \\[+\-]\w+\[\d+\]         # Groupe E — plugin codes (\+switch[n], \-var[n], …)
        | \\[A-Za-z]{1,3}\[[A-Za-z0-9_]+\]  # Groupe F — plugin alphanum codes (\FF[a_0_001], \AA[FF])
        | \\[VNPCIvnpci]\[\d+\]    # Groupe A — codes avec argument numérique (maj + min)
        | \\[G\\$.|!><^{}\#]        # Groupe B — codes sans argument (incl. \# scene titles)
        | \[%\d+\]                 # Groupe D (MV) — [%1] [%2] …
        | \n                       # structural line break (description/profile fields)
        ",
    )
    .expect("RE_MVMZ regex must compile")
});

/// MZ-only: Groupe C (before A!) + Groupe A + Groupe B + Groupe D (MZ bare `%n` form) + Groupe E + Groupe F.
/// Groupe C MUST come before Groupe A to prevent `\P` from consuming `\PX`/`\PY`/`\FS`.
/// Groupe F comes after Groupe C (so \PX[100] is captured by C first) but before Groupe A.
/// NOTE: Groupe G (`\n<Name>`) is NOT here — consumed by the RE_NAMEBOX pass beforehand.
static RE_MZONLY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?x)
          \\[+\-]\w+\[\d+\]                # Groupe E — plugin codes (\+switch[n], …)
        | \\(?:PX|PY|FS|px|py|fs)\[\d+\]  # Groupe C — MZ position/font codes (avant A!)
        | \\[A-Za-z]{1,3}\[[A-Za-z0-9_]+\]  # Groupe F — plugin alphanum codes (\FF[a_0_001], \AA[FF])
        | \\[VNPCIvnpci]\[\d+\]            # Groupe A — codes avec argument numérique (maj + min)
        | \\[G\\$.|!><^{}\#]               # Groupe B — codes sans argument (incl. \# scene titles)
        | %\d+                             # Groupe D (MZ) — %1 %2 … (sans crochets)
        | \n                               # structural line break (description/profile fields)
        ",
    )
    .expect("RE_MZONLY regex must compile")
});

/// A technical mark, as we write it (`⟦ph_0⟧`) or as a model distorts it:
/// `⟦ph_N⟧` copied from the prompt, another case, separator or bracket, cut or
/// without brackets. Other text between `⟦ ⟧` belongs to the game.
static RE_MARK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?ix)
          [⟦〚][\s/]*(?:(?:ph|placeholder)(?:_(?-u:\w)*|[\s\-]*(?:\d+|n))?|\d+)?\s*[⟧〛]
        | [⟦〚][\s/]*(?:ph|placeholder)(?:_(?-u:\w)*|[\s\-]*\d+)   # closing bracket lost
        | (?-u:\b)ph_(?:\d+|n)(?-u:\b)                            # both brackets lost
        ",
    )
    .expect("RE_MARK regex must compile")
});

/// Marks of `text` that `source` does not have, once each: the model invented
/// them, and the game would show them. The single rule for an answer
/// ([`Tokenized::restore`]), the QA and the translation memory.
pub fn unknown_marks<'t>(source: &str, text: &'t str) -> Vec<&'t str> {
    let mut unknown: Vec<&str> = Vec::new();
    for mark in RE_MARK.find_iter(text).map(|found| found.as_str()) {
        if !unknown.contains(&mark) && !RE_MARK.find_iter(source).any(|own| own.as_str() == mark) {
            unknown.push(mark);
        }
    }
    unknown
}

/// First number for our tokens: after those the game itself may contain.
fn first_free_token(text: &str) -> usize {
    static RE_TOKEN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"⟦ph_(\d+)⟧").expect("RE_TOKEN regex must compile"));
    RE_TOKEN
        .captures_iter(text)
        .filter_map(|caps| caps[1].parse::<u32>().ok())
        .max()
        .map_or(0, |highest| highest as usize + 1)
}

// ---------------------------------------------------------------------------
// Public types
// ---------------------------------------------------------------------------

/// Which placeholder variant to apply.
///
/// - `MvMz`   — Patterns A + B + D(`[%n]`). Use for MV games and MZ dialogue.
/// - `MzOnly` — Patterns C + A + B + D(`%n`). Use for MZ `System.json > terms` only.
/// - `Wolf`   — Wolf RPG specific patterns (ruby, DB refs, sys vars, alignment).
/// - `WolfMessage` — `Wolf` for a message (command 101): its soft line breaks
///   are joined instead of tokenized (plan WR-E6, see [`line_breaks`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Engine {
    /// RPG Maker MV *or* MZ dialogue files — patterns A, B, D[%n]
    MvMz,
    /// MZ `System.json > terms` — patterns C, A, B, D[%n bare]
    MzOnly,
    /// Wolf RPG — ruby, DB refs, sys/self vars, alignment, display control
    Wolf,
    /// Wolf RPG message — `Wolf` patterns; only structural line breaks are
    /// tokens, soft ones are sent joined and broken again after the response
    WolfMessage,
}

impl Engine {
    /// Map a project's `engine` field (`"wolf"`, `"mv_mz"`, `"vx_ace"`, `"bakin"`, …)
    /// to the placeholder pattern set to use. Only `"wolf"` gets Wolf-specific
    /// patterns; every other engine shares the RPG Maker (MV/MZ) patterns.
    pub fn from_project_engine(engine: &str) -> Self {
        if crate::engines::detector::Engine::from_db_str(engine)
            == Some(crate::engines::detector::Engine::Wolf)
        {
            Engine::Wolf
        } else {
            Engine::MvMz
        }
    }

    /// Placeholder syntax for one persisted segment — the single rule shared by
    /// the LLM pipeline, QA and terminology.
    ///
    /// RPG Maker formats System terms (`terms.messages`) and plugin message
    /// templates with `String.prototype.format`, whose bare `%1`, `%2`… must
    /// survive translation. Those segments use [`Engine::MzOnly`], the only
    /// pattern set that tokenizes bare `%n`; its extra MZ-only codes never occur
    /// in MV text, so it is safe for both. Templates declare themselves via
    /// `{"placeholderSyntax":"format"}` in `context_json`. A Wolf RPG message,
    /// known by its `json_key` (map or common event, not a choice), uses
    /// [`Engine::WolfMessage`]. Everything else keeps
    /// [`Engine::from_project_engine`].
    pub fn for_segment(
        project_engine: &str,
        segment_kind: &str,
        context_json: Option<&str>,
        json_key: Option<&str>,
    ) -> Self {
        match Self::from_project_engine(project_engine) {
            Engine::Wolf if json_key.is_some_and(is_fitted_key) => Engine::WolfMessage,
            Engine::MvMz
                if segment_kind == "system_term" || declares_format_template(context_json) =>
            {
                Engine::MzOnly
            }
            base => base,
        }
    }
}

/// `context_json` key/value through which an extractor marks a segment as a
/// `%n` format template (see [`Engine::for_segment`]).
pub const PLACEHOLDER_SYNTAX_KEY: &str = "placeholderSyntax";
pub const PLACEHOLDER_SYNTAX_FORMAT: &str = "format";

fn declares_format_template(context_json: Option<&str>) -> bool {
    context_json
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
        .and_then(|value| {
            value
                .get(PLACEHOLDER_SYNTAX_KEY)
                .and_then(serde_json::Value::as_str)
                .map(|syntax| syntax == PLACEHOLDER_SYNTAX_FORMAT)
        })
        .unwrap_or(false)
}

/// Map from token (`⟦ph_0⟧`) to original placeholder (`\V[12]`).
pub type PlaceholderMap = HashMap<String, String>;

/// Result of tokenizing a text segment.
#[derive(Debug)]
pub struct Tokenized {
    /// Text with placeholders replaced by opaque tokens.
    pub text: String,
    /// Map of token → original placeholder for later restoration.
    pub map: PlaceholderMap,
    /// Source lines per block when soft line breaks were joined
    /// ([`Engine::WolfMessage`]): the response is broken again on restore.
    pub line_plan: Option<LinePlan>,
    /// Leading Wolf face prefix `@N\n` ([`Engine::Wolf`],
    /// [`Engine::WolfMessage`]), empty if none. The engine reads it only as
    /// the first characters of a message, so it is never sent to the LLM
    /// (which could move it): it is put back in front on restore (plan FP).
    pub face_prefix: String,
}

impl Tokenized {
    /// Refuse a mark that was not sent, then [`Tokenizer::restore`], then, for
    /// a Wolf message whose soft line breaks
    /// were joined, break each block again into its source's number of lines
    /// (plan WR-E6), and finally put the face prefix back in front (plan FP).
    /// An empty response stays empty: the prefix alone is no translation, and
    /// the pipeline must still see the segment as failed.
    pub fn restore(&self, response: &str) -> Result<String, TokenizerError> {
        let restored = Tokenizer::restore(response, &self.map)?;
        if let Some(mark) = unknown_marks(&self.text, response).first() {
            return Err(TokenizerError::UnknownPlaceholder {
                mark: mark.to_string(),
            });
        }
        let body = match &self.line_plan {
            Some(plan) => line_breaks::rebreak(&restored, plan),
            None => restored,
        };
        if body.trim().is_empty() {
            return Ok(body);
        }
        Ok(format!("{}{body}", self.face_prefix))
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TokenizerError {
    #[error("LLM response is missing placeholder token '{uuid}' (original: '{original}')")]
    MissingPlaceholder { uuid: String, original: String },
    #[error("LLM response contains duplicate placeholder token '{uuid}'")]
    DuplicatePlaceholder { uuid: String },
    #[error("LLM response contains '{mark}', a placeholder token that was not sent")]
    UnknownPlaceholder { mark: String },
    #[error(
        "restored text has {found} intact '\\n<…>' name box(es) but {expected} were tokenized — the LLM reordered or split the pair tokens"
    )]
    BrokenNameBox { expected: usize, found: usize },
}

// ---------------------------------------------------------------------------
// Tokenizer
// ---------------------------------------------------------------------------

pub struct Tokenizer;

impl Tokenizer {
    /// Replace all placeholders in `text` with opaque tokens `⟦ph_0⟧`, `⟦ph_1⟧`, …
    ///
    /// For MV/MZ, a first pass splits Yanfly name boxes: `\n<ハルカ>` becomes
    /// `⟦ph_0⟧ハルカ⟦ph_1⟧` (ph_0 = `\n<`, ph_1 = `>`) so the name itself stays
    /// visible to the LLM and gets translated. The engine regex then tokenizes
    /// everything else, including codes nested inside the name box.
    ///
    /// For Wolf, the leading face prefix `@N\n` is detached first and kept in
    /// [`Tokenized::face_prefix`]: everything below only sees the body, and
    /// the LLM never sees the prefix (plan FP).
    ///
    /// Returns a `Tokenized` value containing the modified text and the
    /// token→original map needed for `restore`.
    pub fn tokenize(text: &str, engine: Engine) -> Tokenized {
        let mut map = PlaceholderMap::new();
        let mut counter = first_free_token(text);

        let (face_prefix, text) = match engine {
            Engine::Wolf | Engine::WolfMessage => split_face_prefix(text),
            Engine::MvMz | Engine::MzOnly => ("", text),
        };

        // Structural edge decoration belongs to the game UI, not to the word
        // being translated. Protect it exactly like an engine placeholder so
        // `-----エネミー` can become `-----Enemy` without teaching the glossary
        // that dashes are part of the term.
        let protected_edges = protect_edge_decoration(text, &mut map, &mut counter);

        // Pass 1 — name box structure only (name left inline, translatable).
        let pass1 = match engine {
            Engine::MvMz | Engine::MzOnly => RE_NAMEBOX
                .replace_all(&protected_edges, |caps: &regex::Captures| {
                    let open = format!("⟦ph_{counter}⟧");
                    counter += 1;
                    let close = format!("⟦ph_{counter}⟧");
                    counter += 1;
                    map.insert(open.clone(), r"\n<".to_string());
                    map.insert(close.clone(), ">".to_string());
                    format!("{open}{}{close}", &caps[1])
                })
                .into_owned(),
            Engine::Wolf | Engine::WolfMessage => protected_edges,
        };

        // A Wolf message's soft line breaks are sent joined (plan WR-E6).
        let soft = match engine {
            Engine::WolfMessage => line_breaks::soft_breaks(&pass1),
            Engine::MvMz | Engine::MzOnly | Engine::Wolf => None,
        };

        // Pass 2 — engine placeholder patterns on the remaining text.
        let re = match engine {
            Engine::MvMz => &*RE_MVMZ,
            Engine::MzOnly => &*RE_MZONLY,
            Engine::Wolf | Engine::WolfMessage => &*crate::engines::wolf::placeholders::RE_WOLF,
        };

        let tokenized_text = re
            .replace_all(&pass1, |caps: &regex::Captures| {
                let start = caps.get(0).map_or(usize::MAX, |found| found.start());
                if let Some(join) = soft.as_ref().and_then(|soft| soft.join_at(start)) {
                    return join.to_string();
                }
                let original = caps[0].to_string();
                let token = format!("⟦ph_{counter}⟧");
                counter += 1;
                map.insert(token.clone(), original);
                token
            })
            .into_owned();

        Tokenized {
            text: tokenized_text,
            map,
            line_plan: soft.map(|soft| soft.plan),
            face_prefix: face_prefix.to_string(),
        }
    }

    /// Validate that a LLM response contains all tokens exactly once.
    ///
    /// Returns `Err(MissingPlaceholder)` if any token is absent.
    /// Returns `Err(DuplicatePlaceholder)` if any token appears more than once.
    pub fn validate(response: &str, map: &PlaceholderMap) -> Result<(), TokenizerError> {
        // Sort keys for deterministic error reporting in tests
        let mut tokens: Vec<&String> = map.keys().collect();
        tokens.sort();
        for token in tokens {
            let count = response.matches(token.as_str()).count();
            if count == 0 {
                return Err(TokenizerError::MissingPlaceholder {
                    uuid: token.clone(),
                    original: map[token].clone(),
                });
            }
            if count > 1 {
                return Err(TokenizerError::DuplicatePlaceholder {
                    uuid: token.clone(),
                });
            }
        }
        Ok(())
    }

    /// Restore the original placeholders in a tokenized LLM response.
    ///
    /// It only knows the expected tokens: use [`Tokenized::restore`] for an
    /// answer, which also refuses the invented ones.
    ///
    /// Calls `validate` first — returns an error if any token is missing or duplicated.
    /// Then checks name box structure: `validate` only guarantees presence/uniqueness,
    /// not ordering, so a response with swapped pair tokens (`⟦close⟧Name⟦open⟧`)
    /// would restore to `>Name\n<`. Such a response is rejected with `BrokenNameBox`
    /// so the segment goes through the normal retry path.
    pub fn restore(tokenized: &str, map: &PlaceholderMap) -> Result<String, TokenizerError> {
        Self::validate(tokenized, map)?;
        let mut result = tokenized.to_string();
        // Sort by token name so replacements are deterministic and non-overlapping
        let mut entries: Vec<(&String, &String)> = map.iter().collect();
        entries.sort_by_key(|(k, _)| k.as_str());
        for (token, original) in entries {
            result = result.replace(token.as_str(), original.as_str());
        }

        let expected = map.values().filter(|v| v.as_str() == r"\n<").count();
        if expected > 0 {
            let found = RE_NAMEBOX.find_iter(&result).count();
            if found < expected {
                return Err(TokenizerError::BrokenNameBox { expected, found });
            }
        }
        Ok(result)
    }
}

fn protect_edge_decoration(text: &str, map: &mut PlaceholderMap, counter: &mut usize) -> String {
    fn is_boundary(character: char, leading: bool) -> bool {
        character.is_alphanumeric()
            || character.is_alphabetic()
            || matches!(character, 'ー' | '々' | '〆' | 'ヶ' | 'ヵ')
            || character == '\\'
            || (!leading && character == ']')
    }

    let prefix_end = text
        .char_indices()
        .find_map(|(index, character)| is_boundary(character, true).then_some(index))
        .unwrap_or(text.len());
    let suffix_start = text
        .char_indices()
        .rev()
        .find_map(|(index, character)| {
            is_boundary(character, false).then_some(index + character.len_utf8())
        })
        .unwrap_or(0)
        .max(prefix_end);

    fn should_protect(value: &str) -> bool {
        let decoration = value
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<Vec<_>>();
        decoration.len() >= 2
            && decoration[0].is_ascii_punctuation()
            && decoration
                .iter()
                .all(|character| *character == decoration[0])
    }

    let protect_prefix = should_protect(&text[..prefix_end]);
    let protect_suffix = suffix_start > prefix_end && should_protect(&text[suffix_start..]);
    let effective_prefix_end = if protect_prefix { prefix_end } else { 0 };
    let effective_suffix_start = if protect_suffix {
        suffix_start
    } else {
        text.len()
    };
    let prefix = &text[..effective_prefix_end];
    let middle = &text[effective_prefix_end..effective_suffix_start];
    let suffix = &text[effective_suffix_start..];
    let mut result = String::new();
    if !prefix.is_empty() {
        let token = format!("⟦ph_{}⟧", *counter);
        *counter += 1;
        map.insert(token.clone(), prefix.to_string());
        result.push_str(&token);
    }
    result.push_str(middle);
    if !suffix.is_empty() {
        let token = format!("⟦ph_{}⟧", *counter);
        *counter += 1;
        map.insert(token.clone(), suffix.to_string());
        result.push_str(&token);
    }
    result
}

// ---------------------------------------------------------------------------
// Tests (all 10 from docs/engines/mv-mz-placeholders.md)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // 1. Tokenisation basique \V[n]
    #[test]
    fn test_tokenize_variable() {
        let result = Tokenizer::tokenize(r"\V[12]", Engine::MvMz);
        assert_eq!(result.text, "⟦ph_0⟧");
        assert_eq!(result.map.get("⟦ph_0⟧").unwrap(), r"\V[12]");
    }

    // 2. Tokenisation \PX[n] (MZ) sans capturer \P[n]
    #[test]
    fn test_tokenize_mz_px_not_confused_with_p() {
        // \PX[100] must be tokenized as a unit, \P[2] as a separate unit
        let result = Tokenizer::tokenize(r"\PX[100] et \P[2]", Engine::MzOnly);
        assert_eq!(result.map.len(), 2);
        // token 0 = \PX[100], token 1 = \P[2]
        assert_eq!(result.map.get("⟦ph_0⟧").unwrap(), r"\PX[100]");
        assert_eq!(result.map.get("⟦ph_1⟧").unwrap(), r"\P[2]");
        assert!(result.text.contains("⟦ph_0⟧"));
        assert!(result.text.contains("⟦ph_1⟧"));
        // Neither raw placeholder should remain in the text
        assert!(!result.text.contains(r"\PX"));
        assert!(!result.text.contains(r"\P["));
    }

    // 3. Round-trip : tokenize → restore = texte original
    #[test]
    fn test_round_trip() {
        let original = r"Vous avez \V[12] pièces et \N[1] vous attend.";
        let tokenized = Tokenizer::tokenize(original, Engine::MvMz);
        let restored = Tokenizer::restore(&tokenized.text, &tokenized.map).unwrap();
        assert_eq!(restored, original);
    }

    #[test]
    fn decorative_edges_round_trip_without_entering_the_lexical_text() {
        let tokenized = Tokenizer::tokenize("-----エネミー", Engine::MvMz);
        assert_eq!(tokenized.text, "⟦ph_0⟧エネミー");
        assert_eq!(tokenized.map.get("⟦ph_0⟧").unwrap(), "-----");
        assert_eq!(
            Tokenizer::restore("⟦ph_0⟧Enemy", &tokenized.map).unwrap(),
            "-----Enemy"
        );
    }

    // 4. Rejet si UUID manquant en sortie LLM
    #[test]
    fn test_reject_missing_placeholder() {
        let original = r"Vous avez \V[12] pièces.";
        let tokenized = Tokenizer::tokenize(original, Engine::MvMz);
        // LLM dropped the placeholder entirely
        let bad_response = "You have some coins.";
        let result = Tokenizer::validate(bad_response, &tokenized.map);
        assert!(matches!(
            result,
            Err(TokenizerError::MissingPlaceholder { .. })
        ));
    }

    // 5. Rejet si UUID dupliqué
    #[test]
    fn test_reject_duplicate_placeholder() {
        let original = r"\V[12]";
        let tokenized = Tokenizer::tokenize(original, Engine::MvMz);
        // LLM emitted the token twice
        let bad_response = "⟦ph_0⟧ et aussi ⟦ph_0⟧";
        let result = Tokenizer::validate(bad_response, &tokenized.map);
        assert!(matches!(
            result,
            Err(TokenizerError::DuplicatePlaceholder { .. })
        ));
    }

    #[test]
    fn for_segment_selects_format_syntax_only_for_templates() {
        let template = Some(r#"{"placeholderSyntax":"format","plugin":"X"}"#);
        let cases: &[(&str, &str, Option<&str>, Engine)] = &[
            ("mv_mz", "system_term", None, Engine::MzOnly),
            ("mv_mz", "plugin_message", template, Engine::MzOnly),
            ("mv_mz", "dialogue", None, Engine::MvMz),
            (
                "mv_mz",
                "dialogue",
                Some(r#"{"placeholderSyntax":"other"}"#),
                Engine::MvMz,
            ),
            ("mv_mz", "dialogue", Some("not json"), Engine::MvMz),
            ("mv_mz", "unknown", None, Engine::MvMz),
            ("vx_ace", "system_term", None, Engine::MzOnly),
            ("wolf", "system_term", template, Engine::Wolf),
        ];
        for (engine, kind, context, expected) in cases {
            assert_eq!(
                Engine::for_segment(engine, kind, *context, None),
                *expected,
                "{engine}/{kind}/{context:?}"
            );
        }
        let tokenized = Tokenizer::tokenize(
            "%1は%2のダメージを受けた！",
            Engine::for_segment("mv_mz", "system_term", None, None),
        );
        assert_eq!(tokenized.map.len(), 2);
    }

    #[test]
    fn for_segment_selects_the_wolf_message_syntax_by_key() {
        let message = Some("MapData/Map001/events/0/pages/0/12");
        let common = Some("CommonEvents/Intro/3/7");
        let choice = Some("MapData/Map001/events/0/pages/0/12/choices/1");
        let database = Some("Database/DataBase/0/1/name");
        let for_wolf = |key| Engine::for_segment("wolf", "unknown", None, key);
        assert_eq!(for_wolf(message), Engine::WolfMessage);
        assert_eq!(for_wolf(common), Engine::WolfMessage);
        assert_eq!(for_wolf(choice), Engine::Wolf);
        assert_eq!(for_wolf(database), Engine::Wolf);
        assert_eq!(for_wolf(None), Engine::Wolf);
        assert_eq!(
            Engine::for_segment("mv_mz", "dialogue", None, message),
            Engine::MvMz
        );
    }

    #[test]
    fn wolf_message_joins_soft_line_breaks_and_breaks_the_response_again() {
        let source = "@4\n釣りを行いたい場合は水場に面して\n「決定ボタン」を押す事で\\c[2]竿\\c[0]を振れるぞ！";
        let tokenized = Tokenizer::tokenize(source, Engine::WolfMessage);
        // Colour codes are tokens; the soft break is not, and the face prefix
        // is kept aside (plan FP).
        assert_eq!(tokenized.map.len(), 2);
        assert_eq!(tokenized.face_prefix, "@4\n");
        assert!(!tokenized.map.values().any(|original| original == "\n"));
        assert!(!tokenized.text.contains('\n'));
        assert!(tokenized.text.contains("面して「決定"));
        let response = tokenized
            .text
            .replacen(
                "釣りを行いたい場合は水場に面して「決定ボタン」を押す事で",
                "If you want to fish, face the water and press the Confirm button to swing your ",
                1,
            )
            .replacen("を振れるぞ！", ".", 1)
            .replace('竿', "rod");
        let restored = tokenized.restore(&response).unwrap();
        let lines: Vec<&str> = restored.split('\n').collect();
        assert_eq!(lines.len(), 3, "{restored}");
        assert_eq!(lines[0], "@4");
        assert!(restored.contains("\\c[2]rod\\c[0]."));
        assert!(lines
            .iter()
            .all(|line| line.chars().any(char::is_alphanumeric)));
    }

    #[test]
    fn wolf_message_keeps_structural_line_breaks_mandatory() {
        let source = "魚淫さん：\n俺君、本格的に行動に移す前に、\n確か…この道を進んだ";
        let tokenized = Tokenizer::tokenize(source, Engine::WolfMessage);
        assert_eq!(tokenized.map.len(), 1);
        assert_eq!(tokenized.map.get("⟦ph_0⟧").unwrap(), "\n");
        assert!(matches!(
            tokenized.restore("Gyoin: Kid, before you get moving, if I remember right…"),
            Err(TokenizerError::MissingPlaceholder { .. })
        ));
        let restored = tokenized
            .restore("Gyoin:⟦ph_0⟧Kid, before you get moving, if I remember right…")
            .unwrap();
        assert_eq!(restored.split('\n').count(), 3, "{restored}");
        assert!(restored.starts_with("Gyoin:\n"));
    }

    #[test]
    fn wolf_face_prefix_is_never_sent_to_the_llm() {
        // Real case of plan FP: the LLM moved `@1⏎` inside the quotes.
        let source = "@1\n「\\cself[8]」\nを失った。";
        for engine in [Engine::Wolf, Engine::WolfMessage] {
            let tokenized = Tokenizer::tokenize(source, engine);
            assert_eq!(tokenized.face_prefix, "@1\n", "{engine:?}");
            assert!(
                !tokenized.text.contains('@'),
                "{engine:?}: {}",
                tokenized.text
            );
            assert!(
                !tokenized
                    .map
                    .values()
                    .any(|original| original.contains('@')),
                "{engine:?}: {:?}",
                tokenized.map
            );
            assert!(tokenized.text.starts_with("「⟦ph_0⟧」"), "{engine:?}");
        }
    }

    #[test]
    fn wolf_face_prefix_is_put_back_in_front_of_the_response() {
        let tokenized = Tokenizer::tokenize("@1\n「\\cself[8]」を失った。", Engine::WolfMessage);
        assert_eq!(
            tokenized.restore("Lost 「⟦ph_0⟧」.").unwrap(),
            "@1\nLost 「\\cself[8]」."
        );
        let two_digits = Tokenizer::tokenize("@10\nテキスト", Engine::WolfMessage);
        assert_eq!(two_digits.face_prefix, "@10\n");
        assert_eq!(two_digits.text, "テキスト");
        assert!(two_digits.map.is_empty());
        assert_eq!(two_digits.restore("Text").unwrap(), "@10\nText");
        // An empty answer is not turned into a bare prefix.
        assert_eq!(two_digits.restore("").unwrap(), "");
        assert_eq!(two_digits.restore("  ").unwrap(), "  ");
    }

    #[test]
    fn wolf_face_prefix_comes_before_the_rebroken_lines() {
        let source = "@2\n魚淫さん：\n俺君、本格的に行動に移す前に、\n確か…この道を進んだ";
        let tokenized = Tokenizer::tokenize(source, Engine::WolfMessage);
        assert_eq!(tokenized.face_prefix, "@2\n");
        // Only the label break stays mandatory; the soft one is joined.
        assert_eq!(tokenized.map.len(), 1);
        assert_eq!(tokenized.map.get("⟦ph_0⟧").unwrap(), "\n");
        assert!(tokenized.line_plan.is_some());
        let restored = tokenized
            .restore("Gyoin:⟦ph_0⟧Kid, before you really get moving, if I remember right…")
            .unwrap();
        let lines: Vec<&str> = restored.split('\n').collect();
        assert_eq!(lines.len(), 4, "{restored}");
        assert_eq!(lines[0], "@2");
        assert_eq!(lines[1], "Gyoin:");
    }

    #[test]
    fn wolf_face_prefix_detached_before_edge_protection() {
        // The body's edge decoration is now protected like any other.
        let tokenized = Tokenizer::tokenize("@1\n-----エネミー", Engine::Wolf);
        assert_eq!(tokenized.face_prefix, "@1\n");
        assert_eq!(tokenized.map.get("⟦ph_0⟧").unwrap(), "-----");
        assert_eq!(tokenized.text, "⟦ph_0⟧エネミー");
        assert_eq!(tokenized.restore("⟦ph_0⟧Enemy").unwrap(), "@1\n-----Enemy");
    }

    #[test]
    fn messages_without_face_prefix_are_unchanged() {
        let wolf = Tokenizer::tokenize("テキスト\nつぎの行", Engine::Wolf);
        assert!(wolf.face_prefix.is_empty());
        assert_eq!(wolf.text, "テキスト⟦ph_0⟧つぎの行");
        assert_eq!(wolf.restore(&wolf.text).unwrap(), "テキスト\nつぎの行");
        // `@N⏎` means nothing outside Wolf: MV/MZ keeps it in the text.
        let mv = Tokenizer::tokenize("@2\nHello", Engine::MvMz);
        assert!(mv.face_prefix.is_empty());
        assert_eq!(mv.text, "@2⟦ph_0⟧Hello");
        assert_eq!(mv.restore(&mv.text).unwrap(), "@2\nHello");
    }

    #[test]
    fn plain_wolf_and_positioned_messages_keep_every_line_break() {
        let plain = Tokenizer::tokenize("テキスト\nつぎの行", Engine::Wolf);
        assert_eq!(plain.map.len(), 1);
        assert!(plain.line_plan.is_none());
        let positioned = Tokenizer::tokenize("<C>タイトル\n本文", Engine::WolfMessage);
        assert_eq!(positioned.map.len(), 2);
        assert!(positioned.line_plan.is_none());
        assert_eq!(
            positioned.restore(&positioned.text).unwrap(),
            "<C>タイトル\n本文"
        );
    }

    // 6. Texte sans placeholder → inchangé
    #[test]
    fn test_text_without_placeholders() {
        let text = "Bonjour tout le monde !";
        let result = Tokenizer::tokenize(text, Engine::MvMz);
        assert_eq!(result.text, text);
        assert!(result.map.is_empty());
    }

    // 7. Placeholders multiples dans un seul segment
    #[test]
    fn test_multiple_placeholders() {
        let text = r"\C[3]\N[1] a reçu \V[5] dégâts !";
        let result = Tokenizer::tokenize(text, Engine::MvMz);
        assert_eq!(result.map.len(), 3);
        // No raw backslash-escape codes should remain
        assert!(!result.text.contains('\\'));
        // Round-trip must be lossless
        let restored = Tokenizer::restore(&result.text, &result.map).unwrap();
        assert_eq!(restored, text);
    }

    // 8. %1 dans Terms MZ vs 100% dans texte libre
    #[test]
    fn test_percent_substitution_mz_only() {
        // MzOnly mode: bare %1 and %2 ARE tokenized
        let term_text = r"%1は%2のダメージを受けた！";
        let result_mz = Tokenizer::tokenize(term_text, Engine::MzOnly);
        assert_eq!(result_mz.map.len(), 2, "MzOnly must tokenize %1 and %2");

        // MvMz mode: bare %1 is NOT tokenized (only [%1] form is)
        let result_mv = Tokenizer::tokenize(term_text, Engine::MvMz);
        assert_eq!(result_mv.map.len(), 0, "MvMz must NOT tokenize bare %1");

        // "100%の威力！" — % is followed by non-digit, must NOT be tokenized
        let free_text = "効果は100%だ！";
        let result_free = Tokenizer::tokenize(free_text, Engine::MzOnly);
        assert_eq!(
            result_free.map.len(),
            0,
            "100% (percent followed by non-digit) must not be tokenized"
        );
    }

    // 9. \\ (double backslash) préservé correctement
    #[test]
    fn test_double_backslash() {
        // In MV/MZ text (after JSON parsing), "\\" = 2 chars: backslash + backslash.
        // Groupe B matches: first \ followed by second \ (which is in the char class).
        let text = "\\\\"; // Rust string: 2 actual backslash characters
        let result = Tokenizer::tokenize(text, Engine::MvMz);
        assert_eq!(
            result.map.len(),
            1,
            "double backslash should produce exactly one token"
        );
        assert_eq!(result.map.get("⟦ph_0⟧").unwrap(), "\\\\");

        // Round-trip must restore the original 2-backslash string
        let restored = Tokenizer::restore(&result.text, &result.map).unwrap();
        assert_eq!(restored, text);
    }

    // 10. Segment vide → pas d'erreur
    #[test]
    fn test_empty_string() {
        let result = Tokenizer::tokenize("", Engine::MvMz);
        assert_eq!(result.text, "");
        assert!(result.map.is_empty());

        // restore on empty tokenized string with empty map → OK
        let restored = Tokenizer::restore("", &result.map).unwrap();
        assert_eq!(restored, "");
    }

    // 11b. Groupe E — plugin codes \+switch[n], \-var[n]
    #[test]
    fn test_plugin_codes_tokenized() {
        let result = Tokenizer::tokenize(r"\+switch[269]", Engine::MvMz);
        assert_eq!(result.text, "⟦ph_0⟧");
        assert_eq!(result.map.get("⟦ph_0⟧").unwrap(), r"\+switch[269]");

        // Round-trip
        let original = r"Go to \+switch[270] and talk to \N[1].";
        let tok = Tokenizer::tokenize(original, Engine::MvMz);
        assert_eq!(tok.map.len(), 2);
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    // 12. Description multi-ligne — \n littéral doit être tokenisé
    #[test]
    fn test_multiline_description_round_trip() {
        let original = "動脈に直接打ち込む注射式アンプル\n使用者のHPを回復する";
        let tokenized = Tokenizer::tokenize(original, Engine::MvMz);
        assert_eq!(tokenized.map.len(), 1, "one newline → one token");
        assert!(
            !tokenized.text.contains('\n'),
            "tokenized text must not contain literal newline"
        );
        assert_eq!(tokenized.map.get("⟦ph_0⟧").unwrap(), "\n");
        let restored = Tokenizer::restore(&tokenized.text, &tokenized.map).unwrap();
        assert_eq!(restored, original);
    }

    // 13. Description multi-ligne + codes RPG Maker — round-trip complet
    #[test]
    fn test_multiline_with_rpg_codes_round_trip() {
        let original = "\\V[12]のダメージ！\n\\C[3]回復した。";
        let tokenized = Tokenizer::tokenize(original, Engine::MvMz);
        // \V[12] + \n + \C[3] = 3 tokens
        assert_eq!(tokenized.map.len(), 3);
        assert!(!tokenized.text.contains('\n'));
        let restored = Tokenizer::restore(&tokenized.text, &tokenized.map).unwrap();
        assert_eq!(restored, original);
    }

    // 14. \n[1] (code RPG Maker) ne doit PAS être confondu avec \n littéral
    #[test]
    fn test_rpg_newline_code_vs_literal_newline() {
        // \n[1] = code RPG Maker "nom du personnage 1" — tokenisé via Groupe A
        // \n (U+000A) = saut de ligne littéral — tokenisé via le nouveau pattern
        let original = "\\n[1]\nTexte suivant";
        let tokenized = Tokenizer::tokenize(original, Engine::MvMz);
        assert_eq!(
            tokenized.map.len(),
            2,
            "\\n[1] and literal \\n are two distinct tokens"
        );
        let restored = Tokenizer::restore(&tokenized.text, &tokenized.map).unwrap();
        assert_eq!(restored, original);
    }

    // 11. Codes lowercase (\n[n], \v[n], \c[n]) — variantes community plugins
    #[test]
    fn test_lowercase_codes_tokenized() {
        // \n[1] (lowercase n) must be tokenized like \N[1] (uppercase)
        let result = Tokenizer::tokenize(r"\n[1]", Engine::MvMz);
        assert_eq!(result.text, "⟦ph_0⟧");
        assert_eq!(result.map.get("⟦ph_0⟧").unwrap(), r"\n[1]");

        // Mixed: \n[1] + real text — token present but content remains
        let result2 = Tokenizer::tokenize(r"\n[1] 反応なし…", Engine::MvMz);
        assert_eq!(result2.map.len(), 1);
        assert!(result2.text.contains("反応なし…"));

        // Round-trip must preserve lowercase form
        let original = r"\c[3]\n[1] テスト";
        let tok = Tokenizer::tokenize(original, Engine::MvMz);
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    // ---------------------------------------------------------------------------
    // Groupe F — plugin alphanumeric codes (\FF[a_0_001], \AA[FF], \F[s_0_001])
    // ---------------------------------------------------------------------------

    #[test]
    fn test_groupe_f_ff_code_tokenized() {
        let result = Tokenizer::tokenize(r"\FF[a_0_001]", Engine::MvMz);
        assert_eq!(result.text, "⟦ph_0⟧");
        assert_eq!(result.map.get("⟦ph_0⟧").unwrap(), r"\FF[a_0_001]");
    }

    #[test]
    fn test_groupe_f_f_code_tokenized() {
        let result = Tokenizer::tokenize(r"\F[s_0_001]", Engine::MvMz);
        assert_eq!(result.text, "⟦ph_0⟧");
        assert_eq!(result.map.get("⟦ph_0⟧").unwrap(), r"\F[s_0_001]");
    }

    #[test]
    fn test_groupe_f_aa_code_tokenized() {
        let result = Tokenizer::tokenize(r"\AA[FF]", Engine::MvMz);
        assert_eq!(result.text, "⟦ph_0⟧");
        assert_eq!(result.map.get("⟦ph_0⟧").unwrap(), r"\AA[FF]");
    }

    #[test]
    fn test_groupe_f_pure_code_segment_is_fully_tokenized() {
        // Real segment from RJ01311523 — contains ONLY plugin codes, no translatable text.
        // After adding Groupe F, is_placeholder_only() must return true for such segments.
        let original = r"\FF[a_0_001]\AA[FF]";
        let result = Tokenizer::tokenize(original, Engine::MvMz);
        assert_eq!(result.map.len(), 2, "both codes must be tokenized");
        let bare = result
            .map
            .keys()
            .fold(result.text.clone(), |s, k| s.replace(k.as_str(), ""));
        assert!(
            bare.trim().is_empty(),
            "no text must remain after stripping tokens"
        );
    }

    #[test]
    fn test_groupe_f_mixed_with_text_round_trip() {
        // Mixed: plugin code + Japanese text — code tokenized, text preserved.
        let original = r"\FF[a_0_001]おはよう！";
        let tok = Tokenizer::tokenize(original, Engine::MvMz);
        assert_eq!(tok.map.len(), 1);
        assert!(tok.text.contains("おはよう！"));
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    #[test]
    fn test_groupe_f_does_not_break_groupe_a() {
        // Groupe A (\C[17], \V[12]) must still work correctly alongside Groupe F.
        let original = r"\C[17]テスト\C[0] \FF[a_0_001]";
        let tok = Tokenizer::tokenize(original, Engine::MvMz);
        assert_eq!(
            tok.map.len(),
            3,
            "\\C[17], \\C[0], \\FF[a_0_001] = 3 tokens"
        );
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    // ---------------------------------------------------------------------------
    // Engine::from_project_engine
    // ---------------------------------------------------------------------------

    #[test]
    fn test_from_project_engine_wolf() {
        assert_eq!(Engine::from_project_engine("wolf"), Engine::Wolf);
    }

    #[test]
    fn test_from_project_engine_defaults_to_mvmz() {
        assert_eq!(Engine::from_project_engine("mv_mz"), Engine::MvMz);
        assert_eq!(Engine::from_project_engine("vx_ace"), Engine::MvMz);
        assert_eq!(Engine::from_project_engine("bakin"), Engine::MvMz);
    }

    // ---------------------------------------------------------------------------
    // Groupe G — Yanfly name box (\n<Name>)
    // ---------------------------------------------------------------------------

    // 15. \n<Name> est scindé : structure tokenisée, nom laissé traduisible
    #[test]
    fn test_groupe_g_name_box_tokenized() {
        let result = Tokenizer::tokenize(r"\n<ハルカ>", Engine::MvMz);
        assert_eq!(result.text, "⟦ph_0⟧ハルカ⟦ph_1⟧");
        assert_eq!(result.map.get("⟦ph_0⟧").unwrap(), r"\n<");
        assert_eq!(result.map.get("⟦ph_1⟧").unwrap(), ">");
    }

    // 16. \n<Name> + dialogue — structure protégée, nom ET dialogue traduisibles
    #[test]
    fn test_groupe_g_name_box_round_trip() {
        let original = r"\n<ハルカ>「はぁ…はぁ…」";
        let tok = Tokenizer::tokenize(original, Engine::MvMz);
        assert_eq!(tok.map.len(), 2, "pair tokens: `\\n<` open + `>` close");
        assert!(tok.text.contains("ハルカ"), "name must stay translatable");
        assert!(
            tok.text.contains("「はぁ…はぁ…」"),
            "dialogue text must remain"
        );
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    // 17. \n<Name> ne crée pas de conflit avec \n[N] (Groupe A)
    #[test]
    fn test_groupe_g_no_conflict_with_groupe_a() {
        // \n[1] → Groupe A ; \n<ハルカ> → paire name box — trois tokens
        let original = r"\n[1] dit \n<ハルカ>「…」";
        let tok = Tokenizer::tokenize(original, Engine::MvMz);
        assert_eq!(
            tok.map.len(),
            3,
            "\\n[1] (Groupe A) + name box pair = three tokens"
        );
        let values: Vec<&str> = tok.map.values().map(String::as_str).collect();
        assert!(values.contains(&r"\n[1]"));
        assert!(values.contains(&r"\n<"));
        assert!(values.contains(&">"));
        assert!(tok.text.contains("ハルカ"), "name must stay translatable");
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    // 17b. Codes imbriqués dans la name box (\n<\C[6]ハルカ>) — tokenisés par la passe 2
    #[test]
    fn test_groupe_g_nested_codes_inside_name_box() {
        let original = r"\n<\C[6]ハルカ>「おはよう」";
        let tok = Tokenizer::tokenize(original, Engine::MvMz);
        let values: Vec<&str> = tok.map.values().map(String::as_str).collect();
        assert!(values.contains(&r"\n<"));
        assert!(values.contains(&">"));
        assert!(values.contains(&r"\C[6]"), "nested code must be tokenized");
        assert!(tok.text.contains("ハルカ"), "name must stay translatable");
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    // 17c. Name boxes multiples — chaque paire a ses propres tokens
    #[test]
    fn test_groupe_g_multiple_name_boxes() {
        let original = "\\n<ハルカ>「おはよう」\n\\n<ミク>「うん」";
        let tok = Tokenizer::tokenize(original, Engine::MvMz);
        let opens = tok.map.values().filter(|v| v.as_str() == r"\n<").count();
        let closes = tok.map.values().filter(|v| v.as_str() == ">").count();
        assert_eq!(opens, 2, "two open tokens");
        assert_eq!(closes, 2, "two close tokens");
        assert!(tok.text.contains("ハルカ") && tok.text.contains("ミク"));
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    // 17d. MzOnly — la passe name box s'applique aussi
    #[test]
    fn test_groupe_g_name_box_mzonly() {
        let original = r"\n<ハルカ>\PX[100]「…」";
        let tok = Tokenizer::tokenize(original, Engine::MzOnly);
        let values: Vec<&str> = tok.map.values().map(String::as_str).collect();
        assert!(values.contains(&r"\n<"));
        assert!(values.contains(&">"));
        assert!(values.contains(&r"\PX[100]"), "Groupe C still tokenized");
        assert!(tok.text.contains("ハルカ"));
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    // 17e. Tokens de paire inversés par le LLM → BrokenNameBox (retry pipeline)
    #[test]
    fn test_groupe_g_swapped_pair_tokens_rejected() {
        let tok = Tokenizer::tokenize(r"\n<ハルカ>", Engine::MvMz);
        // validate() passe (tokens présents, uniques) mais la structure est cassée :
        // ⟦close⟧Haruka⟦open⟧ restaurerait `>Haruka\n<`.
        let swapped = "⟦ph_1⟧Haruka⟦ph_0⟧";
        let err = Tokenizer::restore(swapped, &tok.map).unwrap_err();
        assert!(
            matches!(
                err,
                TokenizerError::BrokenNameBox {
                    expected: 1,
                    found: 0
                }
            ),
            "swapped pair must be rejected, got: {err:?}"
        );
    }

    // 17f. Wolf — pas de passe name box (\n<…> n'est pas un code Wolf)
    #[test]
    fn test_groupe_g_not_applied_for_wolf() {
        let tok = Tokenizer::tokenize(r"\n<ハルカ>", Engine::Wolf);
        assert!(
            !tok.map.values().any(|v| v == r"\n<"),
            "Wolf must not get the name box split pass"
        );
    }

    // ---------------------------------------------------------------------------
    // Groupe B étendu — \# (titre de scène)
    // ---------------------------------------------------------------------------

    // 18. \# est tokenisé comme placeholder Groupe B
    #[test]
    fn test_groupe_b_scene_title_tokenized() {
        let original = r"\#夜の学園祭";
        let tok = Tokenizer::tokenize(original, Engine::MvMz);
        assert_eq!(tok.map.len(), 1);
        assert_eq!(tok.map.get("⟦ph_0⟧").unwrap(), r"\#");
        assert!(
            tok.text.contains("夜の学園祭"),
            "title text must remain translatable"
        );
        let restored = Tokenizer::restore(&tok.text, &tok.map).unwrap();
        assert_eq!(restored, original);
    }

    // Marks the model invents (plan MI).

    #[test]
    fn an_invented_mark_is_refused() {
        let plain = Tokenizer::tokenize("セーブしますか？", Engine::MvMz);
        assert_eq!(plain.restore("Save?").unwrap(), "Save?");
        for answer in [
            "Save? ⟦ph_N⟧", // copied from the prompt (run of 2026-12-24)
            "Save? ⟦ph_0⟧",
            "Save? ⟦ph_001⟧",
            "Save? ⟦PH_7⟧",
            "Save? ⟦ ph_7 ⟧",
            "Save? ⟦ph-7⟧",
            "Save? ⟦ph7⟧",
            "Save? ⟦ph⟧",
            "Save? ⟦/ph_1⟧",
            "Save? ⟦placeholder_1⟧",
            "Save? ⟦0⟧",
            "Save? ⟦⟧",
            "Save? 〚ph_0〛",
            "Save? [ph_0]",
            "Save?ph_0",
            "Save? ⟦ph_",
        ] {
            assert!(plain.restore(answer).is_err(), "accepted: {answer}");
        }

        let coded = Tokenizer::tokenize(r"\V[1]ゴールド", Engine::MvMz);
        assert_eq!(coded.restore("⟦ph_0⟧ gold").unwrap(), r"\V[1] gold");
        for answer in ["⟦ph_0⟧ gold ⟦ph_7⟧", "⟦ph_0⟧ gold ph_0", "⟦ph_0⟧ ⟦ph_N⟧"]
        {
            assert!(coded.restore(answer).is_err(), "accepted: {answer}");
        }
    }

    #[test]
    fn ordinary_text_is_not_taken_for_a_mark() {
        let plain = Tokenizer::tokenize("テキスト", Engine::MvMz);
        for answer in [
            "Press ⟦A⟧",
            "⟦Phoenix⟧",
            "⟦Save⟧",
            "pH 7",
            "graph_1",
            "[1] [%1] 【0】",
            "Ph.D.",
        ] {
            assert_eq!(plain.restore(answer).unwrap(), answer);
        }
    }

    #[test]
    fn marks_written_in_the_game_itself_are_kept() {
        let named = Tokenizer::tokenize("⟦謎⟧の扉", Engine::MvMz);
        assert_eq!(named.restore("Door of ⟦謎⟧").unwrap(), "Door of ⟦謎⟧");

        let literal = Tokenizer::tokenize("コード⟦ph_7⟧", Engine::MvMz);
        assert_eq!(literal.restore("Code ⟦ph_7⟧").unwrap(), "Code ⟦ph_7⟧");
        assert!(literal.restore("Code ⟦ph_8⟧").is_err());

        // Our own numbers never meet the ones of the game.
        let both = Tokenizer::tokenize(r"⟦ph_0⟧と\V[1]", Engine::MvMz);
        assert_eq!(both.map.len(), 1);
        let answer = both.text.replace('と', " and ");
        assert_eq!(both.restore(&answer).unwrap(), r"⟦ph_0⟧ and \V[1]");
    }

    #[test]
    fn wolf_codes_and_face_prefix_are_not_marks() {
        let source = "@1\n「\\cself[8]」を\\r[魔法,まほう]で失った。";
        for engine in [Engine::Wolf, Engine::WolfMessage] {
            let tokenized = Tokenizer::tokenize(source, engine);
            assert_eq!(tokenized.restore(&tokenized.text).unwrap(), source);
            let invented = format!("{} ⟦ph_N⟧", tokenized.text);
            assert!(tokenized.restore(&invented).is_err());
        }
    }
}
