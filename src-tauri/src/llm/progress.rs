//! What a translation run reports, as `h2s://llm/*` events.
//!
//! Kept separate from pipeline.rs so frontend-facing types can be found and
//! documented without reading the full orchestration logic. A run talks to a
//! [`RunEvents`] listener, never to Tauri: the app forwards each event to its
//! window (`commands/run_events.rs`), any other caller does what it wants.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::llm::pipeline::{PipelineError, TranslationResult};
use crate::llm::provider::ProviderCallMetrics;
use crate::llm::split::PipelineBatchMetrics;

/// Listener of one translation run.
pub trait RunEvents: Send + Sync {
    fn emit(&self, event: RunEvent);

    /// A project run reaches a new game file. Not a `h2s://` event: the app
    /// does not show it.
    fn file_started(&self, _file_name: &str) {}
}

/// One step of a run. Serializes to the bare payload the frontend reads.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum RunEvent {
    /// The run starts; `count` segments are to be handled.
    Started {
        count: usize,
    },
    Progress(ProgressPayload),
    SegmentsUpdated(Vec<SegmentUpdatePayload>),
    Metrics(Vec<ProviderCallMetrics>),
    PipelineMetrics(PipelineBatchMetrics),
    Cooling(CoolingPayload),
    /// The run ended without an error (it may have been cancelled).
    Completed(RunSummary),
    /// The run stopped on an error.
    Error(LlmErrorPayload),
}

impl RunEvent {
    /// Name of the Tauri event the frontend listens to.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Started { .. } => "h2s://llm/started",
            Self::Progress(_) => "h2s://llm/progress",
            Self::SegmentsUpdated(_) => "h2s://llm/segments-updated",
            Self::Metrics(_) => "h2s://llm/metrics",
            Self::PipelineMetrics(_) => "h2s://llm/pipeline-metrics",
            Self::Cooling(_) => "h2s://llm/cooling",
            Self::Completed(_) => "h2s://llm/completed",
            Self::Error(_) => "h2s://llm/error",
        }
    }
}

/// Emitted as `h2s://llm/progress` after each inner batch.
#[derive(Debug, Clone, Serialize)]
pub struct ProgressPayload {
    pub done: usize,
    pub total: usize,
}

/// Tally of one translation run, emitted once as `h2s://llm/completed` so the
/// frontend shows a single summary instead of one notice per segment.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunSummary {
    /// Segments handled by the run (translated, flagged or failed).
    pub count: usize,
    pub translated: usize,
    pub needs_review: usize,
    /// No usable output: nothing was written, the segment is unchanged.
    pub failed: usize,
    /// Critical QA error kinds among `needs_review` results.
    pub qa_errors_by_type: BTreeMap<String, usize>,
    /// The user stopped the run before every segment was handled.
    pub cancelled: bool,
    /// Other rows of the same canonical name (earlier source fallbacks)
    /// updated with this run's translation — not part of `count`.
    pub repaired: usize,
}

impl RunSummary {
    pub fn add(&mut self, results: &[TranslationResult]) {
        for result in results {
            self.count += 1;
            if result.failed {
                self.failed += 1;
            } else if result.needs_review {
                self.needs_review += 1;
                for error in result.qa_errors.iter().filter(|error| error.is_critical()) {
                    *self
                        .qa_errors_by_type
                        .entry(error.type_key().to_string())
                        .or_default() += 1;
                }
            } else {
                self.translated += 1;
            }
        }
    }
}

/// Emitted once as `h2s://llm/error` when a run stops on an error.
/// `processed`/`total` are set when the provider stopped answering mid-run.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmErrorPayload {
    pub message: String,
    pub provider_unavailable: bool,
    pub processed: usize,
    pub total: usize,
}

impl LlmErrorPayload {
    /// The single error notice of a run of `total` segments.
    pub fn from_run_error(error: &PipelineError, total: usize) -> Self {
        match error {
            PipelineError::ProviderUnavailable { message, processed } => Self {
                message: message.clone(),
                provider_unavailable: true,
                processed: *processed,
                total,
            },
            other => Self {
                message: other.to_string(),
                provider_unavailable: false,
                processed: 0,
                total,
            },
        }
    }
}

/// One segment's `target_text`/`status` as just persisted to the DB.
///
/// Emitted as part of `h2s://llm/segments-updated` (one event per batch, with
/// a `Vec<SegmentUpdatePayload>`) so the frontend can patch its in-memory
/// segment list without re-querying the DB.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentUpdatePayload {
    pub id: String,
    pub target_text: String,
    pub status: String,
}

