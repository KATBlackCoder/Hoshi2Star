//! Recursive batch-split helper for the LLM translation pipeline.
//!
//! Isolated from `pipeline.rs` so the split logic — the most complex part of
//! the translation path — can be read and debugged without scrolling through
//! the top-level orchestration.
//!
//! ## Algorithm
//! On `ResponseFormat` failure or placeholder-restore failure after `MAX_RETRIES`:
//! - If the batch contains more than one segment, split it in half and recurse
//!   on each half independently.
//! - If the batch is already a single segment (cannot split further), report it
//!   as failed (`None`): the caller writes nothing for it.
//!
//! A request cut by a gateway (`GatewayTimeout`) is split at once, or fails when
//! it holds a single segment. A request refused by the provider (`TranslationFailed`) fails the whole
//! batch the same way. `Unavailable` means the provider is down: it is
//! returned as an error so the run stops instead of failing every batch.

use std::future::Future;
use std::pin::Pin;

use crate::llm::provider::{LlmError, LlmProvider, TranslationContext};
use crate::llm::tokenizer::Tokenized;
use serde::Serialize;
use sqlx::SqlitePool;

pub(crate) const MAX_RETRIES: u32 = 3;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineBatchMetrics {
    pub response_format_retries: u32,
    pub placeholder_retries: u32,
    pub recursive_splits: u32,
    pub semantic_rejections: u32,
    pub semantic_retries: u32,
    pub semantic_recoveries: u32,
}

impl PipelineBatchMetrics {
    pub(crate) fn merge(&mut self, other: Self) {
        self.response_format_retries += other.response_format_retries;
        self.placeholder_retries += other.placeholder_retries;
        self.recursive_splits += other.recursive_splits;
        self.semantic_rejections += other.semantic_rejections;
        self.semantic_retries += other.semantic_retries;
        self.semantic_recoveries += other.semantic_recoveries;
    }
}

pub struct SplitOutcome {
    /// `(local_idx, Some(translation))`, or `None` when no usable output was
    /// obtained for that segment.
    pub results: Vec<(usize, Option<String>)>,
    pub metrics: PipelineBatchMetrics,
}

