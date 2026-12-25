//! `segments` and `set`: read the lines of a project and correct them.

use std::collections::{HashMap, HashSet};
use std::io::{IsTerminal, Read};

use serde_json::{json, Value};

use crate::cli::args::SegmentsArgs;
use crate::cli::output::{exit, CliError, CommandResult, Mark, Outcome};
use crate::cli::quality::{is_critical, qa_errors};
use crate::cli::{projects, shell_quoted, Context};
use crate::core::qa::QaError;
use crate::core::report::preview_project;
use crate::core::segments::{
    list_project_segments, untranslated_ids, update_segments_core, Corrected, EditRefusal,
    SegmentEdit, SegmentFilter, EXPORT_RUNNING,
};
use crate::state::AppState;

/// One line of the terminal, whatever the text holds.
pub fn one_line(text: &str) -> String {
    text.replace("\r\n", "⏎").replace(['\n', '\r'], "⏎")
}

fn error_lines(errors: &[QaError], lang: &str) -> Vec<(Mark, String)> {
    errors
        .iter()
        .map(|error| {
            let mark = if error.is_critical() {
                Mark::Fail
            } else {
                Mark::Warn
            };
            (mark, one_line(&error.label(lang)))
        })
        .collect()
}

pub async fn segments(context: &Context, args: SegmentsArgs) -> CommandResult {
    let lang = context.lang();
    let state = context.state().await?;
    let project = projects::find(context, &state, &args.project.project).await?;

    // The errors come from the control of the whole project, as for `export`.
    let mut errors: HashMap<String, Vec<QaError>> = HashMap::new();
    if args.critical {
        let (_, details) = preview_project(&state.db, &project.id)
            .await
            .map_err(|error| context.engine_error(error))?;
        errors = details
            .into_iter()
            .filter(|detail| is_critical(&detail.errors))
            .map(|detail| (detail.segment_id, detail.errors))
            .collect();
    }
    let filter = SegmentFilter {
        status: args.status.clone(),
        search: args.search.clone(),
        file: None,
        until: None,
        ids: args.critical.then(|| errors.keys().cloned().collect()),
    };
    let found = list_project_segments(
        &state.db,
        &project.id,
        &filter,
        i64::from(args.limit),
        i64::from(args.offset),
    )
    .await
    .map_err(|error| context.engine_error(error))?;

    let mut lines = Vec::new();
    let mut entries = Vec::new();
    for segment in &found.items {
        let errors = errors.get(&segment.id).map(Vec::as_slice);
        let mut line = json!({
            "id": segment.id,
            "file": segment.file_name,
            "key": segment.json_key,
            "kind": segment.segment_kind,
            "speaker": segment.speaker,
            "source": segment.source_text,
            "target": segment.target_text,
            "status": segment.status,
            "score": segment.qa_score,
        });
        if let Some(errors) = errors {
            line["errors"] = json!(qa_errors(errors, lang));
        }
        lines.push(line);

        let mut texts = vec![(Mark::Plain, one_line(&segment.source_text))];
        if !segment.target_text.is_empty() {
            texts.push((Mark::Plain, one_line(&segment.target_text)));
        }
        texts.extend(error_lines(errors.unwrap_or_default(), lang.code()));
        entries.push((
            format!("{}  {}  {}", segment.id, segment.file_name, segment.status),
            texts,
        ));
    }

    let first = i64::from(args.offset) + 1;
    let last = i64::from(args.offset) + found.items.len() as i64;
    let mut outcome = Outcome::new(json!({
        "projectId": project.id,
        "total": found.total,
        "offset": args.offset,
        "segments": lines,
    }))
    .title(projects::project_title(&project));
    for (title, texts) in entries {
        outcome = outcome.entry(title, texts);
    }
    outcome = if found.items.is_empty() {
        outcome.line(Mark::Plain, lang.tr("Aucune ligne.", "No line."))
    } else {
        let total = lang.number(found.total);
        outcome.line(
            Mark::Plain,
            lang.tr(
                format!("Lignes {first} à {last} sur {total}."),
                format!("Lines {first} to {last} of {total}."),
            ),
        )
    };
    let id = project.id.get(..8).unwrap_or(&project.id);
    if last < found.total && !found.items.is_empty() {
        let mut command = format!("segments {id}");
        if let Some(status) = &args.status {
            command.push_str(&format!(" --status {status}"));
        }
        if args.critical {
            command.push_str(" --critical");
        }
        if let Some(search) = &args.search {
            command.push_str(&format!(" --search {}", shell_quoted(search)));
        }
        command.push_str(&format!(" --limit {} --offset {last}", args.limit));
        outcome = outcome.next(command);
    }
    if !found.items.is_empty() {
        outcome = outcome.next(lang.tr(
            format!("set {id} < corrections.json"),
            format!("set {id} < corrections.json"),
        ));
    }
    Ok(outcome)
}

