//! `glossary`: the names and words the model must translate the same way
//! everywhere (CL-D7). A term acts as soon as it has a translation.

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use crate::cli::args::{GlossaryAction, GlossaryListArgs, ModelArgs, ProjectArg, TermArgs};
use crate::cli::entries::Entry;
use crate::cli::output::{exit, CliError, CommandResult, Lang, Mark, Outcome};
use crate::cli::progress::Meter;
use crate::cli::web::link::Link;
use crate::cli::{projects, server, signals, Context};
use crate::commands::terminology::{
    scan_terminology_core, terminology_provider, translate_terminology_core,
    TranslateTerminologyCommandInput, TranslateTermsError,
};
use crate::core::terminology::names::{self, Name};
use crate::core::terminology::renamed::{outdated_lines, Outdated};
use crate::core::terminology::repository;
use crate::core::terminology::save::{save_term_core, TermChange};
use crate::core::terminology::scanner::{ScanEvent, ScanEventSink, ScanStatus};
use crate::core::terminology::translator::{terms_per_request, OnGatewayTimeout};
use crate::core::terminology::types::{
    Enforcement, EntryStatus, TerminologyEntryView, TerminologyQuery, TranslationScope,
};
use crate::core::terminology::TerminologyError;
use crate::domain::types::Project;
use crate::llm::provider::LlmProvider;
use crate::state::AppState;

/// Time between two progress lines.
const LINE_INTERVAL: Duration = Duration::from_secs(5);
/// Pairs of names that contradict each other, in one message.
const CONTRADICTIONS_SHOWN: usize = 5;

pub async fn glossary(context: &Context, action: GlossaryAction) -> CommandResult {
    match action {
        GlossaryAction::Scan(project) => scan(context, &project).await,
        GlossaryAction::List(args) => list(context, args).await,
        GlossaryAction::Add {
            project,
            source,
            target,
            options,
        } => {
            let (state, project) = opened(context, &project).await?;
            let change = change(options, Some(target));
            save(context, &state, &project, &source, change).await
        }
        GlossaryAction::Edit {
            project,
            source,
            target,
            options,
        } => edit(context, &project, &source, change(options, target)).await,
        GlossaryAction::Archive { project, sources } => archive(context, &project, &sources).await,
        GlossaryAction::Translate {
            project,
            model,
            all,
        } => translate(context, &project, &model, all).await,
    }
}

async fn opened(context: &Context, asked: &ProjectArg) -> Result<(AppState, Project), CliError> {
    let state = context.state().await?;
    let project = projects::find(context, &state, &asked.project).await?;
    Ok((state, project))
}

fn short(project: &Project) -> &str {
    project.id.get(..8).unwrap_or(&project.id)
}

fn change(options: TermArgs, target: Option<String>) -> TermChange {
    TermChange {
        target,
        semantic_type: options.semantic_type,
        enforcement: options
            .enforcement
            .and_then(|enforcement| enforcement.parse::<Enforcement>().ok()),
        global: options.global,
    }
}

pub fn term_error(context: &Context, error: TerminologyError) -> CliError {
    match error {
        TerminologyError::InvalidInput(message) => CliError::new(
            exit::USAGE,
            "invalid_term",
            context.lang().tr(
                format!("Terme refusé : {message}"),
                format!("Term refused: {message}"),
            ),
        ),
        other => context.engine_error(other),
    }
}

/// The active terms a query finds.
pub async fn all_terms(
    context: &Context,
    state: &AppState,
    query: TerminologyQuery,
) -> Result<Vec<TerminologyEntryView>, CliError> {
    repository::list_all(&state.db, &query)
        .await
        .map_err(|error| term_error(context, error))
}

/// The terms of a project that are in service.
pub fn query(project: &Project) -> TerminologyQuery {
    TerminologyQuery {
        source_language: project.source_lang.clone(),
        target_language: project.target_lang.clone(),
        project_id: Some(project.id.clone()),
        status: Some(EntryStatus::Active),
        ..TerminologyQuery::default()
    }
}