/// Translate segments at LOCAL positions `indices` within `tokenized`.
///
/// Returns `Err` only when the provider is unavailable (the run must stop).
///
/// `indices` are LOCAL into `tokenized[]` — NOT into `unique_segs[]`.
/// The caller is responsible for mapping local indices back to global ones.
#[allow(clippy::type_complexity)]
pub(crate) fn llm_translate_with_split<'a, P>(
    indices: Vec<usize>,
    tokenized: &'a [Tokenized],
    provider: &'a P,
    context: &'a TranslationContext,
    db: &'a SqlitePool,
    segment_ids: &'a [String],
) -> Pin<Box<dyn Future<Output = Result<SplitOutcome, LlmError>> + Send + 'a>>
where
    P: LlmProvider,
{
    Box::pin(async move {
        let texts_for_llm: Vec<String> =
            indices.iter().map(|&i| tokenized[i].text.clone()).collect();
        let request_segment_ids = indices
            .iter()
            .filter_map(|&index| segment_ids.get(index).cloned())
            .collect::<Vec<_>>();
        let estimated_prompt_chars = 2_000
            + texts_for_llm
                .iter()
                .map(|text| text.chars().count())
                .sum::<usize>();
        let terminology_hints = crate::core::terminology::resolver::resolve_for_request(
            db,
            &request_segment_ids,
            &context.target_lang,
            estimated_prompt_chars,
        )
        .await
        .unwrap_or_else(|error| {
            log::warn!("failed to resolve terminology for provider request: {error}");
            Vec::new()
        });

        let mut attempt = 0u32;
        let mut metrics = PipelineBatchMetrics::default();
        let restored_texts: Vec<String> = loop {
            let mut request_context = context.clone();
            request_context.segment_contexts = indices
                .iter()
                .map(|&index| context.segment_contexts.get(index).cloned().unwrap_or(None))
                .collect();
            request_context.terminology_hints = terminology_hints.clone();
            let llm_result = provider
                .translate(texts_for_llm.clone(), request_context)
                .await;

            let llm_out = match llm_result {
                Ok(out) => out,
                Err(LlmError::ResponseFormat(_)) if attempt + 1 < MAX_RETRIES => {
                    metrics.response_format_retries += 1;
                    attempt += 1;
                    continue;
                }
                Err(LlmError::ResponseFormat(_)) => {
                    metrics.response_format_retries += 1;
                    if indices.len() > 1 {
                        return split_in_halves(
                            &indices,
                            tokenized,
                            provider,
                            context,
                            db,
                            segment_ids,
                            metrics,
                        )
                        .await;
                    } else {
                        log::warn!(
                            "[h2s] single-segment ResponseFormat after {} attempts — \
                             failed (local pos {})",
                            MAX_RETRIES,
                            indices[0]
                        );
                        return Ok(SplitOutcome {
                            results: vec![(indices[0], None)],
                            metrics,
                        });
                    }
                }
                // The same request would be cut again: no other attempt.
                Err(LlmError::GatewayTimeout) if indices.len() > 1 => {
                    log::warn!(
                        "[h2s] gateway timeout on {} segments, splitting",
                        indices.len()
                    );
                    return split_in_halves(
                        &indices,
                        tokenized,
                        provider,
                        context,
                        db,
                        segment_ids,
                        metrics,
                    )
                    .await;
                }
                Err(error @ (LlmError::Unavailable { .. } | LlmError::Http(_))) => {
                    log::warn!("[h2s] provider unavailable, stopping the run: {error}");
                    return Err(error);
                }
                Err(error) => {
                    log::warn!("[h2s] provider refused the batch: {error}");
                    return Ok(SplitOutcome {
                        results: indices.iter().map(|&i| (i, None)).collect(),
                        metrics,
                    });
                }
            };

            let mut restore_ok = true;
            let mut restored = Vec::with_capacity(llm_out.len());
            for (resp, &local_idx) in llm_out.iter().zip(indices.iter()) {
                match tokenized[local_idx].restore(resp) {
                    Ok(r) => restored.push(r),
                    Err(_) => {
                        restore_ok = false;
                        break;
                    }
                }
            }

            if restore_ok {
                break restored;
            }

            attempt += 1;
            metrics.placeholder_retries += 1;
            if attempt >= MAX_RETRIES {
                if indices.len() > 1 {
                    return split_in_halves(
                        &indices,
                        tokenized,
                        provider,
                        context,
                        db,
                        segment_ids,
                        metrics,
                    )
                    .await;
                } else {
                    log::warn!(
                        "[h2s] single-segment placeholder failure after {} attempts — \
                         failed (local pos {})",
                        MAX_RETRIES,
                        indices[0]
                    );
                    return Ok(SplitOutcome {
                        results: vec![(indices[0], None)],
                        metrics,
                    });
                }
            }
        };

        Ok(SplitOutcome {
            results: indices
                .into_iter()
                .zip(restored_texts)
                .map(|(i, text)| (i, Some(text)))
                .collect(),
            metrics,
        })
    })
}

/// Translate each half of `indices` on its own (recursively) and merge the
/// halves' results and metrics into `metrics`. Counts one recursive split.
async fn split_in_halves<P>(
    indices: &[usize],
    tokenized: &[Tokenized],
    provider: &P,
    context: &TranslationContext,
    db: &SqlitePool,
    segment_ids: &[String],
    mut metrics: PipelineBatchMetrics,
) -> Result<SplitOutcome, LlmError>
where
    P: LlmProvider,
{
    metrics.recursive_splits += 1;
    let mid = indices.len() / 2;
    let left = indices[..mid].to_vec();
    let right = indices[mid..].to_vec();
    let left_outcome =
        llm_translate_with_split(left, tokenized, provider, context, db, segment_ids).await?;
    let right_outcome =
        llm_translate_with_split(right, tokenized, provider, context, db, segment_ids).await?;
    metrics.merge(left_outcome.metrics);
    metrics.merge(right_outcome.metrics);
    let mut results = left_outcome.results;
    results.extend(right_outcome.results);
    Ok(SplitOutcome { results, metrics })
}
