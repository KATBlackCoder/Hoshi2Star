//! Provider-neutral translation context dispatch.
//!
//! Each engine must own its extraction and neighbour-selection rules. A
//! missing adapter returns no context instead of guessing from another engine.

mod mv_mz;
mod wolf;

use crate::engines::detector::Engine;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::llm::tokenizer::Engine as TokEngine;

/// Prompt-shaping policy owned by an engine adapter.
///
/// The provider remains generic: it receives already-sanitised context and
/// never needs to know RPG Maker segment kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PromptContextClass {
    Dialogue,
    Branch,
    Canonical,
    Isolated,
}

/// MV/MZ semantic groups used by context selection, request grouping and
/// canonical translation reuse. Future engines must define their own mapping.
pub fn mv_mz_context_class(segment_kind: &str) -> PromptContextClass {
    match segment_kind {
        "dialogue" | "scrolling_text" | "plugin_text" => PromptContextClass::Dialogue,
        "choice" => PromptContextClass::Branch,
        "speaker" | "actor_name" | "actor_nickname" | "class_name" | "item_name" | "skill_name"
        | "enemy_name" | "state_name" | "map_name" | "common_event_name" | "system_term"
        | "game_title" => PromptContextClass::Canonical,
        _ => PromptContextClass::Isolated,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NeighborLine {
    pub segment_kind: String,
    pub speaker: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentPromptContext {
    pub segment_kind: String,
    pub scene_id: Option<String>,
    pub speaker: Option<String>,
    pub branch_path: Option<String>,
    pub previous: Vec<NeighborLine>,
    pub following: Vec<NeighborLine>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QaNeighborContext {
    pub ids: Vec<String>,
    /// In the order of `ids`, like `known_targets`.
    pub sources: Vec<String>,
    /// Translations in the database, empty without one.
    pub known_targets: Vec<String>,
}

impl QaNeighborContext {
    /// Translations of the neighbours, as the database holds them.
    pub fn targets(&self) -> Vec<String> {
        self.targets_with(|_| None)
    }

    /// The same, but for the neighbours `newer` knows (by id).
    pub fn targets_with(&self, newer: impl Fn(&str) -> Option<String>) -> Vec<String> {
        self.ids
            .iter()
            .zip(&self.known_targets)
            .map(|(id, known)| newer(id).unwrap_or_else(|| known.clone()))
            .filter(|target| !target.trim().is_empty())
            .collect()
    }

    /// Ids of the neighbours that have a translation in the database.
    pub fn translated(&self) -> impl Iterator<Item = &str> {
        self.ids
            .iter()
            .zip(&self.known_targets)
            .filter(|(_, target)| !target.trim().is_empty())
            .map(|(id, _)| id.as_str())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SegmentContextBundle {
    pub prompt: Option<SegmentPromptContext>,
    pub qa_neighbors: QaNeighborContext,
    /// Persisted segment facts, available whatever the prompt-context policy:
    /// placeholder syntax and QA must not depend on whether neighbours are sent.
    pub segment_kind: Option<String>,
    pub context_json: Option<String>,
    /// Persisted `segments.json_key`, read for Wolf RPG only: it tells a
    /// message from a choice or a database field (plan WR-E6).
    pub json_key: Option<String>,
}

impl SegmentContextBundle {
    /// Placeholder syntax for this segment (see [`TokEngine::for_segment`]).
    /// Rows absent from the DB fall back to the project engine's default.
    pub fn tokenizer(&self, project_engine: &str) -> TokEngine {
        TokEngine::for_segment(
            project_engine,
            self.segment_kind.as_deref().unwrap_or("unknown"),
            self.context_json.as_deref(),
            self.json_key.as_deref(),
        )
    }
}

/// Build contexts in the same order as `segment_ids`.
///
/// The engine string is parsed only at this persistence boundary. Unsupported
/// engines deliberately receive no context until they gain a dedicated module.
pub async fn build_for_segments(
    db: &SqlitePool,
    engine: &str,
    segment_ids: &[String],
) -> Result<Vec<Option<SegmentPromptContext>>, sqlx::Error> {
    Ok(build_context_bundles(db, engine, segment_ids)
        .await?
        .into_iter()
        .map(|bundle| bundle.prompt)
        .collect())
}

pub async fn build_context_bundles(
    db: &SqlitePool,
    engine: &str,
    segment_ids: &[String],
) -> Result<Vec<SegmentContextBundle>, sqlx::Error> {
    match Engine::from_db_str(engine) {
        Some(Engine::MvMz) => mv_mz::build(db, segment_ids).await,
        Some(Engine::Wolf) => wolf::build(db, segment_ids).await,
        Some(Engine::VxAce) | None => Ok(vec![SegmentContextBundle::default(); segment_ids.len()]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn unsupported_engines_do_not_reuse_mv_mz_context_logic() {
        let temp = tempfile::NamedTempFile::new().unwrap();
        let pool = crate::db::pool::init(temp.path().to_str().unwrap())
            .await
            .unwrap();

        let contexts = build_for_segments(&pool, "wolf", &["missing".to_string()])
            .await
            .unwrap();

        assert_eq!(contexts, vec![None]);
    }
}