/// Emitted as `h2s://llm/cooling` once per second while the pipeline is
/// pausing between batches (automatic cooldown).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoolingPayload {
    pub remaining_secs: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::provider::{ProviderCallMetrics, ProviderTask};
    use crate::llm::split::PipelineBatchMetrics;
    use serde_json::json;

    /// The frontend listens to these exact names and reads these exact keys.
    #[test]
    fn run_event_names_and_payloads_are_unchanged() {
        let summary = RunSummary {
            count: 3,
            translated: 1,
            needs_review: 1,
            failed: 1,
            qa_errors_by_type: BTreeMap::from([("context_leak".to_string(), 1)]),
            cancelled: true,
            repaired: 2,
        };
        let cases = [
            (
                RunEvent::Started { count: 7 },
                "h2s://llm/started",
                json!({ "count": 7 }),
            ),
            (
                RunEvent::Progress(ProgressPayload { done: 2, total: 9 }),
                "h2s://llm/progress",
                json!({ "done": 2, "total": 9 }),
            ),
            (
                RunEvent::SegmentsUpdated(vec![SegmentUpdatePayload {
                    id: "s1".into(),
                    target_text: "Épée".into(),
                    status: "translated".into(),
                }]),
                "h2s://llm/segments-updated",
                json!([{ "id": "s1", "targetText": "Épée", "status": "translated" }]),
            ),
            (
                RunEvent::Metrics(vec![ProviderCallMetrics {
                    task: ProviderTask::Translate,
                    model: "m".into(),
                    input_units: 1,
                    prompt_chars: 2,
                    prompt_tokens: Some(3),
                    completion_tokens: None,
                    total_tokens: None,
                    duration_ms: 4,
                    attempts: 5,
                    success: true,
                    terminology_hints: 6,
                }]),
                "h2s://llm/metrics",
                json!([{
                    "task": "translate", "model": "m", "inputUnits": 1, "promptChars": 2,
                    "promptTokens": 3, "completionTokens": null, "totalTokens": null,
                    "durationMs": 4, "attempts": 5, "success": true, "terminologyHints": 6
                }]),
            ),
            (
                RunEvent::PipelineMetrics(PipelineBatchMetrics {
                    recursive_splits: 1,
                    ..PipelineBatchMetrics::default()
                }),
                "h2s://llm/pipeline-metrics",
                json!({
                    "responseFormatRetries": 0, "placeholderRetries": 0, "recursiveSplits": 1,
                    "semanticRejections": 0, "semanticRetries": 0, "semanticRecoveries": 0
                }),
            ),
            (
                RunEvent::Cooling(CoolingPayload { remaining_secs: 5 }),
                "h2s://llm/cooling",
                json!({ "remainingSecs": 5 }),
            ),
            (
                RunEvent::Completed(summary),
                "h2s://llm/completed",
                json!({
                    "count": 3, "translated": 1, "needsReview": 1, "failed": 1,
                    "qaErrorsByType": { "context_leak": 1 }, "cancelled": true, "repaired": 2
                }),
            ),
            (
                RunEvent::Error(LlmErrorPayload {
                    message: "down".into(),
                    provider_unavailable: true,
                    processed: 1,
                    total: 2,
                }),
                "h2s://llm/error",
                json!({
                    "message": "down", "providerUnavailable": true, "processed": 1, "total": 2
                }),
            ),
        ];
        for (event, name, payload) in cases {
            assert_eq!(event.name(), name);
            assert_eq!(serde_json::to_value(&event).unwrap(), payload, "{name}");
        }
    }

    #[test]
    fn error_payload_keeps_the_outage_details_and_hides_them_otherwise() {
        let outage = LlmErrorPayload::from_run_error(
            &PipelineError::ProviderUnavailable {
                message: "http://x : down".into(),
                processed: 4,
            },
            9,
        );
        assert_eq!(
            serde_json::to_value(outage).unwrap(),
            json!({
                "message": "http://x : down", "providerUnavailable": true,
                "processed": 4, "total": 9
            })
        );
        let database =
            LlmErrorPayload::from_run_error(&PipelineError::Database("locked".into()), 9);
        assert_eq!(
            serde_json::to_value(database).unwrap(),
            json!({
                "message": "Database error: locked", "providerUnavailable": false,
                "processed": 0, "total": 9
            })
        );
    }
}