pub fn term_json(term: &TerminologyEntryView) -> Value {
    let translation = term.translation.as_ref();
    json!({
        "id": term.id,
        "source": term.canonical_text,
        "target": translation.map(|translation| &translation.target_text),
        "type": term.semantic_type,
        "partOfSpeech": term.part_of_speech,
        "count": term.occurrence_count,
        "lines": term.line_count,
        "enforcement": translation.map(|translation| translation.enforcement),
        "global": translation.is_some_and(|translation| translation.project_id.is_none()),
        "examples": term
            .contexts
            .iter()
            .map(|context| &context.source_text)
            .collect::<Vec<_>>(),
    })
}

/// The short list of a project: what is shown, translated and counted.
pub fn names_of(project: &Project) -> TerminologyQuery {
    TerminologyQuery {
        names_only: true,
        ..query(project)
    }
}

/// Names that contradict each other, one inside the other.
pub fn contradictions_json(terms: &[TerminologyEntryView]) -> Vec<Value> {
    names::contradictions(terms)
        .into_iter()
        .map(|found| {
            json!({
                "name": term_json(found.name),
                "inside": term_json(found.inside),
            })
        })
        .collect()
}

/// Said to whoever runs the commands: the menu asks about it instead.
fn warn_of_contradictions(outcome: &mut Outcome, lang: Lang, found: &[Value]) {
    if found.is_empty() {
        return;
    }
    let text = |term: &Value| {
        let field = |name: &str| term[name].as_str().unwrap_or_default().to_string();
        format!("{} → {}", field("source"), field("target"))
    };
    let mut pairs: Vec<String> = found
        .iter()
        .take(CONTRADICTIONS_SHOWN)
        .map(|pair| format!("{} / {}", text(&pair["inside"]), text(&pair["name"])))
        .collect();
    if found.len() > pairs.len() {
        pairs.push("…".into());
    }
    let pairs = pairs.join(" ; ");
    outcome.warn(
        "names_contradict",
        lang.tr(
            format!("Des noms se contredisent : {pairs}. À corriger avec glossary edit, ou à laisser."),
            format!("Names contradict each other: {pairs}. Correct them with glossary edit, or leave them."),
        ),
    );
}

async fn scan(context: &Context, asked: &ProjectArg) -> CommandResult {
    let lang = context.lang();
    let (state, project) = opened(context, asked).await?;
    let meter = Arc::new(Meter::new(
        &context.ui,
        &lang.tr("Lecture", "Reading"),
        LINE_INTERVAL,
    ));
    let sink: ScanEventSink = {
        let meter = Arc::clone(&meter);
        Arc::new(move |event| {
            let ScanEvent::Progress(progress) = event else {
                return;
            };
            let (done, total) = (progress.processed, progress.total);
            let line = || {
                let (done, total) = (lang.number(done), lang.number(total));
                lang.tr(
                    format!("  {done} / {total} lignes lues"),
                    format!("  {done} / {total} lines read"),
                )
            };
            meter.show(done as usize, total as usize, line, line);
        })
    };
    let stop = signals::listen(|| {}).map_err(|error| context.engine_error(error))?;
    let status = {
        let work = scan_terminology_core(&state, &project.id, Some(sink));
        tokio::pin!(work);
        loop {
            tokio::select! {
                status = &mut work => break status,
                () = tokio::time::sleep(Duration::from_millis(250)) => {
                    if stop.stop_requested() {
                        if let Some(scan) = state.terminology.active_scan_id(&project.id).await {
                            state.terminology.cancel_scan(&scan).await;
                        }
                    }
                }
            }
        }
    }
    .map_err(|error| match error {
        TranslateTermsError::Terminology(TerminologyError::InvalidInput(message)) => {
            CliError::new(exit::ERROR, "scan_unsupported", message)
        }
        other => context.engine_error(other),
    });
    meter.clear();
    let status = status?;

    let everything = all_terms(context, &state, query(&project)).await?;
    let names = all_terms(context, &state, names_of(&project)).await?;
    let left = names
        .iter()
        .filter(|term| term.translation.is_none())
        .count();
    let number = |count: usize| lang.number(count as i64);
    let mut outcome = Outcome::new(json!({
        "projectId": project.id,
        "status": status,
        "terms": everything.len(),
        "names": names.len(),
        "untranslatedNames": left,
    }))
    .title(projects::project_title(&project));
    if status == ScanStatus::Cancelled {
        outcome.exit = exit::INTERRUPTED;
        outcome.warn(
            "interrupted",
            lang.tr(
                "Arrêté avant la fin. Relancer reprend le reste.",
                "Stopped before the end. Running it again does the rest.",
            ),
        );
        return Ok(outcome.next(format!("glossary scan {}", short(&project))));
    }
    outcome = outcome.line(
        Mark::Ok,
        lang.tr(
            format!(
                "{} noms, dont {} sans traduction ; {} termes en tout.",
                number(names.len()),
                number(left),
                number(everything.len())
            ),
            format!(
                "{} names, {} of them without a translation; {} terms in all.",
                number(names.len()),
                number(left),
                number(everything.len())
            ),
        ),
    );
    if left > 0 {
        outcome = outcome.next(format!("glossary translate {}", short(&project)));
    }
    Ok(outcome.next(format!("glossary list {}", short(&project))))
}

