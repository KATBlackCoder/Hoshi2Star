//! Last look at the answers of a batch, before they are saved.
//!
//! An answer is judged by the rule of the project QA (`core::qa`), with the
//! translations of its neighbours as they will be saved. Those neighbours are
//! often translated by the same request, or by the next one: the ones read
//! from the database before the batch are not enough.
//!
//! - A critical answer is asked again alone, without its neighbours
//!   ([`semantic_retry`]). The other lines of the batch are not.
//! - An answer that holds the text of a neighbour is never saved: without a
//!   better one, the line stays untranslated.
//! - A line saved earlier is judged again when a neighbour arrives. If this
//!   run wrote it, it is asked again too. Otherwise it may be the work of the
//!   user: its text is kept, and only its status and score follow the QA.

use std::collections::{HashMap, HashSet};

use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use crate::core::qa::{self, QaError, QaResult, QaSemanticContext};
use crate::core::terminology::resolver::{self, QaTerminologyRule};
use crate::llm::context::{self, SegmentContextBundle, SegmentPromptContext};
use crate::llm::pipeline::{PipelineError, TranslationResult};
use crate::llm::provider::{LlmProvider, PromptContextPolicy, TranslationContext};
use crate::llm::semantic_retry::{self, SemanticRetryRequest};
use crate::llm::split::PipelineBatchMetrics;
use crate::llm::tokenizer::Tokenizer;

/// One line and its answer.
pub(crate) struct Line {
    pub id: String,
    pub source: String,
    /// `None`: no usable answer.
    pub answer: Option<String>,
    pub from_tm: bool,
    pub bundle: SegmentContextBundle,
    pub prompt_context: Option<SegmentPromptContext>,
    pub rules: Vec<QaTerminologyRule>,
}

/// A line saved before this batch, whose verdict has changed.
#[derive(Debug)]
pub(crate) struct Correction {
    /// `failed`: its translation is removed.
    pub result: TranslationResult,
    /// The text that was judged: a line changed since then is left alone.
    pub previous: String,
}

pub(crate) struct Reception {
    /// In the order of the batch.
    pub results: Vec<TranslationResult>,
    pub corrections: Vec<Correction>,
    pub metrics: PipelineBatchMetrics,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Batch,
    /// Written by an earlier batch of this run.
    Run,
    /// Already there before this run, or changed since.
    Before,
}

/// A line under judgement.
struct Judged {
    line: Line,
    origin: Origin,
    previous: Option<String>,
    asked_again: bool,
    /// `None` without an answer.
    verdict: Option<QaResult>,
}

impl Judged {
    fn new(line: Line, origin: Origin) -> Self {
        Self {
            previous: line.answer.clone().filter(|_| origin != Origin::Batch),
            line,
            origin,
            asked_again: false,
            verdict: None,
        }
    }

    fn leaks(&self) -> bool {
        self.verdict.as_ref().is_some_and(|verdict| {
            let mut errors = verdict.errors.iter();
            errors.any(|error| matches!(error, QaError::ContextLeak { .. }))
        })
    }

    /// Whether another answer is wanted from the model.
    fn is_refused(&self) -> bool {
        let critical = || {
            let verdict = self.verdict.as_ref();
            verdict.is_some_and(QaResult::has_critical_errors)
        };
        match self.origin {
            Origin::Batch => {
                !self.line.from_tm && (self.leaks() || (critical() && !self.asked_again))
            }
            Origin::Run => self.leaks(),
            Origin::Before => false,
        }
    }

    /// How much longer than its source the answer is, in thousandths.
    fn expansion(&self) -> usize {
        let length = |text: &str| text.trim().chars().count();
        let answer = self.line.answer.as_deref().map_or(0, length);
        answer * 1000 / length(&self.line.source).max(1)
    }

    fn into_result(self) -> TranslationResult {
        let failed = self.line.answer.is_none();
        let (score, errors) = self
            .verdict
            .map_or((0, Vec::new()), |verdict| (verdict.score, verdict.errors));
        TranslationResult {
            id: self.line.id,
            translated_text: self.line.answer.unwrap_or_default(),
            from_tm: self.line.from_tm,
            needs_review: errors.iter().any(QaError::is_critical),
            failed,
            qa_score: score,
            qa_errors: errors,
        }
    }
}

