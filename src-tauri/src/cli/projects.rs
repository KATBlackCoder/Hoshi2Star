//! `list`, `open`, `status`, and the choice of a project by id or name.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;

use serde_json::{json, Value};

use crate::cli::args::OpenArgs;
use crate::cli::output::{exit, CliError, CommandResult, Lang, Mark, Outcome};
use crate::cli::{options, signals, Context};
use crate::commands::project::{check_reopen, open_project_strict, OpenRefusal};
use crate::commands::wolf_unpack::{unpack_wolf_game_core, WOLF_UNPACK_BUSY};
use crate::core::project_lock::ProjectLock;
use crate::core::projects::{fetch_project_stats, list_projects_core};
use crate::core::run_status::{self, RunState};
use crate::domain::types::{Project, ProjectStats};
use crate::engines::detector::DetectionError;
use crate::engines::wolf::sources::packed_error;
use crate::state::AppState;

pub fn engine_name(engine: &str) -> &str {
    match engine {
        "mv_mz" => "RPG Maker MV/MZ",
        "wolf" => "Wolf RPG",
        "vx_ace" => "RPG Maker VX Ace",
        other => other,
    }
}

fn percent(stats: &ProjectStats) -> i64 {
    // A game without text is complete.
    ((stats.total_segments - stats.untranslated_count) * 100)
        .checked_div(stats.total_segments)
        .unwrap_or(100)
}

fn short_id(project: &Project) -> &str {
    project.id.get(..8).unwrap_or(&project.id)
}

pub fn project_title(project: &Project) -> String {
    format!(
        "{} · {} · {} → {}",
        project.name,
        engine_name(&project.engine),
        project.source_lang,
        project.target_lang
    )
}

/// The titles of a list of projects, each one different (WB-D14).
pub fn titles(projects: &[Project]) -> Vec<String> {
    let names = projects.iter().map(project_title);
    names
        .zip(folder_marks(projects))
        .map(|(title, mark)| title + &mark)
        .collect()
}

/// What tells apart the projects with the same title: the name of their folder,
/// with as many parents as it takes. Empty for the others.
fn folder_marks(projects: &[Project]) -> Vec<String> {
    let end = |project: &Project, parts: usize| -> String {
        let all: Vec<_> = Path::new(&project.game_path).components().collect();
        let end = all[all.len().saturating_sub(parts)..].iter();
        end.collect::<PathBuf>().display().to_string()
    };
    let mark = |project: &Project| {
        let title = project_title(project);
        let same: Vec<&Project> = projects
            .iter()
            .filter(|other| other.id != project.id && project_title(other) == title)
            .collect();
        if same.is_empty() {
            return String::new();
        }
        let longest = Path::new(&project.game_path).components().count();
        let parts = (1..longest)
            .find(|parts| {
                let mine = end(project, *parts);
                same.iter().all(|other| end(other, *parts) != mine)
            })
            .unwrap_or(longest);
        format!(" · {}", end(project, parts))
    };
    projects.iter().map(mark).collect()
}

/// Whether the game folder is no longer there. A disk that is not mounted
/// looks the same.
pub fn is_missing(project: &Project) -> bool {
    !Path::new(&project.game_path).is_dir()
}

pub fn missing_mark(lang: Lang) -> String {
    lang.tr("dossier introuvable", "folder not found")
}

