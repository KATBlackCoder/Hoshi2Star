//! `qa` and `export`.

use std::path::Path;

use serde_json::{json, Value};

use crate::cli::entries::Entry;
use crate::cli::output::{exit, CliError, CommandResult, Lang, Mark, Outcome};
use crate::cli::{projects, reasons, Context};
use crate::commands::export::{
    export_complete_project_core, zip_content, ExportError, ExportPreflight, MISPLACED_FILE,
    RELEASE_ZIP_NAME,
};
use crate::commands::text_fit::get_text_fit_core;
use crate::core::qa::QaError;
use crate::core::report::preview_project;
use crate::domain::types::Project;
use crate::state::AppState;

/// Lines detailed by `qa`: the first ones, critical errors first.
const QA_DETAILS: usize = 50;

pub fn qa_errors(errors: &[QaError], lang: Lang) -> Vec<Value> {
    errors
        .iter()
        .map(|error| {
            json!({
                "type": error.type_key(),
                "critical": error.is_critical(),
                "message": error.label(lang.code()),
            })
        })
        .collect()
}

pub fn is_critical(errors: &[QaError]) -> bool {
    errors.iter().any(QaError::is_critical)
}

pub async fn qa(context: &Context, asked: &str) -> CommandResult {
    let lang = context.lang();
    let state = context.state().await?;
    let project = projects::find(context, &state, asked).await?;
    let stats = projects::stats(context, &state, &project.id).await?;
    let (report, mut details) = preview_project(&state.db, &project.id)
        .await
        .map_err(|error| context.engine_error(error))?;
    details.sort_by_key(|detail| !is_critical(&detail.errors));
    let total = details.len();
    details.truncate(QA_DETAILS);

    let segments: Vec<Value> = details
        .iter()
        .map(|detail| {
            json!({
                "id": detail.segment_id,
                "file": detail.file_name,
                "number": detail.segment_number,
                "source": detail.source_text,
                "target": detail.target_text,
                "score": detail.qa_score,
                "critical": is_critical(&detail.errors),
                "errors": qa_errors(&detail.errors, lang),
            })
        })
        .collect();
    let mut errors: Vec<(&String, &usize)> = report.lines_by_type.iter().collect();
    errors.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));

    let number = |value| lang.number(value);
    let mut outcome = Outcome::new(json!({
        "projectId": project.id,
        "report": report,
        "linesByType": report.lines_by_type,
        "untranslatedCount": stats.untranslated_count,
        "segments": segments,
        "segmentsTotal": total,
        "truncated": total > segments.len(),
    }))
    .title(projects::project_title(&project))
    .fields(vec![
        (
            lang.tr("Contrôlées", "Checked"),
            number(report.total_segments),
        ),
        (
            lang.tr("Sans erreur", "Without error"),
            number(report.ok_count),
        ),
        (
            lang.tr("Critiques", "Critical"),
            number(report.critical_count),
        ),
        (
            lang.tr("Non traduites", "Not translated"),
            number(stats.untranslated_count),
        ),
    ]);
    if !errors.is_empty() {
        let rows = errors
            .iter()
            .map(|(kind, count)| {
                let kind = context.told(reasons::kind(lang, kind), kind.to_string());
                vec![kind, number(**count as i64)]
            })
            .collect();
        outcome = outcome.table(
            vec![lang.tr("Erreur", "Error"), lang.tr("Lignes", "Lines")],
            rows,
        );
    }
    let id = project.id.get(..8).unwrap_or(&project.id);
    let ready = report.critical_count == 0 && stats.untranslated_count == 0;
    Ok(if ready {
        outcome
            .line(
                Mark::Ok,
                lang.tr(
                    "Le projet peut être exporté.",
                    "The project can be exported.",
                ),
            )
            .next(format!("export {id}"))
    } else {
        let mut outcome = outcome.line(
            Mark::Fail,
            lang.tr(
                "L'export sera refusé : tout doit être traduit, sans erreur critique.",
                "The export will be refused: everything must be translated, without critical \
                 error.",
            ),
        );
        if stats.resumable_count > 0 {
            outcome = outcome.next(format!("translate {id}"));
        }
        if report.critical_count > 0 {
            outcome = outcome.next(format!("segments {id} --critical"));
        }
        outcome
    })
}

pub async fn export(context: &Context, asked: &str) -> CommandResult {
    let state = context.state().await?;
    let project = projects::find(context, &state, asked).await?;
    export_project(context, &state, &project).await
}

/// The export of the commands, the menu and the page.
pub async fn export_project(
    context: &Context,
    state: &AppState,
    project: &Project,
) -> CommandResult {
    let lang = context.lang();
    let id = project.id.get(..8).unwrap_or(&project.id).to_string();
    let before = zip_content(&Path::new(&project.game_path).join(RELEASE_ZIP_NAME));
    let export = export_complete_project_core(state, &project.id)
        .await
        .map_err(|error| export_error(context, error, &id))?;
    let unchanged = before.is_some() && before == zip_content(Path::new(&export.zip_path));
    let mut outcome = Outcome::new(json!({
        "projectId": project.id,
        "zipPath": export.zip_path,
        "unchanged": unchanged,
        "preflight": export.preflight,
    }));
    // The menu says it at the end, after the warnings.
    if !context.in_menu {
        outcome = outcome
            .title(projects::project_title(project))
            .line(Mark::Ok, lang.tr("Jeu exporté.", "Game exported."))
            .fields(vec![("Zip".to_string(), export.zip_path)]);
        if unchanged {
            outcome = outcome.line(
                Mark::Plain,
                lang.tr(
                    "Contenu identique au zip précédent : rien n'a changé depuis.",
                    "Same content as the previous zip: nothing has changed since.",
                ),
            );
        }
        outcome = outcome.line(
            Mark::Plain,
            lang.tr(
                "Extrais ce zip par-dessus une copie du jeu pour l'essayer.",
                "Extract this zip over a copy of the game to try it.",
            ),
        );
    }
    warn_about_export(context, state, &project.id, &export.preflight, &mut outcome).await;
    Ok(outcome)
}