async fn list(context: &Context, args: GlossaryListArgs) -> CommandResult {
    let lang = context.lang();
    let (state, project) = opened(context, &args.project).await?;
    // Whoever looks for a word wants it, name or not.
    let short_list = !args.all && args.search.is_none();
    let mut terms = all_terms(
        context,
        &state,
        TerminologyQuery {
            search: args.search.clone(),
            names_only: short_list,
            ..query(&project)
        },
    )
    .await?;
    // Among all of them: one may be on another page, or translated.
    let contradictions = if short_list {
        contradictions_json(&terms)
    } else {
        Vec::new()
    };
    if args.untranslated {
        terms.retain(|term| term.translation.is_none());
    }
    let terms: Vec<Name> = if short_list {
        names::in_order(terms)
    } else {
        let name = |entry| Name {
            entry,
            linked_to: None,
        };
        terms.into_iter().map(name).collect()
    };
    let shown: Vec<_> = terms
        .iter()
        .skip(args.offset as usize)
        .take(args.limit as usize)
        .collect();
    let mut outcome = Outcome::new(json!({
        "projectId": project.id,
        "total": terms.len(),
        "offset": args.offset,
        "terms": shown
            .iter()
            .map(|name| {
                let mut term = term_json(&name.entry);
                term["linkedTo"] = json!(name.linked_to);
                term
            })
            .collect::<Vec<_>>(),
        "contradictions": contradictions,
    }))
    .title(projects::project_title(&project));
    warn_of_contradictions(&mut outcome, lang, &contradictions);
    if shown.is_empty() {
        outcome = outcome.line(Mark::Plain, lang.tr("Aucun terme.", "No term."));
        let scanned = repository::was_scanned(&state.db, &project.id)
            .await
            .map_err(|error| context.engine_error(error))?;
        if !scanned {
            outcome = outcome.next(format!("glossary scan {}", short(&project)));
        }
        return Ok(outcome);
    }
    let rows = shown
        .iter()
        .map(|name| {
            let term = &name.entry;
            vec![
                term.canonical_text.clone(),
                term.translation
                    .as_ref()
                    .map_or_else(|| "-".into(), |known| known.target_text.clone()),
                term.semantic_type.clone(),
                lang.number(term.line_count),
            ]
        })
        .collect();
    let last = args.offset as usize + shown.len();
    outcome = outcome
        .table(
            vec![
                lang.tr("Terme", "Term"),
                lang.tr("Traduction", "Translation"),
                lang.tr("Type", "Type"),
                lang.tr("Lignes", "Lines"),
            ],
            rows,
        )
        .line(
            Mark::Plain,
            lang.tr(
                format!("Termes {} à {last} sur {}.", args.offset + 1, terms.len()),
                format!("Terms {} to {last} of {}.", args.offset + 1, terms.len()),
            ),
        );
    if last < terms.len() {
        let mut command = format!("glossary list {}", short(&project));
        for (flag, on) in [("--all", args.all), ("--untranslated", args.untranslated)] {
            if on {
                command.push_str(&format!(" {flag}"));
            }
        }
        if let Some(search) = &args.search {
            command.push_str(&format!(" --search {}", super::shell_quoted(search)));
        }
        command.push_str(&format!(" --limit {} --offset {last}", args.limit));
        outcome = outcome.next(command);
    }
    Ok(outcome.next(lang.tr(
        format!(
            "glossary edit {} <terme> --target <traduction>",
            short(&project)
        ),
        format!(
            "glossary edit {} <term> --target <translation>",
            short(&project)
        ),
    )))
}