struct Judge<'a, P> {
    lines: Vec<Judged>,
    context: &'a TranslationContext,
    provider: &'a P,
    db: &'a SqlitePool,
}

/// Judge the answers of a batch. `written` holds what the earlier batches of
/// the same run saved, by line.
pub(crate) async fn receive<P: LlmProvider>(
    batch: Vec<Line>,
    written: &HashMap<String, String>,
    context: &TranslationContext,
    provider: &P,
    db: &SqlitePool,
) -> Result<Reception, PipelineError> {
    let earlier = earlier_neighbors(&batch, context, db).await?;
    let mut lines: Vec<Judged> = batch
        .into_iter()
        .map(|line| Judged::new(line, Origin::Batch))
        .collect();
    lines.extend(earlier.into_iter().map(|line| {
        let mine = written.get(&line.id).map(String::as_str) == line.answer.as_deref();
        let origin = if mine { Origin::Run } else { Origin::Before };
        Judged::new(line, origin)
    }));
    let mut judge = Judge {
        lines,
        context,
        provider,
        db,
    };
    let metrics = judge.settle().await;

    let mut reception = Reception {
        results: Vec::new(),
        corrections: Vec::new(),
        metrics,
    };
    for judged in judge.lines {
        let changed = judged.previous != judged.line.answer || judged.leaks();
        match judged.previous.clone() {
            None => reception.results.push(judged.into_result()),
            Some(previous) if changed => reception.corrections.push(Correction {
                result: judged.into_result(),
                previous,
            }),
            Some(_) => {}
        }
    }
    Ok(reception)
}

impl<P: LlmProvider> Judge<'_, P> {
    /// Until nothing is refused any more: each line is asked again once at
    /// most, then loses its answer at most once.
    async fn settle(&mut self) -> PipelineBatchMetrics {
        let mut metrics = PipelineBatchMetrics::default();
        for index in 0..self.lines.len() {
            self.lines[index].verdict = self.verdict(index);
            let judged = &self.lines[index];
            let critical = judged.verdict.as_ref();
            if judged.line.from_tm && critical.is_some_and(QaResult::has_critical_errors) {
                metrics.semantic_rejections += 1;
            }
        }
        // The answer that swallowed its neighbour is also the longest for its
        // source: once it is right, the neighbour is no longer suspected.
        while let Some(index) = (0..self.lines.len())
            .filter(|&index| self.lines[index].is_refused())
            .max_by_key(|&index| (self.lines[index].expansion(), std::cmp::Reverse(index)))
        {
            let better = if self.lines[index].asked_again {
                None
            } else {
                metrics.semantic_rejections += 1;
                self.ask_again(index, &mut metrics).await
            };
            let judged = &mut self.lines[index];
            judged.asked_again = true;
            if better.is_some() {
                judged.line.answer = better;
            } else if judged.leaks() {
                log::warn!(
                    "[h2s] segment '{}' only gets the text of a neighbour: left untranslated",
                    judged.line.id
                );
                judged.line.answer = None;
            } else {
                // Another critical error: kept, to be reviewed.
                continue;
            }
            self.judge_around(index);
        }
        metrics
    }

    async fn ask_again(&self, index: usize, metrics: &mut PipelineBatchMetrics) -> Option<String> {
        let line = &self.lines[index].line;
        let targets = self.neighbor_targets(line);
        let tokenized =
            Tokenizer::tokenize(&line.source, line.bundle.tokenizer(&self.context.engine));
        let retry = semantic_retry::retry(
            SemanticRetryRequest {
                source_text: &line.source,
                tokenized: &tokenized,
                translation_context: self.context,
                segment_id: &line.id,
                terminology_rules: &line.rules,
                prompt_context: line.prompt_context.as_ref(),
                qa_context: self.qa_context(line, &targets),
            },
            self.provider,
            self.db,
        )
        .await;
        metrics.merge(retry.metrics);
        retry.recovered_target
    }

    /// The line at `index` has another answer: judge it, and its neighbours.
    fn judge_around(&mut self, index: usize) {
        let id = self.lines[index].line.id.clone();
        for other in 0..self.lines.len() {
            let near = self.lines[other].line.bundle.qa_neighbors.ids.contains(&id);
            if other == index || near {
                self.lines[other].verdict = self.verdict(other);
            }
        }
    }

    fn verdict(&self, index: usize) -> Option<QaResult> {
        let line = &self.lines[index].line;
        let targets = self.neighbor_targets(line);
        line.answer.as_ref().map(|answer| {
            qa::check_with_context(
                &line.source,
                answer,
                &line.rules,
                &self.context.engine,
                &self.qa_context(line, &targets),
            )
        })
    }

    /// The answers under judgement, or what the database holds.
    fn neighbor_targets(&self, line: &Line) -> Vec<String> {
        line.bundle.qa_neighbors.targets_with(|id| {
            let mut lines = self.lines.iter();
            let judged = lines.find(|judged| judged.line.id == id)?;
            match &judged.line.answer {
                Some(answer) => Some(answer.clone()),
                // Nothing is written: the database keeps what it holds.
                None if judged.origin == Origin::Batch => None,
                None => Some(String::new()),
            }
        })
    }

    fn qa_context<'l>(&'l self, line: &'l Line, targets: &'l [String]) -> QaSemanticContext<'l> {
        let prompt_kind = || {
            let context = line.prompt_context.as_ref();
            context.map(|context| context.segment_kind.as_str())
        };
        QaSemanticContext {
            source_language: &self.context.source_lang,
            target_language: &self.context.target_lang,
            segment_kind: line
                .bundle
                .segment_kind
                .as_deref()
                .or_else(prompt_kind)
                .unwrap_or("unknown"),
            context_json: line.bundle.context_json.as_deref(),
            json_key: line.bundle.json_key.as_deref(),
            neighbor_sources: &line.bundle.qa_neighbors.sources,
            neighbor_targets: targets,
        }
    }
}