/// The project a user means: its id, the start of its id, or its name.
pub async fn find(context: &Context, state: &AppState, asked: &str) -> Result<Project, CliError> {
    let lang = context.lang();
    let asked = asked.trim();
    let projects = list_projects_core(state)
        .await
        .map_err(|error| context.engine_error(error))?;
    let name = asked.to_lowercase();
    let mut matches: Vec<Project> = Vec::new();
    for project in projects {
        if project.id == asked {
            return Ok(project);
        }
        let by_id = !asked.is_empty() && project.id.starts_with(&name);
        if by_id || project.name.to_lowercase() == name {
            matches.push(project);
        }
    }
    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => Err(CliError::new(
            exit::USAGE,
            "project_not_found",
            lang.tr(
                "Aucun projet ne porte cet identifiant ni ce nom.",
                "No project has this id or this name.",
            ),
        )
        .hint(lang.tr(
            "La commande « list » les montre, « open <dossier> » en crée un.",
            "The command \"list\" shows them, \"open <folder>\" creates one.",
        ))),
        count => {
            let lines: Vec<String> = matches
                .iter()
                .map(|project| format!("{}  {}", short_id(project), project.game_path))
                .collect();
            Err(CliError::new(
                exit::USAGE,
                "ambiguous_project",
                lang.tr(
                    format!("{count} projets correspondent. Utilise l'identifiant :"),
                    format!("{count} projects match. Use the id:"),
                ),
            )
            .hint(lines.join("\n"))
            .details(json!({ "matches": matches })))
        }
    }
}

pub async fn list(context: &Context) -> CommandResult {
    let lang = context.lang();
    let state = context.state().await?;
    let projects = list_projects_core(&state)
        .await
        .map_err(|error| context.engine_error(error))?;
    let mut rows = Vec::new();
    let mut entries = Vec::new();
    for (project, mark) in projects.iter().zip(folder_marks(&projects)) {
        let stats = stats(context, &state, &project.id).await?;
        let missing = is_missing(project);
        rows.push(vec![
            short_id(project).to_string(),
            if missing {
                format!("{}{mark} ({})", project.name, missing_mark(lang))
            } else {
                format!("{}{mark}", project.name)
            },
            engine_name(&project.engine).to_string(),
            format!("{} → {}", project.source_lang, project.target_lang),
            format!("{} %", percent(&stats)),
            lang.number(stats.total_segments),
        ]);
        let mut entry = json!(project);
        entry["stats"] = json!(stats);
        entry["folderMissing"] = json!(missing);
        entries.push(entry);
    }
    let outcome = Outcome::new(json!({ "projects": entries }));
    if projects.is_empty() {
        return Ok(outcome
            .line(Mark::Plain, lang.tr("Aucun projet.", "No project."))
            .next(lang.tr("open <dossier du jeu>", "open <game folder>")));
    }
    let headers = match lang {
        Lang::Fr => ["Id", "Nom", "Moteur", "Langues", "Traduit", "Lignes"],
        Lang::En => ["Id", "Name", "Engine", "Languages", "Done", "Lines"],
    };
    Ok(outcome
        .title(lang.tr("Projets", "Projects"))
        .table(headers.map(str::to_string).to_vec(), rows)
        .next(lang.tr("status <projet>", "status <project>")))
}

pub async fn stats(
    context: &Context,
    state: &AppState,
    project_id: &str,
) -> Result<ProjectStats, CliError> {
    fetch_project_stats(&state.db, project_id)
        .await
        .map_err(|error| context.engine_error(error))
}

/// The bar of a project, then its counts.
pub fn progress(lang: Lang, outcome: Outcome, stats: &ProjectStats) -> Outcome {
    outcome.progress(lang.tr("Traduction", "Translation"), percent(stats))
}

pub fn stats_fields(lang: Lang, stats: &ProjectStats) -> Vec<(String, String)> {
    let number = |value| lang.number(value);
    vec![
        (
            lang.tr("Lignes", "Lines"),
            lang.tr(
                format!(
                    "{} dans {} fichiers",
                    number(stats.total_segments),
                    number(stats.file_count)
                ),
                format!(
                    "{} in {} files",
                    number(stats.total_segments),
                    number(stats.file_count)
                ),
            ),
        ),
        (
            lang.tr("Traduites", "Translated"),
            format!(
                "{} ({} %)",
                number(stats.translated_count + stats.reviewed_count),
                percent(stats)
            ),
        ),
        (
            lang.tr("À revoir", "To review"),
            number(stats.needs_review_count),
        ),
        (
            lang.tr("Non traduites", "Not translated"),
            number(stats.untranslated_count),
        ),
    ]
}