async fn warn_about_export(
    context: &Context,
    state: &AppState,
    project_id: &str,
    preflight: &ExportPreflight,
    outcome: &mut Outcome,
) {
    let lang = context.lang();
    if let Some(locale) = &preflight.locale {
        outcome.warn(
            "game_locale_unchanged",
            lang.tr(
                format!(
                    "Le réglage de langue du jeu reste « {} » au lieu de « {} ». L'export de \
                     l'app propose de le changer.",
                    locale.current, locale.target
                ),
                format!(
                    "The language setting of the game stays \"{}\" instead of \"{}\". The \
                     export of the app offers to change it.",
                    locale.current, locale.target
                ),
            ),
        );
    }
    if let Some(wolf) = &preflight.wolf {
        if wolf.accented_texts > 0 {
            let count = lang.number(wolf.accented_texts as i64);
            if wolf.shift_jis {
                outcome.warn(
                    "accents_removed",
                    lang.tr(
                        format!("Ce jeu ne connaît pas les accents : {count} textes les perdent."),
                        format!("This game does not know accents: {count} texts lose them."),
                    ),
                );
            } else {
                outcome.warn(
                    "accents_may_be_missing",
                    lang.tr(
                        format!("{count} textes ont des accents : vérifie que la police du jeu les affiche."),
                        format!("{count} texts have accents: check that the font of the game shows them."),
                    ),
                );
            }
        }
        if let Some(warning) = &wolf.path_warning {
            outcome.warn("game_path", warning.clone());
        }
    }
    // Only information: never a reason to hide a finished export.
    if let Ok(fit) = get_text_fit_core(state, project_id.to_string()).await {
        if fit.supported && !fit.settings.enabled() {
            outcome.warn(
                "text_fit_disabled",
                lang.tr(
                    "L'ajustement du texte aux fenêtres est disponible mais désactivé : des \
                     lignes longues peuvent dépasser.",
                    "Fitting the text to the windows is available but off: long lines may \
                     overflow.",
                ),
            );
            let id = project_id.get(..8).unwrap_or(project_id);
            outcome.next.push(format!("options {id} --text-fit on"));
        }
    }
}

/// `Export refusé : 1 ligne a une erreur critique.`
fn refused_lines(lang: Lang, count: i64, fr: (&str, &str), en: (&str, &str)) -> String {
    let lines = lang.count(usize::try_from(count).unwrap_or_default(), fr, en);
    lang.tr(
        format!("Export refusé : {lines}."),
        format!("Export refused: {lines}."),
    )
}

fn export_error(context: &Context, error: ExportError, id: &str) -> CliError {
    let lang = context.lang();
    let program = &context.ui.program;
    let refused = |code, message: String| CliError::new(exit::EXPORT_REFUSED, code, message);
    match error {
        ExportError::Untranslated(count) => refused(
            "export_untranslated",
            refused_lines(
                lang,
                count,
                ("ligne n'est pas traduite", "lignes ne sont pas traduites"),
                ("line is not translated", "lines are not translated"),
            ),
        )
        .hint(context.told(
            lang.tr(
                format!(
                    "Choisis {}. Pour les écrire toi-même : {}.",
                    Entry::Everything.named(lang),
                    Entry::Review.named(lang)
                ),
                format!(
                    "Choose {}. To write them yourself: {}.",
                    Entry::Everything.named(lang),
                    Entry::Review.named(lang)
                ),
            ),
            lang.tr(
                format!("Traduis le reste : {program} translate {id}"),
                format!("Translate the rest: {program} translate {id}"),
            ),
        ))
        .details(json!({ "untranslatedCount": count })),
        ExportError::CriticalQa(count) => refused(
            "export_critical_qa",
            refused_lines(
                lang,
                count,
                (
                    "ligne a une erreur critique",
                    "lignes ont une erreur critique",
                ),
                ("line has a critical error", "lines have a critical error"),
            ),
        )
        .hint(context.told(
            lang.tr(
                format!("Choisis {}.", Entry::Review.named(lang)),
                format!("Choose {}.", Entry::Review.named(lang)),
            ),
            lang.tr(
                format!("Vois-les : {program} segments {id} --critical"),
                format!("See them: {program} segments {id} --critical"),
            ),
        ))
        .details(json!({ "criticalCount": count })),
        ExportError::Integrity(message) => refused("export_integrity", message),
        ExportError::Misplaced(message) => {
            let file = message.strip_prefix(MISPLACED_FILE).unwrap_or(&message);
            refused(
                "export_misplaced_file",
                lang.tr(
                    format!("Export refusé : ce fichier n'est pas dans le dossier du jeu : {file}"),
                    format!("Export refused: this file is not in the game folder: {file}"),
                ),
            )
        }
        ExportError::Lock(error) => context.engine_error(error),
        ExportError::Failed(message) => context.engine_error(message),
    }
}
