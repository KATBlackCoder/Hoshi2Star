//! Attach the terms a person added to the lines that hold them.
//!
//! A term only reaches the model for the segments where it has an occurrence.
//! The scan records the ones its analyser cuts out, and skips the segments it
//! has already read: a term added by hand would never act on its own.

use sqlx::SqlitePool;

use super::normalize::normalize_term;
use super::{Result, TerminologyError};
use crate::db::pool::begin_write;

/// Record where the active terms added by hand, or only `entry_id` whatever
/// its origin, are found in a project. Occurrences the scan already recorded
/// are kept. Returns the number of lines holding at least one of them.
pub async fn index_entries(
    pool: &SqlitePool,
    project_id: &str,
    entry_id: Option<&str>,
) -> Result<usize> {
    let language: String = sqlx::query_scalar("SELECT source_language FROM projects WHERE id = ?")
        .bind(project_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| TerminologyError::NotFound(project_id.to_string()))?;
    let entries: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT id, canonical_text, normalized_text FROM terminology_entries \
         WHERE source_language = ? AND status = 'active' \
           AND ((? IS NULL AND origin IN ('manual', 'import')) OR id = ?)",
    )
    .bind(language.trim().to_lowercase())
    .bind(entry_id)
    .bind(entry_id)
    .fetch_all(pool)
    .await?;
    if entries.is_empty() {
        return Ok(0);
    }
    let segments: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT s.id, s.source_text, s.segment_kind FROM segments s \
         JOIN source_files sf ON sf.id = s.source_file_id WHERE sf.project_id = ?",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let mut lines = 0;
    let mut transaction = begin_write(pool).await?;
    for (segment_id, source, kind) in &segments {
        // Empty once normalized: nothing to find.
        let Ok(source) = normalize_term(source, &language) else {
            continue;
        };
        let mut found = false;
        for (id, canonical, normalized) in &entries {
            let count = occurrences(&source, normalized);
            if count == 0 {
                continue;
            }
            found = true;
            sqlx::query(
                "INSERT INTO terminology_occurrences (\
                    entry_id, project_id, segment_id, surface_text, engine_kind, occurrence_count\
                 ) SELECT ?, ?, ?, ?, ?, ? WHERE NOT EXISTS (\
                    SELECT 1 FROM terminology_occurrences WHERE entry_id = ? AND segment_id = ?)",
            )
            .bind(id)
            .bind(project_id)
            .bind(segment_id)
            .bind(canonical)
            .bind(kind)
            .bind(count as i64)
            .bind(id)
            .bind(segment_id)
            .execute(&mut *transaction)
            .await?;
        }
        lines += usize::from(found);
    }
    transaction.commit().await?;
    Ok(lines)
}

/// Times `term` is found in `text`. Where words are separated ("or" in
/// "forest"), a part of a longer word does not count.
fn occurrences(text: &str, term: &str) -> usize {
    let joins = |inside: Option<char>, outside: Option<char>| matches!((inside, outside), (Some(a), Some(b)) if is_spaced(a) && is_spaced(b));
    text.match_indices(term)
        .filter(|(start, _)| {
            let end = start + term.len();
            !joins(term.chars().next(), text[..*start].chars().next_back())
                && !joins(term.chars().next_back(), text[end..].chars().next())
        })
        .count()
}

/// Letters and digits of the scripts that separate their words, unlike the
/// Japanese and Chinese ones.
fn is_spaced(character: char) -> bool {
    character.is_alphanumeric()
        && !matches!(character, '\u{2e80}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_term_is_found_as_a_word() {
        assert_eq!(occurrences("空から星が落ちた。星だ", "星"), 2);
        assert_eq!(occurrences("the or in the forest", "or"), 1);
        assert_eq!(occurrences("hp potion, hpx", "hp"), 1);
        assert_eq!(occurrences("dark knight's sword", "dark knight"), 1);
        // A Japanese name against Latin letters: no word limit to respect.
        assert_eq!(occurrences("勇者a", "勇者"), 1);
    }
}