pub async fn status(context: &Context, asked: &str) -> CommandResult {
    let lang = context.lang();
    let state = context.state().await?;
    let project = find(context, &state, asked).await?;
    let stats = stats(context, &state, &project.id).await?;
    let active = ProjectLock::is_busy(&state.data_dir, &project.id);
    let last = run_status::read(&state.data_dir, &project.id);
    let running = last
        .as_ref()
        .filter(|run| matches!(run.state, RunState::Running | RunState::Cooling));

    let mut fields = vec![
        (lang.tr("Identifiant", "Id"), project.id.clone()),
        (lang.tr("Dossier", "Folder"), project.game_path.clone()),
    ];
    fields.extend(stats_fields(lang, &stats));
    let run_text = match (active, running) {
        (true, Some(run)) => {
            let progress = format!(
                "{} / {}, {}",
                lang.number(run.done as i64),
                lang.number(run.total as i64),
                run.model
            );
            lang.tr(
                format!("traduction en cours, {progress}"),
                format!("translating, {progress}"),
            )
        }
        (true, None) => lang.tr("une opération est en cours", "an operation is running"),
        (false, Some(_)) => lang.tr(
            "interrompue ; la relancer reprend le reste",
            "interrupted; running it again does the rest",
        ),
        (false, None) => lang.tr("rien en cours", "nothing running"),
    };
    fields.push((lang.tr("Activité", "Activity"), run_text));

    let mut last_json = json!(last);
    if !active && running.is_some() {
        // The program stopped without a word: crash, kill, power cut.
        last_json["state"] = json!("interrupted");
    }
    let id = short_id(&project).to_string();
    let missing = is_missing(&project);
    // Reading them scans the game: not while something works on it.
    let available = if active || missing {
        None
    } else {
        Some(options::available(&state, &project).await)
    };
    let mut outcome = Outcome::new(json!({
        "project": project,
        "stats": stats,
        "folderMissing": missing,
        "options": available.as_ref().map(options::Available::json),
        "run": { "active": active, "last": last_json },
    }))
    .title(project_title(&project));
    outcome = progress(lang, outcome, &stats).fields(fields);
    if let Some(available) = &available {
        available.report(lang, &id, &mut outcome);
    }
    if missing {
        outcome.warn(
            "game_folder_missing",
            lang.tr(
                "Dossier du jeu introuvable : l'export est impossible. Remets-le à sa place, ou \
                 branche son disque. Les traductions sont gardées.",
                "Game folder not found: the export is impossible. Put it back, or connect its \
                 disk. The translations are kept.",
            ),
        );
    }
    Ok(if active || missing {
        outcome
    } else if stats.resumable_count > 0 {
        outcome.next(format!("translate {id}"))
    } else {
        outcome
            .next(format!("qa {id}"))
            .next(format!("export {id}"))
    })
}