async fn save(
    context: &Context,
    state: &AppState,
    project: &Project,
    source: &str,
    change: TermChange,
) -> CommandResult {
    let lang = context.lang();
    let global = change.global;
    let term = save_term_core(state, project, source, change)
        .await
        .map_err(|error| term_error(context, error))?;
    let target = term
        .translation
        .as_ref()
        .map_or("-", |known| known.target_text.as_str())
        .to_string();
    let outdated = outdated_lines(&state.db, &project.id, &term.id)
        .await
        .map_err(|error| term_error(context, error))?;
    let lines = lang.lines(term.line_count as usize);
    let mut outcome = Outcome::new(json!({
        "projectId": project.id,
        "term": term_json(&term),
        "linesToRedo": outdated.lines.len(),
        "linesProtected": outdated.protected,
    }))
    .title(projects::project_title(project))
    .line(
        Mark::Ok,
        lang.tr(
            format!(
                "{} → {target}, dans {lines} de ce jeu.",
                term.canonical_text
            ),
            format!(
                "{} → {target}, in {lines} of this game.",
                term.canonical_text
            ),
        ),
    );
    if global {
        outcome = outcome.line(
            Mark::Plain,
            lang.tr(
                "La traduction vaut aussi pour les autres projets.",
                "The translation also applies to the other projects.",
            ),
        );
    }
    if term.occurrence_count == 0 {
        outcome.warn(
            "term_not_in_game",
            lang.tr(
                "Aucune ligne du jeu ne contient ce terme : il ne servira à rien ici.",
                "No line of the game holds this term: it will do nothing here.",
            ),
        );
    }
    // Lines are not translated again on their own.
    let done: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT o.segment_id) FROM terminology_occurrences o \
         JOIN segments s ON s.id = o.segment_id \
         WHERE o.entry_id = ? AND o.project_id = ? AND s.status != 'untranslated'",
    )
    .bind(&term.id)
    .bind(&project.id)
    .fetch_one(&state.db)
    .await
    .map_err(|error| context.engine_error(error))?;
    // The menu asks what to do with them.
    if done > 0 && !context.in_menu {
        let done = lang.lines(done as usize);
        outcome.warn(
            "lines_already_translated",
            lang.tr(
                format!("Déjà traduites avec ce terme, et laissées telles quelles : {done}."),
                format!("Already translated with this term, and left as they are: {done}."),
            ),
        );
        outcome = outcome.next(format!(
            "segments {} --search {}",
            short(project),
            super::shell_quoted(&term.canonical_text)
        ));
    }
    if !outdated.lines.is_empty() {
        outcome = outcome.next(format!(
            "translate {} --again {}",
            short(project),
            super::shell_quoted(&term.canonical_text)
        ));
    }
    Ok(outcome.next(format!("glossary list {}", short(project))))
}

/// For each of these entries, the lines translated without its name.
pub async fn outdated_of(
    context: &Context,
    state: &AppState,
    project_id: &str,
    entries: Vec<String>,
) -> Result<Vec<(String, Outdated)>, CliError> {
    let mut found = Vec::new();
    for entry in entries {
        let outdated = outdated_lines(&state.db, project_id, &entry)
            .await
            .map_err(|error| term_error(context, error))?;
        found.push((entry, outdated));
    }
    Ok(found)
}

