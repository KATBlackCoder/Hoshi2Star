//! The names of a game (WB-D8): the short list of `glossary list`, and what
//! `glossary add`, `edit` and `archive` do. The rules are the ones of
//! `core/terminology/`.

use std::sync::Arc;

use axum::extract::State;
use serde::Deserialize;
use serde_json::{json, Value};

use super::answer::{Answer, Json, Path, Query};
use super::lines_per_page::MOST;
use super::server::Site;
use crate::cli::glossary::{all_terms, contradictions_json, names_of, query, term_json};
use crate::core::terminology::names::{in_order, Name};
use crate::core::terminology::repository;
use crate::core::terminology::types::TerminologyQuery;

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
    let page = names.iter().skip(asked.offset).take(limit);
    Ok(Json(json!({
        "total": names.len(),
        "untranslated": untranslated,
        "scanned": scanned,
        "offset": asked.offset,
        "terms": page.map(name_json).collect::<Vec<_>>(),
        "contradictions": pairs,
        "contradictory": contradictory,
    })))
}

fn name_json(name: &Name) -> Value {
    let mut term = term_json(&name.entry);
    term["linkedTo"] = json!(name.linked_to);
    term
}