pub async fn open(context: &Context, args: OpenArgs) -> CommandResult {
    let lang = context.lang();
    let folder = args.folder.canonicalize().ok().filter(|path| path.is_dir());
    let Some(folder) = folder else {
        return Err(CliError::new(
            exit::USAGE,
            "folder_not_found",
            lang.tr(
                format!("Dossier introuvable : {}", args.folder.display()),
                format!("Folder not found: {}", args.folder.display()),
            ),
        ));
    };
    let Some(path) = folder.to_str() else {
        return Err(CliError::new(
            exit::ERROR,
            "folder_not_utf8",
            lang.tr(
                "Le chemin du dossier contient des caractères illisibles.",
                "The folder path holds unreadable characters.",
            ),
        ));
    };
    let settings = context.settings()?;
    let state = context.state().await?;

    // Before the archives of the game are touched.
    check_reopen(&state, path, args.from.as_deref(), args.to.as_deref())
        .await
        .map_err(|refusal| open_error(context, refusal, &folder))?;
    let unpacked = if args.unpack && packed_error(&folder).is_some() {
        unpack(context, &state, path).await?
    } else {
        Value::Null
    };

    let opened = open_project_strict(
        &state,
        path,
        args.from,
        args.to,
        (settings.default_source_lang, settings.default_target_lang),
    )
    .await
    .map_err(|refusal| open_error(context, refusal, &folder))?;
    let project = opened.project;
    let stats = stats(context, &state, &project.id).await?;

    let message = if opened.was_restored {
        lang.tr("Projet déjà connu, rouvert.", "Known project, open again.")
    } else {
        lang.tr("Projet créé.", "Project created.")
    };
    let mut fields = vec![(lang.tr("Identifiant", "Id"), project.id.clone())];
    fields.extend(stats_fields(lang, &stats));
    let id = short_id(&project).to_string();
    let available = options::available(&state, &project).await;
    let mut outcome = Outcome::new(json!({
        "project": project,
        "options": available.json(),
        "wasRestored": opened.was_restored,
        "stats": stats,
        "unpacked": unpacked,
    }))
    .title(project_title(&project))
    .line(Mark::Ok, message)
    .fields(fields);
    available.report(lang, &id, &mut outcome);
    if stats.total_segments > 0 {
        outcome = outcome.next(format!("glossary scan {id}"));
    }
    Ok(outcome.next(format!("translate {id} --limit 20")))
}

fn open_error(context: &Context, refusal: OpenRefusal, folder: &Path) -> CliError {
    let program = &context.ui.program;
    let lang = context.lang();
    match refusal {
        OpenRefusal::InvalidLanguage => CliError::new(
            exit::USAGE,
            "invalid_language",
            lang.tr(
                "Code de langue refusé. Exemples : ja, en, fr, zh, pt-br.",
                "Invalid language code. Examples: ja, en, fr, zh, pt-br.",
            ),
        ),
        OpenRefusal::LanguageMismatch(project) => {
            let pair = format!("{} → {}", project.source_lang, project.target_lang);
            CliError::new(
                exit::USAGE,
                "project_language_mismatch",
                lang.tr(
                    format!("Ce jeu a déjà un projet, avec d'autres langues : {pair}."),
                    format!("This game already has a project, with other languages: {pair}."),
                ),
            )
            .hint(lang.tr(
                "Relance sans --from ni --to pour le rouvrir. Pour d'autres langues, ouvre une \
                 copie du jeu sans son fichier .hoshi2star.json.",
                "Run it again without --from and --to to open it. For other languages, open a \
                 copy of the game without its .hoshi2star.json file.",
            ))
            .details(json!({ "project": project }))
        }
        OpenRefusal::CopiedGame(project) => CliError::new(
            exit::ERROR,
            "copied_game",
            lang.tr(
                format!(
                    "Ce dossier porte le projet d'un autre dossier : {}",
                    project.game_path
                ),
                format!(
                    "This folder carries the project of another folder: {}",
                    project.game_path
                ),
            ),
        )
        .hint(lang.tr(
            "L'export irait dans cet autre dossier. Si c'est une copie, supprime son fichier \
             .hoshi2star.json : un nouveau projet sera créé. Si le jeu a été déplacé, remets-le \
             à sa place.",
            "The export would go to that other folder. If this is a copy, delete its \
             .hoshi2star.json file: a new project will be created. If the game was moved, put it \
             back.",
        ))
        .details(json!({ "gamePath": project.game_path, "projectId": project.id })),
        OpenRefusal::Failed(message) if message.starts_with("wolf_packed") => CliError::new(
            exit::ERROR,
            "wolf_packed",
            lang.tr(
                "Ce jeu Wolf RPG est encore empaqueté : ses textes sont dans des archives.",
                "This Wolf RPG game is still packed: its texts are in archives.",
            ),
        )
        .hint(lang.tr(
            format!(
                "Fais d'abord une copie du jeu, puis : {program} open \"{}\" --unpack\n\
                 Les archives de texte sont extraites, puis déplacées dans Hoshi2Star-archives/.",
                folder.display()
            ),
            format!(
                "Make a copy of the game first, then: {program} open \"{}\" --unpack\n\
                 The text archives are extracted, then moved to Hoshi2Star-archives/.",
                folder.display()
            ),
        )),
        OpenRefusal::Failed(message) if message == DetectionError::UnknownEngine.to_string() => {
            CliError::new(
                exit::ERROR,
                "unknown_engine",
                lang.tr(
                    "Aucun moteur reconnu dans ce dossier : RPG Maker MV/MZ et Wolf RPG sont \
                     pris en charge.",
                    "No known engine in this folder: RPG Maker MV/MZ and Wolf RPG are supported.",
                ),
            )
            .hint(lang.tr(
                "Donne le dossier qui contient le programme du jeu.",
                "Give the folder that holds the program of the game.",
            ))
        }
        OpenRefusal::Failed(message) => context.engine_error(message),
    }
}

