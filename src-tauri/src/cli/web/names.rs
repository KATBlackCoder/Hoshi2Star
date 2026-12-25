//! The names of a game (WB-D8): the short list of `glossary list`, and what
//! `glossary add`, `edit` and `archive` do. The rules are the ones of
//! `core/terminology/`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{json, Value};

use super::answer::{Answer, ApiError, Json, Path, Query};
use super::lines_per_page::MOST;
use super::server::Site;
use crate::cli::glossary::{
    all_terms, contradictions_json, lines_to_redo, names_of, outdated_of, query, term_error,
    term_json,
};
use crate::core::project_lock::ProjectLock;
use crate::core::terminology::names::{in_order, Name};
use crate::core::terminology::renamed::Outdated;
use crate::core::terminology::repository;
use crate::core::terminology::save::{add_term_core, correct_term_core, remove_term_core};
use crate::core::terminology::types::{EntryStatus, TerminologyEntryView, TerminologyQuery};
use crate::core::terminology::TerminologyError;
use crate::domain::types::Project;

/// Pairs that contradict each other, in one answer: the next ones come once
/// these are settled.
const PAIRS: usize = 20;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Asked {
    search: Option<String>,
    #[serde(default)]
    offset: usize,
    limit: Option<usize>,
}

/// `GET /api/projects/{project}/terms`: the names, or every word that matches
/// the search, name or not.
pub async fn terms(
    State(site): State<Arc<Site>>,
    Path(id): Path<String>,
    Query(asked): Query<Asked>,
) -> Answer {
    let project = site.project(&id).await?;
    let search = asked.search.filter(|text| !text.trim().is_empty());
    let is_short_list = search.is_none();
    let query = if is_short_list {
        names_of(&project)
    } else {
        TerminologyQuery {
            search,
            // The name to correct is often known by its translation.
            search_translations: true,
            ..query(&project)
        }
    };
    let entries = all_terms(&site.context, &site.state, query)
        .await
        .map_err(|error| site.refused(error))?;
    // Among all of them: the two may be on different pages.
    let mut pairs = if is_short_list {
        contradictions_json(&entries)
    } else {
        Vec::new()
    };
    let contradictory = pairs.len();
    pairs.truncate(PAIRS);
    let untranslated = entries.iter().filter(|term| term.translation.is_none());
    let untranslated = untranslated.count();
    let scanned = repository::was_scanned(&site.state.db, &project.id)
        .await
        .map_err(|error| site.failed(error))?;
    let names = in_order(entries);
    let limit = asked.limit.unwrap_or(MOST).min(MOST);
    let outdated = site.outdated(&project.id).await?;
    let page = names.iter().skip(asked.offset).take(limit);
    let page = page.map(|name| {
        let mut term = name_json(name);
        add_lines(&mut term, &outdated);
        term
    });
    for pair in &mut pairs {
        for name in ["name", "inside"] {
            add_lines(&mut pair[name], &outdated);
        }
    }
    Ok(Json(json!({
        "total": names.len(),
        "untranslated": untranslated,
        "scanned": scanned,
        "offset": asked.offset,
        "terms": page.collect::<Vec<_>>(),
        // Of all the names corrected here, on this page or not.
        "linesToRedo": lines_to_redo(outdated.iter().map(|(_, outdated)| outdated)),
        "contradictions": pairs,
        "contradictory": contradictory,
    })))
}

fn name_json(name: &Name) -> Value {
    let mut term = term_json(&name.entry);
    term["linkedTo"] = json!(name.linked_to);
    term
}

/// For a name corrected in the page, until the terminal has asked what to do
/// with them: how many lines were translated without it.
fn add_lines(term: &mut Value, outdated: &[(String, Outdated)]) {
    if let Some((_, outdated)) = outdated.iter().find(|(id, _)| term["id"] == **id) {
        term["linesToRedo"] = json!(outdated.lines.len());
        term["linesProtected"] = json!(outdated.protected);
    }
}

impl Site {
    async fn outdated(&self, project_id: &str) -> Result<Vec<(String, Outdated)>, ApiError> {
        let entries = self.link.renamed(project_id);
        outdated_of(&self.context, &self.state, project_id, entries)
            .await
            .map_err(|error| self.refused(error))
    }

    /// No run, scan or export of the project starts while the returned values
    /// live. Refused while one is going on: a run reads the names at each batch
    /// and would leave both translations in the game, a scan would write over
    /// this one, and an export has already checked the lines.
    async fn naming(&self, project: &Project) -> Result<(impl Drop + '_, ProjectLock), ApiError> {
        let lang = self.context.lang();
        let writing = self.exports.writing(&project.id, lang).await?;
        let lock = ProjectLock::for_edit(&self.state.data_dir, &project.id)
            .map_err(|error| self.failed(error))?;
        Ok((writing, lock))
    }