fn read_edits(context: &Context) -> Result<Vec<SegmentEdit>, CliError> {
    let lang = context.lang();
    let invalid = |reason: String| {
        CliError::new(
            exit::USAGE,
            "invalid_input",
            lang.tr(
                format!("Corrections illisibles, rien n'a été écrit : {reason}"),
                format!("Unreadable corrections, nothing was written: {reason}"),
            ),
        )
        .hint(lang.tr(
            r#"Attendu sur l'entrée standard : [{"id": "…", "target": "…"}]. Un « target » vide enlève la traduction."#,
            r#"Expected on standard input: [{"id": "…", "target": "…"}]. An empty "target" removes the translation."#,
        ))
    };
    let mut stdin = std::io::stdin();
    if stdin.is_terminal() {
        // Typed by hand, the escape codes would be fine but nobody expects it.
        return Err(invalid(lang.tr(
            "l'entrée standard est le clavier",
            "standard input is the keyboard",
        )));
    }
    let mut text = String::new();
    stdin
        .read_to_string(&mut text)
        .map_err(|error| invalid(error.to_string()))?;
    let edits: Vec<SegmentEdit> = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|error| invalid(error.to_string()))?;
    if edits.is_empty() {
        return Err(invalid(lang.tr("la liste est vide", "the list is empty")));
    }
    Ok(edits)
}

/// A line with something to look at.
#[derive(Debug, Clone)]
pub struct BlockedLine {
    pub id: String,
    pub source: String,
    pub target: String,
    /// Empty when the line has no translation.
    pub errors: Vec<QaError>,
}

#[derive(Debug, Default)]
pub struct Blocked {
    /// Critical errors first, then the first lines without a translation.
    pub lines: Vec<BlockedLine>,
    /// How many there are, even those not in `lines`.
    pub total: usize,
    /// Lines with errors that do not prevent the export.
    pub pointed_out: Vec<BlockedLine>,
}

/// Lines without a translation shown by the menu: they are typed one by one.
const UNTRANSLATED: usize = 500;

/// The control of a whole project, by the rules of the export. The menu and
/// the page read it, so that both count the same lines (WB-D13).
#[derive(Debug, Default)]
pub struct Control {
    /// Lines with a critical error.
    pub critical: Vec<BlockedLine>,
    /// The other lines without a translation.
    pub untranslated: Vec<String>,
    /// Lines with errors that do not prevent the export.
    pub pointed_out: Vec<BlockedLine>,
}

impl Control {
    /// Lines to correct: what prevents the export.
    pub fn total(&self) -> usize {
        self.critical.len() + self.untranslated.len()
    }
}

pub async fn control(
    context: &Context,
    state: &AppState,
    project_id: &str,
) -> Result<Control, CliError> {
    let (_, details) = preview_project(&state.db, project_id)
        .await
        .map_err(|error| context.engine_error(error))?;
    let (critical, pointed_out): (Vec<_>, Vec<_>) = details
        .into_iter()
        .map(|detail| BlockedLine {
            id: detail.segment_id,
            source: detail.source_text,
            target: detail.target_text,
            errors: detail.errors,
        })
        .partition(|line| is_critical(&line.errors));
    let mut untranslated = untranslated_ids(&state.db, project_id)
        .await
        .map_err(|error| context.engine_error(error))?;
    // Counted above if it holds a text all the same.
    let counted: HashSet<&str> = critical.iter().map(|line| line.id.as_str()).collect();
    untranslated.retain(|id| !counted.contains(id.as_str()));
    Ok(Control {
        critical,
        untranslated,
        pointed_out,
    })
}

/// What prevents the export of a project, with the lines to correct.
pub async fn blocked(context: &Context, asked: &str) -> Result<Blocked, CliError> {
    let state = context.state().await?;
    let project = projects::find(context, &state, asked).await?;
    let mut control = control(context, &state, &project.id).await?;
    let total = control.total();
    control.untranslated.truncate(UNTRANSLATED);
    let filter = SegmentFilter {
        ids: Some(control.untranslated),
        ..SegmentFilter::default()
    };
    let untranslated =
        list_project_segments(&state.db, &project.id, &filter, UNTRANSLATED as i64, 0)
            .await
            .map_err(|error| context.engine_error(error))?;
    let mut lines = control.critical;
    lines.extend(untranslated.items.into_iter().map(|segment| BlockedLine {
        id: segment.id,
        source: segment.source_text,
        target: segment.target_text,
        errors: Vec::new(),
    }));
    Ok(Blocked {
        lines,
        total,
        pointed_out: control.pointed_out,
    })
}

