//! QA report generation — collect per-segment QA details and render to HTML.
//!
//! Preview is a pure read: errors are recalculated without changing segment
//! status or score. Only the explicit pre-export audit persists QA state.

use crate::core::qa::{self, QaError, QaSemanticContext};
use crate::core::terminology::resolver;
use crate::core::text_fit;
use crate::domain::types::{QaReport, QaTerminologyIssue};
use crate::engines::detector::Engine;
use crate::llm::context::{self, PromptContextClass};
use crate::utils::text::escape_xml;
use crate::utils::time::{civil_now, CivilTime};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QaSegmentDetail {
    pub segment_id: String,
    pub file_name: String,
    pub segment_number: u32,
    pub source_text: String,
    pub target_text: String,
    pub qa_score: u8,
    pub errors: Vec<QaError>,
}

// ---------------------------------------------------------------------------
// DB collection
// ---------------------------------------------------------------------------

/// Fetch all translated segments for `project_id`, recalculate QA errors
/// (including occurrence-scoped terminology checks), and return
/// `(total_checked, details)` where `total_checked` is the
/// number of segments examined and `details` only those with `score < 100`.
///
/// Uses `ROW_NUMBER()` (SQLite ≥ 3.25 — bundled libsqlite3-sys 0.30.1 → 3.46.x).
pub async fn collect_qa_details(
    pool: &SqlitePool,
    project_id: &str,
) -> Result<(usize, Vec<QaSegmentDetail>), sqlx::Error> {
    let (summary, details) = preview_project(pool, project_id).await?;
    Ok((summary.total_segments as usize, details))
}