/// The translated neighbours of a batch that are not in it.
async fn earlier_neighbors(
    batch: &[Line],
    context: &TranslationContext,
    db: &SqlitePool,
) -> Result<Vec<Line>, PipelineError> {
    let failed = |error: String| PipelineError::Database(error);
    let mut seen: HashSet<&str> = batch.iter().map(|line| line.id.as_str()).collect();
    let ids: Vec<String> = batch
        .iter()
        .flat_map(|line| line.bundle.qa_neighbors.translated())
        .filter(|id| seen.insert(id))
        .map(str::to_string)
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    // At most four neighbours a line, and a hundred lines a batch.
    let mut query = QueryBuilder::<Sqlite>::new(
        "SELECT id, source_text, target_text FROM segments WHERE id IN (",
    );
    let mut list = query.separated(", ");
    for id in &ids {
        list.push_bind(id);
    }
    query.push(") AND TRIM(target_text) != ''");
    let rows: Vec<(String, String, String)> = query
        .build_query_as()
        .fetch_all(db)
        .await
        .map_err(|error| failed(error.to_string()))?;
    let ids: Vec<String> = rows.iter().map(|(id, ..)| id.clone()).collect();
    let bundles = context::build_context_bundles(db, &context.engine, &ids)
        .await
        .map_err(|error| failed(error.to_string()))?;
    let mut rules = resolver::resolve_qa_rules_for_segments(db, &ids, &context.target_lang)
        .await
        .map_err(|error| failed(error.to_string()))?;
    Ok(rows
        .into_iter()
        .zip(bundles)
        .map(|((id, source, target), bundle)| Line {
            rules: rules.remove(&id).unwrap_or_default(),
            id,
            source,
            answer: Some(target),
            from_tm: false,
            prompt_context: match context.prompt_context_policy {
                PromptContextPolicy::Disabled => None,
                PromptContextPolicy::EngineOwned => bundle.prompt.clone(),
            },
            bundle,
        })
        .collect())
}