async fn unpack(context: &Context, state: &AppState, path: &str) -> Result<Value, CliError> {
    let lang = context.lang();
    let cancel = Arc::clone(&state.wolf_unpack_cancel);
    let ui = context.ui.clone();
    let _listening = signals::listen(move || {
        cancel.store(true, Ordering::SeqCst);
        ui.notice(&ui.lang.tr("Arrêt demandé…", "Stopping…"));
    })
    .map_err(|error| context.engine_error(error))?;
    let ui = context.ui.clone();
    ui.notice(&lang.tr("Déchiffrement du jeu…", "Decrypting the game…"));
    let announced = std::sync::Mutex::new(String::new());
    let report = unpack_wolf_game_core(state, path.to_string(), move |progress| {
        // One line per archive: they hold thousands of files.
        let mut announced = announced
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *announced != progress.archive {
            announced.clone_from(&progress.archive);
            ui.notice(&format!("  {}", progress.archive));
        }
    })
    .await
    .map_err(|error| {
        if error.starts_with(WOLF_UNPACK_BUSY) {
            CliError::new(
                exit::BUSY,
                WOLF_UNPACK_BUSY,
                lang.tr(
                    "Un autre jeu Wolf RPG est en cours de déchiffrement.",
                    "Another Wolf RPG game is being decrypted.",
                ),
            )
        } else if error.starts_with("wolf_unpack_cancelled") {
            CliError::new(
                exit::INTERRUPTED,
                "interrupted",
                lang.tr(
                    "Déchiffrement arrêté : aucune archive n'a été déplacée.",
                    "Decryption stopped: no archive was moved.",
                ),
            )
        } else {
            CliError::new(exit::ERROR, "wolf_unpack_failed", error)
        }
    })?;
    Ok(json!(report))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(id: &str, name: &str, path: &str) -> Project {
        let text = str::to_string;
        Project {
            id: text(id),
            name: text(name),
            engine: text("mv_mz"),
            game_path: text(path),
            source_lang: text("ja"),
            target_lang: text("fr"),
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn projects_with_the_same_title_show_their_folder() {
        let titles = titles(&[
            project("a", "Rin", "/jeux/petit-jeu"),
            project("b", "Rin", "/jeux/petit-jeu-2"),
            project("c", "Autre", "/jeux/petit-jeu"),
            project("d", "Web", "/un/www"),
            project("e", "Web", "/deux/www"),
        ]);
        let ends = |index: usize, end: &str| {
            let title: &str = &titles[index];
            assert!(title.ends_with(end), "{title}");
        };
        ends(0, "ja → fr · petit-jeu");
        ends(1, "ja → fr · petit-jeu-2");
        ends(2, "ja → fr");
        ends(3, "ja → fr · un/www");
        ends(4, "ja → fr · deux/www");
    }
}