async fn evaluate_project(
    pool: &SqlitePool,
    project_id: &str,
) -> Result<
    (
        QaReport,
        Vec<QaSegmentDetail>,
        Vec<(String, u8, &'static str)>,
    ),
    sqlx::Error,
> {
    #[derive(sqlx::FromRow)]
    struct Row {
        segment_id: String,
        file_name: String,
        seg_num: i64,
        source_text: String,
        target_text: String,
        engine: String,
        source_language: String,
        target_language: String,
        segment_kind: String,
        context_json: Option<String>,
        text_category: Option<String>,
        status: String,
        json_key: String,
    }

    let rows = sqlx::query_as::<_, Row>(
        "SELECT
            s.id AS segment_id,
            sf.file_name,
            ROW_NUMBER() OVER (PARTITION BY s.source_file_id ORDER BY s.rowid) AS seg_num,
            s.source_text,
            s.target_text,
            p.engine,
            COALESCE(p.source_language, 'ja') AS source_language,
            COALESCE(p.target_language, 'en') AS target_language,
            s.segment_kind,
            s.context_json,
            s.text_category,
            s.status,
            s.json_key
         FROM segments s
         JOIN source_files sf ON s.source_file_id = sf.id
         JOIN projects p ON sf.project_id = p.id
         WHERE sf.project_id = ?
           AND (s.status IN ('translated', 'reviewed', 'needs_review') OR s.target_text != '')
         ORDER BY sf.file_name, s.rowid",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let total_checked = rows.len();
    let ids: Vec<String> = rows.iter().map(|row| row.segment_id.clone()).collect();
    let engine = rows.first().map(|row| row.engine.as_str()).unwrap_or("");
    let context_bundles = context::build_context_bundles(pool, engine, &ids).await?;
    let target_language = rows
        .first()
        .map(|row| row.target_language.as_str())
        .unwrap_or("en");
    let terminology_rules = resolver::resolve_qa_rules_for_segments(pool, &ids, target_language)
        .await
        .map_err(|error| sqlx::Error::Protocol(error.to_string()))?;

    let (fit_dialogue, fit_descriptions) = text_fit::enabled_kinds(pool, project_id).await;
    let engine_fit = text_fit::engine_fit(engine);
    let mut variants =
        std::collections::HashMap::<(String, String), std::collections::HashSet<String>>::new();
    for row in &rows {
        if Engine::from_db_str(engine) == Some(Engine::MvMz)
            && context::mv_mz_context_class(&row.segment_kind) == PromptContextClass::Canonical
            && !row.target_text.trim().is_empty()
        {
            variants
                .entry((row.segment_kind.clone(), row.source_text.clone()))
                .or_default()
                .insert(row.target_text.trim().to_string());
        }
    }

    // Skill types looked up by name inside battle-command tags must stay
    // distinct after translation (indexOf would pick the first match).
    let mut skill_type_targets = std::collections::HashMap::<String, usize>::new();
    for row in &rows {
        if row.text_category.as_deref() == Some("system.skill_types")
            && row
                .context_json
                .as_deref()
                .is_some_and(|context| context.contains("keke_skill_type"))
            && !row.target_text.trim().is_empty()
        {
            *skill_type_targets
                .entry(row.target_text.trim().to_string())
                .or_default() += 1;
        }
    }

    let mut details = Vec::new();
    let mut ok_count = 0_i64;
    let mut critical_count = 0_i64;
    let mut errors_by_type = std::collections::HashMap::<String, usize>::new();
    let mut lines_by_type = std::collections::HashMap::<String, usize>::new();
    let mut terminology_by_entry = std::collections::HashMap::<String, QaTerminologyIssue>::new();
    let mut updates = Vec::with_capacity(total_checked);
    for (index, row) in rows.into_iter().enumerate() {
        let qa_neighbors = &context_bundles[index].qa_neighbors;
        let neighbor_targets = qa_neighbors.targets();
        let semantic_context = QaSemanticContext {
            source_language: &row.source_language,
            target_language: &row.target_language,
            segment_kind: &row.segment_kind,
            context_json: row.context_json.as_deref(),
            json_key: Some(row.json_key.as_str()),
            neighbor_sources: &qa_neighbors.sources,
            neighbor_targets: &neighbor_targets,
        };
        let mut result = qa::check_with_context(
            &row.source_text,
            &row.target_text,
            terminology_rules
                .get(&row.segment_id)
                .map(Vec::as_slice)
                .unwrap_or(&[]),
            &row.engine,
            &semantic_context,
        );
        // Text fitting lays these out at export: raw line width does not matter.
        let fitted = engine_fit.is_some_and(|fit| {
            fit.is_fitted_segment(
                &row.file_name,
                &row.json_key,
                &row.segment_kind,
                fit_dialogue,
                fit_descriptions,
            )
        });
        if fitted {
            result.drop_line_width();
        }
        let variant_count = variants
            .get(&(row.segment_kind.clone(), row.source_text.clone()))
            .map_or(0, std::collections::HashSet::len);
        if variant_count > 1 {
            result.add_error(QaError::InconsistentRepeatedSource {
                variants: variant_count,
            });
        }
        if row.text_category.as_deref() == Some("system.skill_types")
            && skill_type_targets
                .get(row.target_text.trim())
                .is_some_and(|count| *count > 1)
        {
            result.add_error(QaError::ConstraintViolation {
                rule: qa::CONSTRAINT_KEKE_SKILL_TYPE_UNIQUE.to_string(),
            });
        }
        let critical = result.has_critical_errors();
        if critical {
            critical_count += 1;
        }
        if result.score == 100 {
            ok_count += 1;
        }
        let types: std::collections::HashSet<&str> =
            result.errors.iter().map(QaError::type_key).collect();
        for kind in types {
            *lines_by_type.entry(kind.to_string()).or_default() += 1;
        }
        for error in &result.errors {
            *errors_by_type
                .entry(error.type_key().to_string())
                .or_default() += 1;
            if let QaError::TerminologyMismatch {
                entry_id,
                source_term,
                expected_targets,
                severity,
            } = error
            {
                let issue = terminology_by_entry
                    .entry(entry_id.clone())
                    .or_insert_with(|| QaTerminologyIssue {
                        entry_id: entry_id.clone(),
                        source_term: source_term.clone(),
                        expected_targets: expected_targets.clone(),
                        severity: format!("{severity:?}").to_lowercase(),
                        occurrences: 0,
                    });
                issue.occurrences += 1;
            }
        }
        let next_status = if critical {
            "needs_review"
        } else if row.status == "reviewed" {
            "reviewed"
        } else {
            "translated"
        };
        updates.push((row.segment_id.clone(), result.score, next_status));
        if result.score < 100 {
            details.push(QaSegmentDetail {
                segment_id: row.segment_id,
                file_name: row.file_name,
                segment_number: row.seg_num as u32,
                source_text: row.source_text,
                target_text: row.target_text,
                qa_score: result.score,
                errors: result.errors,
            });
        }
    }

    let mut terminology_issues = terminology_by_entry.into_values().collect::<Vec<_>>();
    terminology_issues.sort_by(|left, right| {
        right
            .occurrences
            .cmp(&left.occurrences)
            .then_with(|| left.source_term.cmp(&right.source_term))
    });
    Ok((
        QaReport {
            total_segments: total_checked as i64,
            ok_count,
            error_count: details.len() as i64,
            critical_count,
            errors_by_type,
            lines_by_type,
            terminology_issues,
        },
        details,
        updates,
    ))
}

/// Recalculate project QA without mutating status, score or timestamps.
pub async fn preview_project(
    pool: &SqlitePool,
    project_id: &str,
) -> Result<(QaReport, Vec<QaSegmentDetail>), sqlx::Error> {
    let (summary, details, _) = evaluate_project(pool, project_id).await?;
    Ok((summary, details))
}

/// Explicit pre-export audit. Evaluation remains read-only until every result
/// is available, then all status/score updates are committed atomically.
pub async fn audit_project(
    pool: &SqlitePool,
    project_id: &str,
) -> Result<(QaReport, Vec<QaSegmentDetail>), sqlx::Error> {
    let (summary, details, updates) = evaluate_project(pool, project_id).await?;
    let mut transaction = pool.begin().await?;
    for (segment_id, score, status) in updates {
        sqlx::query(
            "UPDATE segments SET qa_score = ?, status = ?, updated_at = datetime('now') \
             WHERE id = ?",
        )
        .bind(i64::from(score))
        .bind(status)
        .bind(segment_id)
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok((summary, details))
}

// ---------------------------------------------------------------------------
// HTML generation
// ---------------------------------------------------------------------------

struct Labels {
    title: &'static str,
    generated: &'static str,
    segments_with_errors: &'static str,
    checked: &'static str,
    missing_ph: &'static str,
    line_long: &'static str,
    bom: &'static str,
    terminology: &'static str,
    semantic: &'static str,
    filter_file: &'static str,
    filter_all_files: &'static str,
    filter_score: &'static str,
    filter_all_errors: &'static str,
    filter_lt90: &'static str,
    filter_lt70: &'static str,
    col_file: &'static str,
    col_num: &'static str,
    col_source: &'static str,
    col_target: &'static str,
    col_score: &'static str,
    col_errors: &'static str,
    all_pass: &'static str,
    no_rows: &'static str,
    err_missing_ph: &'static str,
    err_unknown_ph: &'static str,
    err_face_prefix: &'static str,
    err_line_long: &'static str,
    err_bom: &'static str,
    err_terminology: &'static str,
    err_empty: &'static str,
    err_unchanged: &'static str,
    err_source_script: &'static str,
    err_expansion: &'static str,
    err_context: &'static str,
    err_inconsistent: &'static str,
    err_constraint: &'static str,
}

fn labels(lang: &str) -> Labels {
    if lang == "fr" {
        Labels {
            title: "Rapport QA",
            generated: "Généré le",
            segments_with_errors: "segments avec erreurs",
            checked: "vérifiés",
            missing_ph: "Placeholder manquant",
            line_long: "Ligne trop longue",
            bom: "BOM UTF-8",
            terminology: "Terminologie non respectée",
            semantic: "Erreurs sémantiques critiques",
            filter_file: "Fichier :",
            filter_all_files: "Tous les fichiers",
            filter_score: "Score :",
            filter_all_errors: "Toutes les erreurs",
            filter_lt90: "Score &lt; 90",
            filter_lt70: "Score &lt; 70 (critique)",
            col_file: "Fichier",
            col_num: "#",
            col_source: "Source",
            col_target: "Cible",
            col_score: "Score",
            col_errors: "Erreurs",
            all_pass: "✅ Tous les segments passent le QA — aucune erreur détectée.",
            no_rows: "Aucune ligne ne correspond aux filtres actifs.",
            err_missing_ph: "Placeholder manquant",
            err_unknown_ph: "Marque technique",
            err_face_prefix: "Préfixe de visage",
            err_line_long: "Ligne trop longue",
            err_bom: "BOM UTF-8",
            err_terminology: "Terminologie",
            err_constraint: "Règle d'affichage",
            err_empty: "Vide",
            err_unchanged: "Source inchangée",
            err_source_script: "Écriture source",
            err_expansion: "Expansion",
            err_context: "Fuite de contexte",
            err_inconsistent: "Incohérence répétée",
        }
    } else {
        Labels {
            title: "QA Report",
            generated: "Generated",
            segments_with_errors: "segments with errors",
            checked: "checked",
            missing_ph: "Missing placeholder",
            line_long: "Line too long",
            bom: "BOM detected",
            terminology: "Terminology mismatch",
            semantic: "Critical semantic errors",
            filter_file: "File:",
            filter_all_files: "All files",
            filter_score: "Score:",
            filter_all_errors: "All errors",
            filter_lt90: "Score &lt; 90",
            filter_lt70: "Score &lt; 70 (critical)",
            col_file: "File",
            col_num: "#",
            col_source: "Source",
            col_target: "Target",
            col_score: "Score",
            col_errors: "Errors",
            all_pass: "✅ All segments pass QA — no errors found.",
            no_rows: "No rows match the current filters.",
            err_missing_ph: "Missing placeholder",
            err_unknown_ph: "Technical mark",
            err_face_prefix: "Face prefix",
            err_line_long: "Line too long",
            err_bom: "BOM detected",
            err_terminology: "Terminology mismatch",
            err_constraint: "Display rule",
            err_empty: "Empty",
            err_unchanged: "Unchanged source",
            err_source_script: "Source script",
            err_expansion: "Expansion",
            err_context: "Context leak",
            err_inconsistent: "Repeated inconsistency",
        }
    }
}

/// Format current wall-clock time as "YYYY-MM-DD HH:MM:SS UTC" without external crates.
fn unix_timestamp_to_date_str() -> String {
    let CivilTime {
        year: yr,
        month: mon,
        day: d,
        hour,
        minute: min,
        second: sec,
    } = civil_now();
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
        yr, mon, d, hour, min, sec
    )
}

/// Generate a standalone HTML QA report.
///
/// `total_checked` is the number of segments examined (all translated
/// segments), not just the ones with errors — see [`collect_qa_details`].
/// `lang` is "en" or "fr". The output is a self-contained file with inline CSS
/// and JS — no external resources, no server required.
pub fn generate_qa_html(
    project_title: &str,
    details: &[QaSegmentDetail],
    total_checked: usize,
    lang: &str,
) -> String {
    use std::collections::HashSet;
    use std::fmt::Write as _;

    let lbl = labels(lang);
    let now = unix_timestamp_to_date_str();

    // Statistics
    let total_with_errors = details.len();

    let mut count_missing_ph: usize = 0;
    let mut count_line_long: usize = 0;
    let mut count_bom: usize = 0;
    let mut count_terminology: usize = 0;
    let mut count_semantic: usize = 0;

    for d in details {
        for e in &d.errors {
            match e {
                QaError::MissingPlaceholder { .. }
                | QaError::UnknownPlaceholder { .. }
                | QaError::MisplacedFacePrefix { .. }
                | QaError::MissingFormatSpecifier { .. } => count_missing_ph += 1,
                QaError::LineTooLong { .. } => count_line_long += 1,
                QaError::BomDetected => count_bom += 1,
                QaError::TerminologyMismatch { .. } => count_terminology += 1,
                QaError::EmptyTranslation
                | QaError::UnchangedSource
                | QaError::SourceScriptRemaining { .. }
                | QaError::SuspiciousExpansion { .. }
                | QaError::ContextLeak { .. }
                | QaError::InconsistentRepeatedSource { .. }
                | QaError::ConstraintViolation { .. } => count_semantic += 1,
            }
        }
    }

    // Collect unique file names for the file filter dropdown
    let mut files_seen: Vec<&str> = Vec::new();
    let mut seen_set: HashSet<&str> = HashSet::new();
    for d in details {
        if seen_set.insert(d.file_name.as_str()) {
            files_seen.push(d.file_name.as_str());
        }
    }

    let mut out = String::new();
    let _ = write!(
        out,
        r#"<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{lbl_title} — {title_escaped}</title>
<style>
*{{box-sizing:border-box;margin:0;padding:0}}
body{{background:#1a1a1a;color:#e0e0e0;font-family:system-ui,sans-serif;font-size:13px;line-height:1.5;padding:24px}}
h1{{font-size:18px;font-weight:600;margin-bottom:4px}}
.meta{{color:#888;font-size:12px;margin-bottom:16px}}
.stats{{display:flex;gap:16px;flex-wrap:wrap;margin-bottom:20px;background:#222;border:1px solid #333;border-radius:6px;padding:12px 16px}}
.stat{{display:flex;flex-direction:column}}
.stat-label{{font-size:11px;color:#888;text-transform:uppercase;letter-spacing:.05em}}
.stat-value{{font-size:20px;font-weight:700}}
.stat-value.green{{color:#22c55e}}.stat-value.orange{{color:#f59e0b}}.stat-value.red{{color:#ef4444}}.stat-value.blue{{color:#60a5fa}}
.filters{{display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin-bottom:16px;background:#222;border:1px solid #333;border-radius:6px;padding:10px 14px}}
.filters label{{display:flex;align-items:center;gap:6px;font-size:12px;color:#ccc;cursor:pointer}}
.filters select{{background:#2a2a2a;color:#e0e0e0;border:1px solid #444;border-radius:4px;padding:4px 8px;font-size:12px;cursor:pointer}}
.filters input[type=checkbox]{{accent-color:#60a5fa}}
.filter-group{{display:flex;align-items:center;gap:8px}}
.filter-sep{{width:1px;height:20px;background:#444;margin:0 4px}}
table{{width:100%;border-collapse:collapse;font-size:12px}}
thead th{{background:#2a2a2a;color:#aaa;text-align:left;padding:8px 10px;border-bottom:2px solid #333;font-weight:600;text-transform:uppercase;letter-spacing:.04em;font-size:11px}}
tbody tr{{border-bottom:1px solid #2a2a2a}}
tbody tr:nth-child(even){{background:#1e1e1e}}
tbody tr.score-ok{{}}
tbody tr.score-warn{{border-left:3px solid #f59e0b}}
tbody tr.score-crit{{border-left:3px solid #ef4444}}
td{{padding:7px 10px;vertical-align:top}}
.score-badge{{display:inline-block;padding:1px 6px;border-radius:3px;font-weight:700;font-size:11px}}
.score-badge.ok{{background:#22c55e22;color:#22c55e}}
.score-badge.warn{{background:#f59e0b22;color:#f59e0b}}
.score-badge.crit{{background:#ef444422;color:#ef4444}}
.err-list{{display:flex;flex-direction:column;gap:3px}}
.err-item{{display:flex;align-items:flex-start;gap:4px;font-size:11px;color:#ccc}}
.err-dot{{width:6px;height:6px;border-radius:50%;flex-shrink:0;margin-top:4px}}
.err-dot.missing_placeholder{{background:#ef4444}}
.err-dot.unknown_placeholder{{background:#ef4444}}
.err-dot.misplaced_face_prefix{{background:#ef4444}}
.err-dot.line_too_long{{background:#f59e0b}}
.err-dot.bom_detected{{background:#f59e0b}}
.err-dot.terminology_mismatch{{background:#a78bfa}}
.err-dot.constraint_violation{{background:#ef4444}}
.err-dot.empty_translation,.err-dot.unchanged_source,.err-dot.source_script_remaining,.err-dot.suspicious_expansion,.err-dot.context_leak,.err-dot.inconsistent_repeated_source{{background:#ef4444}}
.source-text,.target-text{{max-width:280px;word-break:break-word;white-space:pre-wrap;font-family:monospace;font-size:11px;color:#ddd}}
.source-text{{color:#94a3b8}}
.no-data{{text-align:center;padding:40px;color:#666;font-size:14px}}
.file-col{{color:#60a5fa;font-size:11px;max-width:120px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}}
#no-rows-msg{{display:none}}
</style>
</head>
<body>
<h1>{lbl_title} — {title_escaped}</h1>
<p class="meta">{lbl_generated}: {now} &nbsp;·&nbsp; {total_with_errors} {lbl_segments_with_errors} / {total_checked} {lbl_checked}</p>
"#,
        lang = escape_xml(lang),
        lbl_title = lbl.title,
        title_escaped = escape_xml(project_title),
        lbl_generated = lbl.generated,
        now = now,
        total_with_errors = total_with_errors,
        lbl_segments_with_errors = lbl.segments_with_errors,
        total_checked = total_checked,
        lbl_checked = lbl.checked,
    );

    // Stats block
    let _ = write!(
        out,
        r#"<div class="stats">
<div class="stat"><span class="stat-label">{lbl_missing_ph}</span><span class="stat-value red">{count_missing_ph}</span></div>
<div class="stat"><span class="stat-label">{lbl_line_long}</span><span class="stat-value orange">{count_line_long}</span></div>
<div class="stat"><span class="stat-label">{lbl_bom}</span><span class="stat-value orange">{count_bom}</span></div>
<div class="stat"><span class="stat-label">{lbl_terminology}</span><span class="stat-value blue">{count_terminology}</span></div>
<div class="stat"><span class="stat-label">{lbl_semantic}</span><span class="stat-value red">{count_semantic}</span></div>
</div>
"#,
        lbl_missing_ph = lbl.missing_ph,
        count_missing_ph = count_missing_ph,
        lbl_line_long = lbl.line_long,
        count_line_long = count_line_long,
        lbl_bom = lbl.bom,
        count_bom = count_bom,
        lbl_terminology = lbl.terminology,
        count_terminology = count_terminology,
        lbl_semantic = lbl.semantic,
        count_semantic = count_semantic,
    );

    if details.is_empty() {
        let _ = write!(out, r#"<p class="no-data">{}</p>"#, lbl.all_pass);
        let _ = write!(out, "\n</body>\n</html>");
        return out;
    }

    // Filters
    let _ = write!(
        out,
        r#"<div class="filters">
<div class="filter-group">
<span style="color:#888;font-size:12px">{lbl_filter_file}</span>
<select id="fileFilter">
<option value="all">{lbl_all_files}</option>
"#,
        lbl_filter_file = lbl.filter_file,
        lbl_all_files = lbl.filter_all_files,
    );
    for f in &files_seen {
        let _ = writeln!(
            out,
            "<option value=\"{escaped}\">{escaped}</option>",
            escaped = escape_xml(f)
        );
    }
    let _ = write!(
        out,
        r#"</select>
</div>
<div class="filter-sep"></div>
<div class="filter-group">
<span style="color:#888;font-size:12px">{lbl_filter_score}</span>
<select id="scoreFilter">
<option value="all">{lbl_filter_all_errors}</option>
<option value="lt90">{lbl_filter_lt90}</option>
<option value="lt70">{lbl_filter_lt70}</option>
</select>
</div>
<div class="filter-sep"></div>
<div class="filter-group" style="gap:12px">
<label><input type="checkbox" class="err-filter" value="missing_placeholder" checked> {err_missing_ph}</label>
<label><input type="checkbox" class="err-filter" value="unknown_placeholder" checked> {err_unknown_ph}</label>
<label><input type="checkbox" class="err-filter" value="misplaced_face_prefix" checked> {err_face_prefix}</label>
<label><input type="checkbox" class="err-filter" value="line_too_long" checked> {err_line_long}</label>
<label><input type="checkbox" class="err-filter" value="bom_detected" checked> {err_bom}</label>
<label><input type="checkbox" class="err-filter" value="terminology_mismatch" checked> {err_terminology}</label>
<label><input type="checkbox" class="err-filter" value="empty_translation" checked> {err_empty}</label>
<label><input type="checkbox" class="err-filter" value="unchanged_source" checked> {err_unchanged}</label>
<label><input type="checkbox" class="err-filter" value="source_script_remaining" checked> {err_source_script}</label>
<label><input type="checkbox" class="err-filter" value="suspicious_expansion" checked> {err_expansion}</label>
<label><input type="checkbox" class="err-filter" value="context_leak" checked> {err_context}</label>
<label><input type="checkbox" class="err-filter" value="inconsistent_repeated_source" checked> {err_inconsistent}</label>
<label><input type="checkbox" class="err-filter" value="constraint_violation" checked> {err_constraint}</label>
</div>
</div>
"#,
        lbl_filter_score = lbl.filter_score,
        lbl_filter_all_errors = lbl.filter_all_errors,
        lbl_filter_lt90 = lbl.filter_lt90,
        lbl_filter_lt70 = lbl.filter_lt70,
        err_missing_ph = lbl.err_missing_ph,
        err_unknown_ph = lbl.err_unknown_ph,
        err_face_prefix = lbl.err_face_prefix,
        err_line_long = lbl.err_line_long,
        err_bom = lbl.err_bom,
        err_terminology = lbl.err_terminology,
        err_empty = lbl.err_empty,
        err_unchanged = lbl.err_unchanged,
        err_source_script = lbl.err_source_script,
        err_expansion = lbl.err_expansion,
        err_context = lbl.err_context,
        err_inconsistent = lbl.err_inconsistent,
        err_constraint = lbl.err_constraint,
    );

    // Table
    let _ = write!(
        out,
        r#"<p id="no-rows-msg" style="color:#666;padding:20px 0">{no_rows}</p>
<table id="qaTable">
<thead><tr>
<th>{col_file}</th><th>{col_num}</th><th>{col_source}</th>
<th>{col_target}</th><th>{col_score}</th><th>{col_errors}</th>
</tr></thead>
<tbody>
"#,
        no_rows = lbl.no_rows,
        col_file = lbl.col_file,
        col_num = lbl.col_num,
        col_source = lbl.col_source,
        col_target = lbl.col_target,
        col_score = lbl.col_score,
        col_errors = lbl.col_errors,
    );

    let use_fr = lang == "fr";
    for d in details {
        let score_class = if d.qa_score < 70 {
            "score-crit"
        } else {
            "score-warn"
        };
        let badge_class = if d.qa_score < 70 { "crit" } else { "warn" };

        // data-errors = comma-separated list of unique error type keys
        let mut error_types: Vec<&str> = d.errors.iter().map(QaError::type_key).collect();
        error_types.dedup();
        let data_errors = error_types.join(",");

        let _ = writeln!(
            out,
            "<tr class=\"{score_class}\" data-file=\"{file_escaped}\" data-score=\"{score}\" data-errors=\"{data_errors}\">",
            score_class = score_class,
            file_escaped = escape_xml(&d.file_name),
            score = d.qa_score,
            data_errors = escape_xml(&data_errors),
        );

        // File col
        let _ = writeln!(
            out,
            "<td class=\"file-col\" title=\"{file_escaped}\">{file_escaped}</td>",
            file_escaped = escape_xml(&d.file_name),
        );

        // Segment number
        let _ = writeln!(out, "<td>{}</td>", d.segment_number);

        // Source text
        let _ = writeln!(
            out,
            "<td><span class=\"source-text\">{}</span></td>",
            escape_xml(&d.source_text)
        );

        // Target text
        let _ = writeln!(
            out,
            "<td><span class=\"target-text\">{}</span></td>",
            escape_xml(&d.target_text)
        );

        // Score badge
        let _ = writeln!(
            out,
            "<td><span class=\"score-badge {badge_class}\">{score}</span></td>",
            badge_class = badge_class,
            score = d.qa_score,
        );

        // Errors list
        out.push_str("<td><div class=\"err-list\">\n");
        for err in &d.errors {
            let key = err.type_key();
            let label = escape_xml(&err.label(if use_fr { "fr" } else { "en" }));
            let _ = writeln!(
                out,
                "<div class=\"err-item\"><span class=\"err-dot {key}\"></span><span>{label}</span></div>",
                key = key,
                label = label,
            );
        }
        out.push_str("</div></td>\n</tr>\n");
    }

    out.push_str("</tbody>\n</table>\n");

    // Inline JS
    let _ = write!(
        out,
        r#"<script>
(function(){{
  function applyFilters(){{
    var file=document.getElementById('fileFilter').value;
    var score=document.getElementById('scoreFilter').value;
    var checked=[].slice.call(document.querySelectorAll('.err-filter:checked')).map(function(cb){{return cb.value;}});
    var rows=[].slice.call(document.querySelectorAll('#qaTable tbody tr'));
    var visible=0;
    rows.forEach(function(row){{
      var rowFile=row.getAttribute('data-file');
      var rowScore=parseInt(row.getAttribute('data-score'),10);
      var rowErrors=row.getAttribute('data-errors').split(',');
      var fileOk=(file==='all'||rowFile===file);
      var scoreOk=(score==='all'||(score==='lt90'&&rowScore<90)||(score==='lt70'&&rowScore<70));
      var errOk=checked.length===0||rowErrors.some(function(e){{return checked.indexOf(e)>=0;}});
      var show=fileOk&&scoreOk&&errOk;
      row.style.display=show?'':'none';
      if(show)visible++;
    }});
    document.getElementById('no-rows-msg').style.display=visible===0?'block':'none';
  }}
  document.getElementById('fileFilter').addEventListener('change',applyFilters);
  document.getElementById('scoreFilter').addEventListener('change',applyFilters);
  [].slice.call(document.querySelectorAll('.err-filter')).forEach(function(cb){{
    cb.addEventListener('change',applyFilters);
  }});
}})();
</script>
</body>
</html>
"#
    );

    out
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::qa::QaError;

    fn make_detail(
        file: &str,
        num: u32,
        source: &str,
        target: &str,
        score: u8,
        errors: Vec<QaError>,
    ) -> QaSegmentDetail {
        QaSegmentDetail {
            segment_id: "id-1".to_string(),
            file_name: file.to_string(),
            segment_number: num,
            source_text: source.to_string(),
            target_text: target.to_string(),
            qa_score: score,
            errors,
        }
    }

    #[test]
    fn test_escape_xml_special_chars() {
        assert_eq!(escape_xml("a & <b>"), "a &amp; &lt;b&gt;");
        assert_eq!(escape_xml("\"quoted\""), "&quot;quoted&quot;");
        assert_eq!(escape_xml("こんにちは"), "こんにちは");
    }

    #[test]
    fn test_generate_qa_html_structure() {
        let details = vec![
            make_detail(
                "Map001.json",
                1,
                r"\V[12] ゴールド",
                "coins",
                75,
                vec![QaError::MissingPlaceholder {
                    placeholder: r"\V[12]".to_string(),
                }],
            ),
            make_detail(
                "Map002.json",
                3,
                "こんにちは",
                &"A".repeat(56),
                90,
                vec![QaError::LineTooLong {
                    line: 1,
                    units: 56.0,
                    max_units: 55.38,
                    char_count: 56,
                }],
            ),
        ];

        let html = generate_qa_html("MyGame", &details, details.len(), "en");

        assert!(html.contains("<html"), "missing <html");
        assert!(html.contains("<table"), "missing <table");
        assert!(html.contains("MyGame"), "missing project title");
        assert!(html.contains("Map001.json"), "missing file name");
        assert!(html.contains(r"\V[12]"), "missing placeholder text");
        assert!(html.contains("coins"), "missing target text");
        assert!(html.contains("75"), "missing score");
        assert!(html.contains("QA Report"), "missing report title");
        assert!(html.contains("applyFilters"), "missing JS filter");
        assert!(
            !html.contains("All segments pass"),
            "should not show all-pass msg"
        );
    }

    #[test]
    fn misplaced_face_prefix_is_listed_coloured_and_filterable() {
        let details = vec![make_detail(
            "CommonEvent.dat",
            2,
            "@1\n「\\cself[8]」を失った。",
            "Lost \\cself[8]「@1\n」.",
            75,
            vec![QaError::MisplacedFacePrefix {
                expected: "@1".to_string(),
                found: "@1".to_string(),
            }],
        )];
        let html = generate_qa_html("Wolf", &details, details.len(), "fr");
        assert!(html.contains("data-errors=\"misplaced_face_prefix\""));
        assert!(html.contains(".err-dot.misplaced_face_prefix{background:#ef4444}"));
        assert!(html.contains("value=\"misplaced_face_prefix\" checked> Préfixe de visage"));
        assert!(html.contains("Préfixe de visage @1 déplacé"));
    }

    #[test]
    fn a_leftover_mark_is_listed_coloured_and_filterable() {
        let result = qa::check("はい", "Yes ⟦ph_N⟧", &[], "mv_mz");
        let details = vec![make_detail(
            "Map001.json",
            1,
            "はい",
            "Yes ⟦ph_N⟧",
            result.score,
            result.errors,
        )];
        let html = generate_qa_html("MZ", &details, details.len(), "fr");
        assert!(html.contains("data-errors=\"unknown_placeholder\""));
        assert!(html.contains(".err-dot.unknown_placeholder{background:#ef4444}"));
        assert!(html.contains("value=\"unknown_placeholder\" checked> Marque technique"));
    }

    #[test]
    fn test_generate_qa_html_empty_details() {
        let html = generate_qa_html("EmptyProject", &[], 0, "en");
        assert!(html.contains("All segments pass QA"));
        assert!(
            !html.contains("<table"),
            "should not emit table for empty details"
        );
    }

    #[test]
    fn test_generate_qa_html_fr_labels() {
        let details = vec![make_detail(
            "Map001.json",
            1,
            "source",
            "cible",
            85,
            vec![QaError::BomDetected],
        )];
        let html = generate_qa_html("MonJeu", &details, details.len(), "fr");
        assert!(html.contains("Rapport QA"), "missing FR title");
        assert!(html.contains("Généré le"), "missing FR generated label");
        assert!(html.contains("BOM UTF-8"), "missing FR bom label");
    }

    // --- Occurrence-scoped terminology + real denominator ---

    /// Seed a minimal project with two translated segments:
    /// - s1 violates the terminology rule ハルカ→Haruka
    /// - s2 is clean
    async fn seed_project(pool: &sqlx::SqlitePool) {
        sqlx::query(
            "INSERT INTO projects (id, name, engine, game_path) VALUES ('p1','T','mv_mz','/tmp')",
        )
        .execute(pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO source_files (id, project_id, file_name, file_path, file_type) \
             VALUES ('f1','p1','Map001.json','/tmp/Map001.json','map')",
        )
        .execute(pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO segments (id, source_file_id, json_key, source_text, target_text, status) \
             VALUES ('s1','f1','/1/t','ハルカはどこ？','Where is she?','translated')",
        )
        .execute(pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO segments (id, source_file_id, json_key, source_text, target_text, status) \
             VALUES ('s2','f1','/2/t','こんにちは','Hello','translated')",
        )
        .execute(pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO terminology_entries (\
                id, source_language, canonical_text, normalized_text, part_of_speech, \
                semantic_type, sense_key, status, origin, confidence\
             ) VALUES ('e1','ja','ハルカ','ハルカ','proper_noun','character','','active','manual',1.0); \
             INSERT INTO terminology_occurrences (\
                entry_id, project_id, segment_id, surface_text, engine_kind, occurrence_count\
             ) VALUES ('e1','p1','s1','ハルカ','dialogue',1); \
             INSERT INTO terminology_translations (\
                id, entry_id, target_language, target_text, enforcement, confidence\
             ) VALUES ('t1','e1','en','Haruka','preferred',1.0)",
        )
        .execute(pool)
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_collect_qa_details_applies_occurrence_scoped_terms() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let pool = crate::db::pool::init(tmp.path().to_str().unwrap())
            .await
            .unwrap();
        seed_project(&pool).await;

        let (total_checked, details) = collect_qa_details(&pool, "p1").await.unwrap();

        // Both translated segments were examined, only s1 has an error.
        assert_eq!(total_checked, 2);
        assert_eq!(details.len(), 1);
        assert_eq!(details[0].segment_id, "s1");

        // A segment with an exact occurrence but no accepted target must
        // surface a TerminologyMismatch.
        assert!(
            details.iter().any(|d| d
                .errors
                .iter()
                .any(|e| matches!(e, QaError::TerminologyMismatch { .. }))),
            "expected a TerminologyMismatch for s1 (ハルカ → Haruka missing), got: {details:?}"
        );
        let (summary, _) = preview_project(&pool, "p1").await.unwrap();
        assert_eq!(summary.terminology_issues.len(), 1);
        assert_eq!(summary.terminology_issues[0].entry_id, "e1");
        assert_eq!(summary.terminology_issues[0].occurrences, 1);
    }

    #[test]
    fn test_generate_qa_html_denominator_uses_total_checked() {
        let details = vec![make_detail(
            "Map001.json",
            1,
            "source",
            "target",
            85,
            vec![QaError::BomDetected],
        )];
        let html = generate_qa_html("MyGame", &details, 10, "en");
        assert!(
            html.contains("1 segments with errors / 10 checked"),
            "denominator must be the real checked total, not details.len()"
        );
    }
}
