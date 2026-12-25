//! Bounded recovery for provider outputs rejected by semantic QA.
//!
//! The first translation keeps the engine-owned context. Only a rejected
//! provider result reaches this module, where it is retried as a singleton
//! with progressively less reference metadata. Every candidate is checked
//! against the original semantic context before it can replace the first
//! output.

use crate::core::{
    qa,
    terminology::resolver::{hints_after_miss, QaTerminologyRule},
};
use crate::llm::context::SegmentPromptContext;
use crate::llm::provider::{LlmProvider, TranslationContext};
use crate::llm::split::{llm_translate_with_split, PipelineBatchMetrics};
use crate::llm::tokenizer::Tokenized;
use sqlx::SqlitePool;
use std::collections::HashSet;

pub(crate) struct SemanticRetryRequest<'a> {
    pub source_text: &'a str,
    pub tokenized: &'a Tokenized,
    pub translation_context: &'a TranslationContext,
    pub segment_id: &'a str,
    pub terminology_rules: &'a [QaTerminologyRule],
    pub prompt_context: Option<&'a SegmentPromptContext>,
    /// What the first answer was judged with.
    pub qa_context: qa::QaSemanticContext<'a>,
}

pub(crate) struct SemanticRetryOutcome {
    pub recovered_target: Option<String>,
    pub metrics: PipelineBatchMetrics,
}

pub(crate) async fn retry<P: LlmProvider>(
    request: SemanticRetryRequest<'_>,
    provider: &P,
    db: &SqlitePool,
) -> SemanticRetryOutcome {
    let reduced_context = without_neighbors(request.prompt_context);

    let mut metrics = PipelineBatchMetrics::default();
    for prompt_context in [reduced_context, None] {
        metrics.semantic_retries += 1;
        let mut translation_context = request.translation_context.clone();
        translation_context.segment_contexts = vec![prompt_context];
        let segment_ids = vec![request.segment_id.to_string()];
        // A provider outage ends the retries; the next batch stops the run.
        let Ok(outcome) = llm_translate_with_split(
            vec![0],
            std::slice::from_ref(request.tokenized),
            provider,
            &translation_context,
            db,
            &segment_ids,
        )
        .await
        else {
            break;
        };
        metrics.merge(outcome.metrics);
        let Some((_, Some(candidate))) = outcome.results.into_iter().next() else {
            continue;
        };
        let qa_result = qa::check_with_context(
            request.source_text,
            &candidate,
            request.terminology_rules,
            &request.translation_context.engine,
            &request.qa_context,
        );
        if !qa_result.has_critical_errors() {
            metrics.semantic_recoveries += 1;
            return SemanticRetryOutcome {
                recovered_target: Some(candidate),
                metrics,
            };
        }
    }

    SemanticRetryOutcome {
        recovered_target: None,
        metrics,
    }
}

fn without_neighbors(context: Option<&SegmentPromptContext>) -> Option<SegmentPromptContext> {
    context.cloned().map(|mut context| {
        context.previous.clear();
        context.following.clear();
        context
    })
}

/// A line whose answer left out names of the glossary.
pub(crate) struct NameRetryRequest<'a> {
    pub tokenized: &'a Tokenized,
    pub translation_context: &'a TranslationContext,
    pub terminology_rules: &'a [QaTerminologyRule],
    /// Entries of the names that were left out.
    pub missed: &'a HashSet<String>,
    pub prompt_context: Option<&'a SegmentPromptContext>,
}

/// Ask for a line once, alone, with the names it left out as required ones.
/// One request, whatever comes back: this is not worth more.
pub(crate) async fn ask_for_names<P: LlmProvider>(
    request: NameRetryRequest<'_>,
    provider: &P,
) -> Option<String> {
    let mut context = request.translation_context.clone();
    context.segment_contexts = vec![without_neighbors(request.prompt_context)];
    context.terminology_hints = hints_after_miss(request.terminology_rules, |rule| {
        request.missed.contains(&rule.entry_id)
    });
    let answer = provider
        .translate(vec![request.tokenized.text.clone()], context)
        .await;
    let answer = match answer {
        Ok(answers) => answers.into_iter().next()?,
        Err(error) => {
            log::warn!("[h2s] a line without its names could not be asked again: {error}");
            return None;
        }
    };
    let restored = request.tokenized.restore(&answer).ok()?;
    (!restored.trim().is_empty()).then_some(restored)
}
