//! A small OpenAI-compatible server that "translates" whatever it receives.
//!
//! `httpmock` only sends fixed answers; a run needs one that follows the
//! numbered lines of each request.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

pub const MODEL: &str = "mock-model";

/// One translation request, as the server saw it.
#[derive(Clone, Debug)]
pub struct Call {
    pub system: String,
    /// Source texts of the request, placeholders already replaced by tokens.
    pub texts: Vec<String>,
    pub authorization: Option<String>,
}

type StatusRule = Box<dyn Fn(&Call) -> Option<u16> + Send + Sync>;

struct Shared {
    calls: Mutex<Vec<Call>>,
    /// Sources seen so far: the same text always gets the same translation.
    sources: Mutex<Vec<String>>,
    /// Answers imposed by a test, by source text.
    answers: Mutex<HashMap<String, String>>,
    /// The same, for the next request only.
    next_answers: Mutex<HashMap<String, String>>,
    status: Mutex<Option<StatusRule>>,
    delay_ms: AtomicU64,
}

pub struct MockServer {
    port: u16,
    shared: Arc<Shared>,
}

impl MockServer {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let shared = Arc::new(Shared {
            calls: Mutex::default(),
            sources: Mutex::default(),
            answers: Mutex::default(),
            next_answers: Mutex::default(),
            status: Mutex::default(),
            delay_ms: AtomicU64::new(0),
        });
        let served = Arc::clone(&shared);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = Arc::clone(&served);
                std::thread::spawn(move || serve(stream, &shared));
            }
        });
        Self { port, shared }
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/v1", self.port)
    }

    pub fn calls(&self) -> Vec<Call> {
        self.shared.calls.lock().unwrap().clone()
    }

    /// Impose the translation of one source text.
    pub fn answer(&self, source: &str, target: &str) {
        self.shared
            .answers
            .lock()
            .unwrap()
            .insert(source.to_string(), target.to_string());
    }

    /// Impose the translation of one source text the next time it is asked.
    pub fn answer_once(&self, source: &str, target: &str) {
        self.shared
            .next_answers
            .lock()
            .unwrap()
            .insert(source.to_string(), target.to_string());
    }

    /// Time every translation request takes.
    pub fn slow_down(&self, delay: Duration) {
        self.shared
            .delay_ms
            .store(delay.as_millis() as u64, Ordering::SeqCst);
    }

    /// Answer an HTTP error to the requests `rule` picks.
    pub fn fail_when(&self, rule: impl Fn(&Call) -> Option<u16> + Send + Sync + 'static) {
        *self.shared.status.lock().unwrap() = Some(Box::new(rule));
    }
}

fn serve(stream: TcpStream, shared: &Shared) {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let mut length = 0;
    let mut authorization = None;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).unwrap_or(0) == 0 || header.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            match name.to_ascii_lowercase().as_str() {
                "content-length" => length = value.trim().parse().unwrap(),
                "authorization" => authorization = Some(value.trim().to_string()),
                _ => {}
            }
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();

    let (status, answer) = if request_line.starts_with("GET /v1/models") {
        (200, json!({ "data": [{ "id": MODEL }] }))
    } else {
        chat(
            &serde_json::from_slice(&body).unwrap(),
            authorization,
            shared,
        )
    };
    let answer = answer.to_string();
    // The client may be gone (a test that kills the program).
    let _ = write!(
        reader.into_inner(),
        "HTTP/1.1 {status} Mock\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{answer}",
        answer.len()
    );
}

fn chat(request: &Value, authorization: Option<String>, shared: &Shared) -> (u16, Value) {
    let message = |index: usize| request["messages"][index]["content"].as_str().unwrap();
    // Terms of the glossary: one JSON array of `{id, source, …}`.
    let terms: Vec<Value> = message(1)
        .lines()
        .find_map(|line| serde_json::from_str(line).ok())
        .unwrap_or_default();
    let text = |value: &Value| value.as_str().unwrap().to_string();
    let units: Vec<(u64, String)> = message(1)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|unit| Some((unit["id"].as_u64()?, unit["text"].as_str()?.to_string())))
        .collect();
    let call = Call {
        system: message(0).to_string(),
        texts: (units.iter().map(|(_, text)| text.clone()))
            .chain(terms.iter().map(|term| text(&term["source"])))
            .collect(),
        authorization,
    };
    shared.calls.lock().unwrap().push(call.clone());
    std::thread::sleep(Duration::from_millis(
        shared.delay_ms.load(Ordering::SeqCst),
    ));
    if let Some(status) = shared
        .status
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|rule| rule(&call))
    {
        return (status, json!({ "error": "mock" }));
    }

    let translated: Vec<(u64, String)> = units
        .iter()
        .map(|(id, text)| (*id, translate(text, shared)))
        .collect();
    let content = if !terms.is_empty() {
        let items: Vec<Value> = terms
            .iter()
            .map(|term| {
                let target = translate(&text(&term["source"]), shared);
                json!({ "id": term["id"], "target": target, "confidence": 0.9 })
            })
            .collect();
        json!(items).to_string()
    } else if request.get("response_format").is_some() {
        let items: Vec<Value> = translated
            .iter()
            .map(|(id, text)| json!({ "id": id, "text": text }))
            .collect();
        json!({ "translations": items }).to_string()
    } else {
        translated
            .iter()
            .map(|(id, text)| format!("[{id}] {text}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    (
        200,
        json!({ "choices": [{ "message": { "content": content } }] }),
    )
}

/// `Texte 3 ⟦ph_0⟧`: no Japanese left, one number per source, and every token
/// or format specifier of the source kept.
fn translate(source: &str, shared: &Shared) -> String {
    static KEPT: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"⟦[^⟧]*⟧|%\d+").unwrap());
    if let Some(answer) = shared.next_answers.lock().unwrap().remove(source) {
        return answer;
    }
    if let Some(answer) = shared.answers.lock().unwrap().get(source) {
        return answer.clone();
    }
    let mut sources = shared.sources.lock().unwrap();
    let number = sources
        .iter()
        .position(|seen| seen == source)
        .unwrap_or_else(|| {
            sources.push(source.to_string());
            sources.len() - 1
        });
    let kept: String = KEPT
        .find_iter(source)
        .map(|found| format!(" {}", found.as_str()))
        .collect();
    format!("Texte {}{kept}", number + 1)
}