/// A name corrected in the page, and the lines translated without it.
pub struct Corrected {
    pub entry_id: String,
    pub source: String,
    pub target: String,
    /// Whether the lines without it prevent the export.
    pub is_required: bool,
    pub outdated: Outdated,
}

/// The names of the project that were corrected in the page since the last
/// question about their lines. One removed since is no longer one of them.
pub async fn corrected_in_page(
    context: &Context,
    link: &Link,
    project_id: &str,
) -> Result<Vec<Corrected>, CliError> {
    let entries = link.renamed(project_id);
    if entries.is_empty() {
        return Ok(Vec::new());
    }
    let state = context.state().await?;
    let project = projects::find(context, &state, project_id).await?;
    let mut terms = all_terms(context, &state, query(&project)).await?;
    let mut corrected = Vec::new();
    for (entry_id, outdated) in outdated_of(context, &state, project_id, entries).await? {
        let found = terms.iter().position(|term| term.id == entry_id);
        let term = found.map(|place| terms.swap_remove(place));
        match term.and_then(|term| Some((term.canonical_text, term.translation?))) {
            Some((source, translation)) => corrected.push(Corrected {
                entry_id,
                source,
                target: translation.target_text,
                is_required: translation.enforcement == Enforcement::Required,
                outdated,
            }),
            None => link.forget_renamed(project_id, &entry_id),
        }
    }
    Ok(corrected)
}

/// How many different lines, one of them having several names.
pub fn lines_to_redo<'a>(outdated: impl IntoIterator<Item = &'a Outdated>) -> usize {
    let lines = outdated.into_iter().flat_map(|outdated| &outdated.lines);
    let ids: HashSet<&str> = lines.map(|line| line.id.as_str()).collect();
    ids.len()
}

/// The entry of a term that must exist.
pub async fn known(
    context: &Context,
    state: &AppState,
    project: &Project,
    source: &str,
) -> Result<String, CliError> {
    let lang = context.lang();
    repository::find_entry_id(&state.db, &project.source_lang, source)
        .await
        .map_err(|error| term_error(context, error))?
        .ok_or_else(|| {
            CliError::new(
                exit::USAGE,
                "unknown_term",
                lang.tr(
                    format!("Le glossaire n'a pas de terme « {source} »."),
                    format!("The glossary has no term \"{source}\"."),
                ),
            )
            .hint(lang.tr(
                format!(
                    "Pour l'ajouter : glossary add {} {source} <traduction>",
                    short(project)
                ),
                format!(
                    "To add it: glossary add {} {source} <translation>",
                    short(project)
                ),
            ))
        })
}

async fn edit(
    context: &Context,
    asked: &ProjectArg,
    source: &str,
    change: TermChange,
) -> CommandResult {
    if change.target.is_none() && change.semantic_type.is_none() && change.enforcement.is_none() {
        return Err(CliError::new(
            exit::USAGE,
            "nothing_to_change",
            context.lang().tr(
                "Rien à changer : donne --target, --type ou --enforcement.",
                "Nothing to change: give --target, --type or --enforcement.",
            ),
        ));
    }
    let (state, project) = opened(context, asked).await?;
    known(context, &state, &project, source).await?;
    save(context, &state, &project, source, change).await
}

async fn archive(context: &Context, asked: &ProjectArg, sources: &[String]) -> CommandResult {
    let lang = context.lang();
    let (state, project) = opened(context, asked).await?;
    let mut ids = Vec::new();
    for source in sources {
        ids.push(known(context, &state, &project, source).await?);
    }
    for id in &ids {
        repository::archive_entry(&state.db, id)
            .await
            .map_err(|error| term_error(context, error))?;
    }
    Ok(
        Outcome::new(json!({ "projectId": project.id, "archived": ids }))
            .title(projects::project_title(&project))
            .line(
                Mark::Ok,
                lang.tr(
                    format!("{} : ne sert plus, dans aucun projet.", sources.join(", ")),
                    format!("{}: no longer used, in any project.", sources.join(", ")),
                ),
            )
            .line(
                Mark::Plain,
                lang.tr(
                    "« glossary add » le remet en service.",
                    "\"glossary add\" brings it back.",
                ),
            )
            .next(format!("glossary list {}", short(&project))),
    )
}