    /// A name that was not written, and why.
    fn unnamed(&self, error: TerminologyError) -> ApiError {
        let lang = self.context.lang();
        match error {
            TerminologyError::NotFound(_) => ApiError::new(
                StatusCode::NOT_FOUND,
                "unknown_term",
                lang.tr(
                    "Ce nom n'est plus dans le glossaire.",
                    "This name is no longer in the glossary.",
                ),
            ),
            TerminologyError::Changed(entry) if entry.status != EntryStatus::Active => {
                ApiError::new(
                    StatusCode::CONFLICT,
                    "term_removed",
                    lang.tr(
                        "Ce nom a été retiré entre-temps. Rien n'a été écrit.",
                        "This name was removed in the meantime. Nothing was written.",
                    ),
                )
            }
            TerminologyError::Changed(entry) => {
                let message = lang.tr(
                    "Ce nom a changé entre-temps, ici ou ailleurs. Rien n'a été écrit.",
                    "This name has changed in the meantime, here or elsewhere. Nothing was written.",
                );
                ApiError::new(StatusCode::CONFLICT, "term_changed", message)
                    .details(json!({ "target": term_json(&entry)["target"] }))
            }
            other => self.refused(term_error(&self.context, other)),
        }
    }

    /// A name just written, with the lines that do not have it.
    async fn named(
        &self,
        project: &Project,
        before: Option<&str>,
        entry: &TerminologyEntryView,
    ) -> Answer {
        let mut term = term_json(entry);
        let after = term["target"].as_str().unwrap_or_default();
        self.link.rename(&project.id, &entry.id, before, after);
        add_lines(&mut term, &self.outdated(&project.id).await?);
        Ok(Json(json!({ "term": term })))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adding {
    source: String,
    target: String,
}

/// `POST /api/projects/{project}/terms`: add a name, or bring back one that
/// was removed.
pub async fn add(
    State(site): State<Arc<Site>>,
    Path(id): Path<String>,
    Json(asked): Json<Adding>,
) -> Answer {
    let project = site.project(&id).await?;
    let _naming = site.naming(&project).await?;
    let lang = site.context.lang();
    let written = add_term_core(&site.state, &project, &asked.source, &asked.target).await;
    // Even after a failure: something may have been written.
    site.link.forget_blocked();
    let entry = written.map_err(|error| {
        match error {
        TerminologyError::Changed(entry) => {
            let term = term_json(&entry);
            let text = |field: &str| term[field].as_str().unwrap_or_default().to_string();
            let known = format!("{} → {}", text("source"), text("target"));
            ApiError::new(
                StatusCode::CONFLICT,
                "term_known",
                lang.tr(
                    format!("Ce nom est déjà là : {known}. Rien n'a été écrit."),
                    format!("This name is already there: {known}. Nothing was written."),
                ),
            )
            .details(json!({ "source": term["source"] }))
        }
        TerminologyError::InvalidInput(_) => ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_term",
            lang.tr(
                "Impossible d'ajouter ce nom : écris un mot ou un nom court, comme dans le jeu, et \
                 sa traduction.",
                "This name cannot be added: write a word or a short name, as in the game, and its \
                 translation.",
            ),
        ),
        other => site.unnamed(other),
    }
    })?;
    site.named(&project, None, &entry).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Correcting {
    target: String,
    /// The translation the page showed, or null (WB-D6): always asked for.
    #[serde(deserialize_with = "Option::deserialize")]
    expected: Option<String>,
}

/// `PUT /api/projects/{project}/terms/{term}`: for this project only.
pub async fn correct(
    State(site): State<Arc<Site>>,
    Path((id, term)): Path<(String, String)>,
    Json(asked): Json<Correcting>,
) -> Answer {
    let project = site.project(&id).await?;
    let _naming = site.naming(&project).await?;
    let expected = asked.expected.as_deref();
    let written = correct_term_core(&site.state, &project, &term, &asked.target, expected).await;
    site.link.forget_blocked();
    let entry = written.map_err(|error| site.unnamed(error))?;
    site.named(&project, expected, &entry).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Removing {
    #[serde(deserialize_with = "Option::deserialize")]
    expected: Option<String>,
}

/// `DELETE /api/projects/{project}/terms/{term}`: for every project.
pub async fn remove(
    State(site): State<Arc<Site>>,
    Path((id, term)): Path<(String, String)>,
    Json(asked): Json<Removing>,
) -> Answer {
    let project = site.project(&id).await?;
    let _naming = site.naming(&project).await?;
    let removed = remove_term_core(&site.state, &project, &term, asked.expected.as_deref()).await;
    site.link.forget_blocked();
    removed.map_err(|error| site.unnamed(error))?;
    site.link.forget_renamed(&project.id, &term);
    Ok(Json(json!({})))
}
