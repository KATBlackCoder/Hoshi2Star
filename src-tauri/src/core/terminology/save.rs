//! A term as a person gives it: added, changed, removed or brought back.
//! Shared by every interface.
//!
//! A translation is written for the project: the other games keep theirs. A
//! removal is for all of them, the entry being common.
//!
//! An interface that shows a list for a long time gives what it showed: a term
//! changed elsewhere since is then left as it is ([`TerminologyError::Changed`]).

use sqlx::{Sqlite, SqliteConnection, Transaction};

use super::normalize::normalize_language;
use super::types::{
    CreateTermInput, Enforcement, EntryStatus, PartOfSpeech, TerminologyEntryView, UpdateTermInput,
    UpsertTranslationInput,
};
use super::{manual, repository, TerminologyError};
use crate::db::pool::begin_write;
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
    let mut tx = begin_write(&state.db).await?;
    let known = known(&mut tx, project, source).await?;
    write(state, tx, project, Term::of(source, known), change).await
}

/// Add the term `source`, or bring it back. One in service that already has a
/// translation is left to [`correct_term_core`].
pub async fn add_term_core(
    state: &AppState,
    project: &Project,
    source: &str,
    target: &str,
) -> Result<TerminologyEntryView, TerminologyError> {
    let mut tx = begin_write(&state.db).await?;
    let known = known(&mut tx, project, source).await?;
    match known {
        Some(entry) if entry.status == EntryStatus::Active && entry.translation.is_some() => {
            Err(TerminologyError::Changed(entry))
        }
        known => {
            let term = Term::of(source, known);
            write(state, tx, project, term, to(target)).await
        }
    }
}

/// Change the translation of the entry `id`, shown with `expected`.
pub async fn correct_term_core(
    state: &AppState,
    project: &Project,
    id: &str,
    target: &str,
    expected: Option<&str>,
) -> Result<TerminologyEntryView, TerminologyError> {
    let mut tx = begin_write(&state.db).await?;
    let entry = as_shown(&mut tx, project, id, expected).await?;
    write(state, tx, project, Term::Known(entry), to(target)).await
}

/// Take the entry `id`, shown with `expected`, out of service in every project.
pub async fn remove_term_core(
    state: &AppState,
    project: &Project,
    id: &str,
    expected: Option<&str>,
) -> Result<(), TerminologyError> {
    let mut tx = begin_write(&state.db).await?;
    as_shown(&mut tx, project, id, expected).await?;
    repository::archive_entry(&mut *tx, id).await?;
    Ok(tx.commit().await?)
}

fn to(target: &str) -> TermChange {
    TermChange {
        target: Some(target.to_string()),
        ..TermChange::default()
    }
}

enum Term<'a> {
    Known(Box<TerminologyEntryView>),
    New(&'a str),
}

impl<'a> Term<'a> {
    fn of(source: &'a str, known: Option<Box<TerminologyEntryView>>) -> Self {
        known.map_or(Self::New(source), Self::Known)
    }
}

async fn known(
    db: &mut SqliteConnection,
    project: &Project,
    source: &str,
) -> Result<Option<Box<TerminologyEntryView>>, TerminologyError> {
    match repository::find_entry_id(&mut *db, &project.source_lang, source).await? {
        Some(id) => view(db, project, &id).await.map(Some),
        None => Ok(None),
    }
}

/// The entry `id`, if it is still in service with this translation.
async fn as_shown(
    db: &mut SqliteConnection,
    project: &Project,
    id: &str,
    expected: Option<&str>,
) -> Result<Box<TerminologyEntryView>, TerminologyError> {
    let entry = view(db, project, id).await?;
    if entry.source_language != normalize_language(&project.source_lang)? {
        return Err(TerminologyError::NotFound(id.to_string()));
    }
    let current = entry.translation.as_ref();
    let current = current.map(|known| known.target_text.as_str());
    if entry.status != EntryStatus::Active || current != expected {
        return Err(TerminologyError::Changed(entry));
    }
    Ok(entry)
}

async fn view(
    db: &mut SqliteConnection,
    project: &Project,
    id: &str,
) -> Result<Box<TerminologyEntryView>, TerminologyError> {
    let entry = repository::view_entry_in(db, id, &project.target_lang, &project.id).await?;
    Ok(Box::new(entry))
}

/// Write the term in `tx`, where it was read: nothing comes in between.
async fn write(
    state: &AppState,
    mut tx: Transaction<'_, Sqlite>,
    project: &Project,
    term: Term<'_>,
    change: TermChange,
) -> Result<TerminologyEntryView, TerminologyError> {
    let (id, current) = match term {
        Term::Known(entry) => {
            let input = UpdateTermInput {
                id: entry.id.clone(),
                canonical_text: entry.canonical_text,
                reading: entry.reading,
                part_of_speech: entry.part_of_speech,
                semantic_type: change.semantic_type.unwrap_or(entry.semantic_type),
                sense_key: entry.sense_key,
                status: EntryStatus::Active,
            };
            repository::update_entry_in(&mut tx, &input).await?;
            (entry.id, entry.translation)
        }
        Term::New(source) => {
            let semantic_type = change.semantic_type.unwrap_or_else(|| "general".into());
            let input = CreateTermInput {
                source_language: project.source_lang.clone(),
                canonical_text: source.to_string(),
                reading: None,
                part_of_speech: PartOfSpeech::ProperNoun,
                semantic_type,
                sense_key: String::new(),
            };
            let created = repository::create_entry(&mut *tx, &input).await?;
            (created.id, None)
        }
    };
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
            let input = UpsertTranslationInput {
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
            };
            repository::upsert_translation_in(&mut tx, &input).await?;
        }
    }
    tx.commit().await?;
    manual::index_entries(&state.db, &project.id, Some(&id)).await?;
    repository::view_entry(&state.db, &id, &project.target_lang, &project.id).await
}