pub async fn set(context: &Context, asked: &str) -> CommandResult {
    let edits = read_edits(context)?;
    write(context, asked, edits).await
}

/// Save translations given by the user.
pub async fn write(context: &Context, asked: &str, edits: Vec<SegmentEdit>) -> CommandResult {
    let lang = context.lang();
    let state = context.state().await?;
    let project = projects::find(context, &state, asked).await?;
    let written = update_segments_core(&state, &project.id, edits)
        .await
        .map_err(|refusal| edit_error(context, refusal))?;

    let mut lines: Vec<Value> = Vec::new();
    let mut critical = 0;
    let mut outcome = Outcome::new(Value::Null).title(projects::project_title(&project));
    for Corrected { segment, qa, .. } in &written {
        let translated = segment.status != "untranslated";
        // An emptied line is not an error: it waits for a translation again.
        let errors: &[QaError] = if translated { &qa.errors } else { &[] };
        critical += usize::from(is_critical(errors));
        lines.push(json!({
            "id": segment.id,
            "status": segment.status,
            "target": segment.target_text,
            "score": translated.then_some(qa.score),
            "critical": is_critical(errors),
            "errors": qa_errors(errors, lang),
        }));
        if !errors.is_empty() {
            let mut texts = vec![(Mark::Plain, one_line(&segment.target_text))];
            texts.extend(error_lines(errors, lang.code()));
            outcome = outcome.entry(segment.id.clone(), texts);
        }
    }
    outcome.data = json!({
        "projectId": project.id,
        "written": written.len(),
        "criticalCount": critical,
        "segments": lines,
    });
    let count = lang.lines(written.len());
    outcome = outcome.line(
        Mark::Ok,
        lang.tr(format!("Enregistré : {count}."), format!("Saved: {count}.")),
    );
    if critical > 0 {
        let count = lang.lines(critical);
        outcome.warn(
            "critical_errors",
            lang.tr(
                format!("Encore une erreur critique sur {count} : l'export sera refusé."),
                format!("Still a critical error on {count}: the export will be refused."),
            ),
        );
    }
    let id = project.id.get(..8).unwrap_or(&project.id);
    Ok(outcome.next(format!("qa {id}")))
}

pub fn edit_error(context: &Context, refusal: EditRefusal) -> CliError {
    let lang = context.lang();
    match refusal {
        EditRefusal::Duplicates(ids) => CliError::new(
            exit::USAGE,
            "duplicate_segment",
            lang.tr(
                "La même ligne est donnée plusieurs fois. Rien n'a été écrit.",
                "The same line is given several times. Nothing was written.",
            ),
        )
        .hint(ids.join("\n"))
        .details(json!({ "ids": ids })),
        EditRefusal::Unknown(ids) => CliError::new(
            exit::USAGE,
            "unknown_segment",
            lang.tr(
                "Des lignes ne sont pas dans ce projet. Rien n'a été écrit.",
                "Some lines are not in this project. Nothing was written.",
            ),
        )
        .hint(ids.join("\n"))
        .details(json!({ "ids": ids })),
        EditRefusal::Pending(ids) => CliError::new(
            exit::BUSY,
            "segment_pending_in_run",
            lang.tr(
                "Une opération est en cours et ces lignes attendent encore leur traduction : \
                 elle les écraserait. Rien n'a été écrit.",
                "An operation is running and these lines still wait for their translation: it \
                 would overwrite them. Nothing was written.",
            ),
        )
        .hint(ids.join("\n"))
        .details(json!({ "ids": ids })),
        EditRefusal::Exporting => CliError::new(
            exit::BUSY,
            EXPORT_RUNNING,
            lang.tr(
                "Un export de ce jeu est en cours, ici ou ailleurs. Rien n'a été écrit : \
                 enregistre après sa fin.",
                "An export of this game is running, here or elsewhere. Nothing was written: save \
                 after its end.",
            ),
        ),
        EditRefusal::Changed { id, target } => CliError::new(
            exit::BUSY,
            "segment_changed",
            lang.tr(
                "Cette ligne a changé entre-temps, ici ou ailleurs. Rien n'a été écrit.",
                "This line has changed in the meantime, here or elsewhere. Nothing was written.",
            ),
        )
        .details(json!({ "id": id, "target": target })),
        EditRefusal::Failed(message) => context.engine_error(message),
    }
}
