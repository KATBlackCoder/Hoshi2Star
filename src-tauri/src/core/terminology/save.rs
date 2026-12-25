//! A term as a person gives it: added, changed or brought back. Shared by
//! every interface.

use super::types::{
    CreateTermInput, Enforcement, EntryStatus, PartOfSpeech, TerminologyEntryView, UpdateTermInput,
    UpsertTranslationInput,
};
use super::{manual, repository, TerminologyError};
use crate::domain::types::Project;
use crate::state::AppState;

/// A term as a person gives it, for [`save_term_core`].
#[derive(Debug, Default)]
pub struct TermChange {
    pub target: Option<String>,
    pub semantic_type: Option<String>,
    pub enforcement: Option<Enforcement>,
    /// For every project, and not only this one.
    pub global: bool,
}

/// Create the term `source` or change the one that exists, bring it back if it
/// was archived, and attach it to the lines that hold it.
pub async fn save_term_core(
    state: &AppState,
    project: &Project,
    source: &str,
    change: TermChange,
) -> Result<TerminologyEntryView, TerminologyError> {
    let db = &state.db;
    let known = repository::find_entry_id(db, &project.source_lang, source).await?;
    let id = match known {
        Some(id) => {
            let entry = repository::view_entry(db, &id, &project.target_lang, &project.id).await?;
            repository::update_entry(
                db,
                &UpdateTermInput {
                    id: id.clone(),
                    canonical_text: entry.canonical_text,
                    reading: entry.reading,
                    part_of_speech: entry.part_of_speech,
                    semantic_type: change.semantic_type.unwrap_or(entry.semantic_type),
                    sense_key: entry.sense_key,
                    status: EntryStatus::Active,
                },
            )
            .await?;
            id
        }
        None => {
            let semantic_type = change.semantic_type.unwrap_or_else(|| "general".into());
            let input = CreateTermInput {
                source_language: project.source_lang.clone(),
                canonical_text: source.to_string(),
                reading: None,
                part_of_speech: PartOfSpeech::ProperNoun,
                semantic_type,
                sense_key: String::new(),
            };
            repository::create_entry(db, &input).await?.id
        }
    };
    let entry = repository::view_entry(db, &id, &project.target_lang, &project.id).await?;
    let current = entry.translation;
    let target = change
        .target
        .or_else(|| current.as_ref().map(|known| known.target_text.clone()));
    if let Some(target_text) = target {
        let enforcement = change
            .enforcement
            .or(current.as_ref().map(|known| known.enforcement))
            .unwrap_or(Enforcement::Preferred);
        let scopes = if change.global {
            vec![None, Some(project.id.clone())]
        } else {
            vec![Some(project.id.clone())]
        };
        for project_id in scopes {
            repository::upsert_translation(
                db,
                &UpsertTranslationInput {
                    entry_id: id.clone(),
                    target_language: project.target_lang.clone(),
                    project_id,
                    target_text: target_text.clone(),
                    enforcement,
                    confidence: 1.0,
                    provider_id: None,
                    model: None,
                    accepted_variants: current
                        .as_ref()
                        .map(|known| known.accepted_variants.clone())
                        .unwrap_or_default(),
                },
            )
            .await?;
        }
    }
    manual::index_entries(db, &project.id, Some(&id)).await?;
    repository::view_entry(db, &id, &project.target_lang, &project.id).await
}
