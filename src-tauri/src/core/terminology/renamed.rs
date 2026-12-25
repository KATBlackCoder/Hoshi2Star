//! The translated lines that do not follow the translation of a name, after
//! it was changed: which ones may be translated again, and which ones belong
//! to a person.
//!
//! The status does not tell a correction made by hand from a translation of
//! the model: both are `translated`. The translation memory does: the model
//! never writes in it. A line whose text is there, with any translation, is
//! left alone. So is a line marked as reviewed.

use std::collections::HashSet;

use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use super::resolver::resolve_qa_rules_for_segments;
use super::Result;
use crate::core::tm;

/// Lines read at a time, well below the bind limit of SQLite.
const CHUNK: usize = 400;

/// A translated line without the name it should have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutdatedLine {
    pub id: String,
    pub source: String,
    pub target: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outdated {
    /// In the order of the project.
    pub lines: Vec<OutdatedLine>,
    /// Lines without the name too, but maybe written by a person.
    pub protected: usize,
}

/// The lines of a project that hold the term `entry_id` and were translated
/// without its translation. None when nothing asks for it.
pub async fn outdated_lines(
    pool: &SqlitePool,
    project_id: &str,
    entry_id: &str,
) -> Result<Outdated> {
    let (source_language, target_language): (String, String) =
        sqlx::query_as("SELECT source_language, target_language FROM projects WHERE id = ?")
            .bind(project_id)
            .fetch_one(pool)
            .await?;
    let rows: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT s.id, s.source_text, s.target_text, s.status FROM segments s \
         JOIN source_files f ON f.id = s.source_file_id \
         WHERE f.project_id = ? AND s.status != 'untranslated' AND TRIM(s.target_text) != '' \
           AND EXISTS (SELECT 1 FROM terminology_occurrences o \
                       WHERE o.segment_id = s.id AND o.entry_id = ?) \
         ORDER BY f.file_name, s.rowid",
    )
    .bind(project_id)
    .bind(entry_id)
    .fetch_all(pool)
    .await?;

    let lang_pair = format!("{source_language}-{target_language}");
    let mut outdated = Outdated::default();
    for rows in rows.chunks(CHUNK) {
        let ids: Vec<String> = rows.iter().map(|(id, ..)| id.clone()).collect();
        let rules = resolve_qa_rules_for_segments(pool, &ids, &target_language).await?;
        let by_hand = remembered(pool, rows.iter().map(|row| row.1.as_str()), &lang_pair).await?;
        for (id, source, target, status) in rows {
            let follows = rules
                .get(id)
                .and_then(|rules| rules.iter().find(|rule| rule.entry_id == entry_id))
                .is_none_or(|rule| !rule.is_expected() || rule.is_respected_by(target));
            if follows {
                continue;
            }
            // A text that cannot enter the memory leaves no trace there.
            if status == "reviewed"
                || by_hand.contains(&tm::hash_source(source))
                || !tm::is_reusable(source, target)
            {
                outdated.protected += 1;
            } else {
                outdated.lines.push(OutdatedLine {
                    id: id.clone(),
                    source: source.clone(),
                    target: target.clone(),
                });
            }
        }
    }
    Ok(outdated)
}

/// Hashes of the texts that have a translation in the memory.
async fn remembered(
    pool: &SqlitePool,
    sources: impl Iterator<Item = &str>,
    lang_pair: &str,
) -> Result<HashSet<String>> {
    let mut query =
        QueryBuilder::<Sqlite>::new("SELECT source_hash FROM tm_entries WHERE lang_pair = ");
    query.push_bind(lang_pair).push(" AND source_hash IN (");
    let mut hashes = query.separated(", ");
    for source in sources {
        hashes.push_bind(tm::hash_source(source));
    }
    query.push(")");
    let found: Vec<String> = query.build_query_scalar().fetch_all(pool).await?;
    Ok(found.into_iter().collect())
}
