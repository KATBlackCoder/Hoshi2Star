//! What only Ollama offers, next to its OpenAI-compatible API (`provider`):
//! downloading a model.

use std::collections::HashMap;
use std::time::Duration;

use reqwest::{Client, Response};
use serde::Deserialize;
use serde_json::json;

use crate::llm::provider::DEFAULT_OLLAMA_MODEL;

/// Models worth downloading, the best first, with their size in bytes. The
/// sizes are only indicative: those of the official registry on 2026-12-24.
pub const SUGGESTED_MODELS: [(&str, u64); 2] = [
    (DEFAULT_OLLAMA_MODEL, 6_580_000_000),
    ("gemma4:e2b", 4_590_000_000),
];

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, thiserror::Error)]
pub enum PullError {
    #[error("Ollama does not answer: {0}")]
    Unreachable(String),
    /// In Ollama's own words.
    #[error("{0}")]
    Failed(String),
    /// The answer ended without saying that the model is there.
    #[error("the connection to Ollama was lost during the download")]
    Cut,
}

/// One line of the answer of `/api/pull`.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct PullLine {
    status: String,
    error: Option<String>,
    digest: Option<String>,
    total: Option<u64>,
    completed: Option<u64>,
}

/// Bytes of the parts of a model, each announced when its turn comes.
#[derive(Debug, Default)]
struct Parts(HashMap<String, (u64, u64)>);

impl Parts {
    fn update(&mut self, line: PullLine) {
        if let (Some(digest), Some(total)) = (line.digest, line.total) {
            // Left out while nothing of the part has come yet.
            let done = line.completed.unwrap_or(0).min(total);
            self.0.insert(digest, (done, total));
        }
    }

    fn sum(&self) -> (u64, u64) {
        self.0.values().fold((0, 0), |(done, total), part| {
            (done + part.0, total + part.1)
        })
    }
}

/// Have the Ollama at `base_url` download `model`. `on_progress` receives the
/// bytes done and the bytes known so far. Dropping the future stops the
/// download, which Ollama takes up again the next time.
pub async fn pull_model(
    base_url: &str,
    model: &str,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<(), PullError> {
    let unreachable = |error: reqwest::Error| PullError::Unreachable(error.to_string());
    let client = Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .map_err(unreachable)?;
    let server = base_url.trim().trim_end_matches('/');
    let server = server.strip_suffix("/v1").unwrap_or(server);
    let mut response = client
        .post(format!("{server}/api/pull"))
        .json(&json!({ "model": model }))
        .send()
        .await
        .map_err(unreachable)?;
    if !response.status().is_success() {
        return Err(PullError::Failed(refusal(response).await));
    }

    let mut parts = Parts::default();
    let mut pending = Vec::new();
    loop {
        let chunk = response.chunk().await.map_err(|_| PullError::Cut)?;
        let ended = chunk.is_none();
        match chunk {
            Some(bytes) => pending.extend_from_slice(&bytes),
            // The last line may come without its end.
            None => pending.push(b'\n'),
        }
        while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            let Ok(line) = serde_json::from_slice::<PullLine>(&line) else {
                continue;
            };
            if let Some(error) = line.error {
                return Err(PullError::Failed(error));
            }
            if line.status == "success" {
                return Ok(());
            }
            parts.update(line);
            let (done, total) = parts.sum();
            on_progress(done, total);
        }
        if ended {
            return Err(PullError::Cut);
        }
    }
}

/// Why Ollama refused at once.
async fn refusal(response: Response) -> String {
    let status = response.status();
    let line = response.json::<PullLine>().await.unwrap_or_default();
    line.error.unwrap_or_else(|| format!("HTTP {status}"))
}

#[cfg(test)]
mod tests {
    use httpmock::prelude::*;

    use super::*;

    async fn pull(status: u16, body: &str) -> (Result<(), PullError>, Vec<(u64, u64)>) {
        let server = MockServer::start();
        let asked = server.mock(|when, then| {
            when.method(POST)
                .path("/api/pull")
                .json_body(json!({ "model": "m:1" }));
            then.status(status).body(body);
        });
        let mut seen = Vec::new();
        let url = format!("{}/v1/", server.base_url());
        let result = pull_model(&url, "m:1", |done, total| seen.push((done, total))).await;
        asked.assert();
        (result, seen)
    }

    #[tokio::test]
    async fn the_parts_of_a_model_are_added_up() {
        let (result, seen) = pull(
            200,
            r#"{"status":"pulling manifest"}
{"status":"pulling a","digest":"a","total":100}
{"status":"pulling a","digest":"a","total":100,"completed":60}
{"status":"pulling a","digest":"a","total":100,"completed":100}
{"status":"pulling b","digest":"b","total":10,"completed":5}
{"status":"verifying sha256 digest"}
{"status":"success"}"#,
        )
        .await;
        result.unwrap();
        assert_eq!(
            seen,
            [
                (0, 0),
                (0, 100),
                (60, 100),
                (100, 100),
                (105, 110),
                (105, 110)
            ]
        );
    }

    #[tokio::test]
    async fn an_error_is_seen_wherever_it_comes() {
        let failed = |result| match result {
            Err(PullError::Failed(message)) => message,
            other => panic!("{other:?}"),
        };
        let body = "{\"status\":\"pulling manifest\"}\n{\"error\":\"no space left on device\"}\n";
        assert_eq!(failed(pull(200, body).await.0), "no space left on device");
        let body = r#"{"error":"invalid model name"}"#;
        assert_eq!(failed(pull(400, body).await.0), "invalid model name");
        assert!(failed(pull(502, "<html>").await.0).starts_with("HTTP 502"));
        let body = "{\"status\":\"pulling manifest\"}\n";
        assert!(matches!(pull(200, body).await.0, Err(PullError::Cut)));
        let silent = pull_model("http://127.0.0.1:9/v1", "m", |_, _| {}).await;
        assert!(matches!(silent, Err(PullError::Unreachable(_))));
    }
}