async fn translate(
    context: &Context,
    asked: &ProjectArg,
    model: &ModelArgs,
    all: bool,
) -> CommandResult {
    let lang = context.lang();
    let number = |count: usize| lang.number(count as i64);
    let (config, _) = server::resolve(context, model, true)?;
    let (state, project) = opened(context, asked).await?;
    let terms = all_terms(
        context,
        &state,
        TerminologyQuery {
            names_only: !all,
            untranslated_only: true,
            ..query(&project)
        },
    )
    .await?;
    let ids: Vec<String> = terms.into_iter().map(|term| term.id).collect();
    let size = terms_per_request(config.resource_profile).min(config.batch_size);
    let provider = terminology_provider(&config);
    let stop = signals::listen({
        let ui = context.ui.clone();
        move || {
            ui.notice(&ui.lang.tr(
                "Arrêt demandé : la requête en cours se termine. Ctrl+C encore une fois : arrêt \
                 immédiat, sans elle.",
                "Stopping: the current request is ending. Ctrl+C once more: stop at once, \
                 without it.",
            ));
        }
    })
    .map_err(|error| context.engine_error(error))?;
    if !ids.is_empty() {
        let (count, model) = (number(ids.len()), &config.model);
        context.ui.notice(&lang.tr(
            format!("  {count} termes à traduire avec {model}."),
            format!("  {count} terms to translate with {model}."),
        ));
    }

    let (mut translated, mut failed, mut interrupted) = (0, 0, false);
    let mut refusal = None;
    let meter = Meter::new(
        &context.ui,
        &lang.tr("Traduction", "Translation"),
        LINE_INTERVAL,
    );
    // One request at a time: the engine saves at the end of what it is given,
    // and refuses the whole of it for one unusable answer or a gateway timeout.
    // It is then cut in two, down to the terms the model cannot translate.
    let mut requests: VecDeque<&[String]> = ids.chunks(size.max(1)).collect();
    while let Some(request) = requests.pop_front() {
        if stop.stop_requested() {
            interrupted = true;
            break;
        }
        // Read before each request: a gateway timeout lowers it.
        let limit = provider.max_batch_hint().clamp(1, request.len());
        let (request, rest) = request.split_at(limit);
        if !rest.is_empty() {
            requests.push_front(rest);
        }
        let input = TranslateTerminologyCommandInput {
            entry_ids: request.to_vec(),
            target_language: project.target_lang.clone(),
            project_id: Some(project.id.clone()),
            scope: TranslationScope::Project,
            provider_config: config.clone(),
        };
        let result = translate_terminology_core(
            &state.db,
            &state.terminology,
            &provider,
            &state.data_dir,
            &input,
            OnGatewayTimeout::Return,
            Arc::new(|_| {}),
            |_| {},
        )
        .await;
        match result {
            Ok(summary) => translated += summary.translated,
            Err(TranslateTermsError::Terminology(
                TerminologyError::InvalidInput(_) | TerminologyError::GatewayTimeout,
            )) if request.len() > 1 => {
                let (first, second) = request.split_at(request.len() / 2);
                requests.push_front(second);
                requests.push_front(first);
            }
            Err(TranslateTermsError::Terminology(TerminologyError::InvalidInput(message))) => {
                failed += request.len();
                refusal = Some(message);
            }
            Err(TranslateTermsError::Terminology(error @ TerminologyError::GatewayTimeout)) => {
                failed += request.len();
                refusal = Some(error.to_string());
            }
            Err(
                error @ (TranslateTermsError::Provider(_)
                | TranslateTermsError::Terminology(TerminologyError::Analyzer(_))),
            ) => {
                return Err(server::provider_error(context, &error.to_string())
                    .details(json!({ "projectId": project.id, "translated": translated })))
            }
            Err(error) => return Err(context.engine_error(error)),
        }
        let done = translated + failed;
        let line = || format!("  {} / {}", number(done), number(ids.len()));
        meter.show(done, ids.len(), line, line);
    }
    meter.clear();

    let mut outcome = Outcome::new(json!({
        "projectId": project.id,
        "translated": translated,
        "failed": failed,
        "remaining": ids.len() - translated,
        "model": config.model,
    }))
    .title(projects::project_title(&project));
    outcome = if ids.is_empty() {
        outcome.line(
            Mark::Ok,
            lang.tr(
                "Aucun terme n'attend de traduction.",
                "No term is waiting for a translation.",
            ),
        )
    } else {
        outcome.line(
            Mark::Ok,
            lang.tr(
                format!("{} termes traduits", number(translated)),
                format!("{} terms translated", number(translated)),
            ),
        )
    };
    if failed > 0 {
        outcome.exit = exit::TO_REVIEW;
        let (count, reason) = (number(failed), refusal.unwrap_or_default());
        outcome.warn(
            "terms_failed",
            context.told(
                lang.tr(
                    format!(
                        "{count} termes sans réponse utilisable ({reason}). Pour les écrire \
                         toi-même : {}.",
                        Entry::Names.named(lang)
                    ),
                    format!(
                        "{count} terms without a usable answer ({reason}). To write them \
                         yourself: {}.",
                        Entry::Names.named(lang)
                    ),
                ),
                lang.tr(
                    format!(
                        "{count} termes sans réponse utilisable ({reason}). Relance la commande, \
                         ou écris-les avec glossary add."
                    ),
                    format!(
                        "{count} terms without a usable answer ({reason}). Run the command again, \
                         or write them with glossary add."
                    ),
                ),
            ),
        );
    }
    if interrupted {
        outcome.exit = exit::INTERRUPTED;
        outcome.warn(
            "interrupted",
            lang.tr(
                "Arrêté avant la fin. Relancer reprend le reste.",
                "Stopped before the end. Running it again does the rest.",
            ),
        );
    }
    if translated > 0 {
        if !context.in_menu {
            let names = all_terms(context, &state, names_of(&project)).await?;
            warn_of_contradictions(&mut outcome, lang, &contradictions_json(&names));
        }
        // CL-D7: a wrong name would spread to the whole game.
        outcome = outcome.line(
            Mark::Warn,
            context.told(
                lang.tr(
                    format!(
                        "Regarde les noms avant de traduire les lignes : une erreur se \
                         retrouverait dans tout le jeu. Pour les corriger : {}.",
                        Entry::Names.named(lang)
                    ),
                    format!(
                        "Look at the names before translating the lines: a mistake would spread \
                         to the whole game. To correct them: {}.",
                        Entry::Names.named(lang)
                    ),
                ),
                lang.tr(
                    "Relis les noms avec « glossary list » avant de lancer « translate » : une \
                     erreur se retrouverait dans tout le jeu.",
                    "Read the names with \"glossary list\" before running \"translate\": a \
                     mistake would spread to the whole game.",
                ),
            ),
        );
    }
    let id = short(&project);
    if failed > 0 || interrupted {
        outcome = outcome.next(format!("glossary translate {id}"));
    }
    Ok(outcome
        .next(format!("glossary list {id}"))
        .next(format!("translate {id} --limit 20")))
}

/// Said by `translate`, which goes on all the same.
pub async fn warn_if_never_scanned(
    context: &Context,
    state: &AppState,
    project: &Project,
) -> Result<Option<String>, CliError> {
    let scanned = repository::was_scanned(&state.db, &project.id)
        .await
        .map_err(|error| context.engine_error(error))?;
    Ok((!scanned).then(|| {
        let (id, lang) = (short(project), context.lang());
        let how = context.told(
            lang.tr(
                format!("choisis {}", Entry::Scan.named(lang)),
                format!("choose {}", Entry::Scan.named(lang)),
            ),
            format!("glossary scan {id}"),
        );
        lang.tr(
            format!(
                "Le glossaire n'a jamais été préparé : les noms peuvent varier d'une ligne à \
                 l'autre. Pour le faire : {how}"
            ),
            format!(
                "The glossary was never prepared: names may change from one line to another. To \
                 do it: {how}"
            ),
        )
    }))
}
