//! The server of the page: one per program, on a thread of its own, on an
//! address only this computer can reach.

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{header, HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::{from_fn_with_state, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::Router;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use super::access::{self, Access, Refused, Session, CONTENT_POLICY};
use super::answer::{Answer, ApiError, Json};
use super::export::Exports;
use super::link::Link;
use super::read::Checks;
use super::{export, names, page, read, write, Target};
use crate::cli::entries::Entry;
use crate::cli::output::{exit, Block, CliError, Mark};
use crate::cli::Context;
use crate::core::segments::Correction;
use crate::state::AppState;

/// More than any line of a game, and little to keep in memory.
const LARGEST_REQUEST: usize = 256 * 1024;
/// How long the requests under way have to end when the server stops.
const LAST_REQUESTS: Duration = Duration::from_secs(2);

/// What the routes share.
pub struct Site {
    pub context: Context,
    pub state: AppState,
    pub link: Arc<Link>,
    pub checks: Checks,
    pub exports: Exports,
    port: u16,
    access: Access,
    /// The last correction of each session, to undo it.
    corrections: Mutex<HashMap<Session, Correction>>,
}

impl Site {
    pub fn corrections(&self) -> std::sync::MutexGuard<'_, HashMap<Session, Correction>> {
        self.corrections
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Server {
    site: Arc<Site>,
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Listen on a free port of this computer, until the value is dropped.
    /// The runtime of the menu stops at each question: this one has its own.
    pub async fn start(context: &Context, link: Arc<Link>) -> Result<Self, CliError> {
        let (stop, stopped) = oneshot::channel();
        let (started, start) = oneshot::channel();
        let context = context.clone();
        let thread = std::thread::Builder::new()
            .name("web-server".to_string())
            .spawn(move || run(context, link, started, stopped))
            .map_err(failed)?;
        let site = start.await.map_err(failed)??;
        Ok(Self {
            site,
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    /// The address of a new page on `target`. Worth one opening, within `life`
    /// if there is one.
    pub fn address(&self, target: Target, life: Option<Duration>) -> String {
        let ticket = self.site.access.ticket(target, life);
        format!("http://127.0.0.1:{}/#{ticket}", self.site.port)
    }

    /// Whether a page was opened since the start.
    pub fn was_opened(&self) -> bool {
        self.site.access.was_entered()
    }

    /// Whether the page is exporting this project.
    pub fn is_exporting(&self, project_id: &str) -> bool {
        self.site.exports.is_running(project_id)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        drop(self.stop.take());
        if self.site.exports.any_running() {
            let context = &self.site.context;
            context.ui.notice_block(Block::Line(
                Mark::Plain,
                context.lang().tr(
                    "Un export lancé depuis la page n'est pas fini : j'attends sa fin. Ctrl+C pour \
                     l'abandonner ; l'ancien zip resterait comme il est.",
                    "An export started from the page is not over: waiting for its end. Ctrl+C to \
                     give it up; the previous zip would stay as it is.",
                ),
            ));
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn failed(error: impl ToString) -> CliError {
    CliError::new(exit::ERROR, "web_failed", error.to_string())
}

/// The thread of the server, from its first request to its last one.
fn run(
    context: Context,
    link: Arc<Link>,
    started: oneshot::Sender<Result<Arc<Site>, CliError>>,
    stopped: oneshot::Receiver<()>,
) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        // A long check, a long export, and the other requests.
        .worker_threads(3)
        .thread_name("web")
        .enable_all()
        .build();
    let runtime = match runtime {
        Ok(runtime) => runtime,
        Err(error) => return drop(started.send(Err(failed(error)))),
    };
    runtime.block_on(async {
        match open(context, link).await {
            Ok((listener, site)) => {
                let router = router(Arc::clone(&site));
                if started.send(Ok(Arc::clone(&site))).is_ok() {
                    serve(listener, router, stopped).await;
                    // What was asked for is done: only the tab may be gone.
                    while site.exports.any_running() {
                        tokio::time::sleep(Duration::from_millis(50)).await;
                    }
                }
            }
            Err(error) => drop(started.send(Err(error))),
        }
    });
    runtime.shutdown_timeout(LAST_REQUESTS);
}

async fn open(context: Context, link: Arc<Link>) -> Result<(TcpListener, Arc<Site>), CliError> {
    let state = context.state().await?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .map_err(failed)?;
    let port = listener.local_addr().map_err(failed)?.port();
    let site = Site {
        context,
        state,
        link,
        checks: Checks::default(),
        exports: Exports::default(),
        port,
        access: Access::default(),
        corrections: Mutex::default(),
    };
    Ok((listener, Arc::new(site)))
}

async fn serve(listener: TcpListener, router: Router, stopped: oneshot::Receiver<()>) {
    let (ending, ended) = oneshot::channel::<()>();
    let server = axum::serve(listener, router).with_graceful_shutdown(async move {
        let _ = stopped.await;
        drop(ending);
    });
    tokio::select! {
        _ = server => {}
        // A tab keeps its connection open: it is not waited for.
        () = async {
            let _ = ended.await;
            tokio::time::sleep(LAST_REQUESTS).await;
        } => {}
    }
}

fn router(site: Arc<Site>) -> Router {
    let project = Router::new()
        .route("/status", get(read::status))
        .route("/files", get(read::files))
        .route("/segments", get(read::segments))
        .route("/terms", get(names::terms).post(names::add))
        .route("/terms/{term}", put(names::correct).delete(names::remove))
        .route("/check", get(read::check))
        .route("/position", put(write::position))
        .route("/export", post(export::export))
        .route("/export/folder", post(export::folder))
        .route("/segments/{segment}/context", get(read::context))
        .route("/segments/{segment}", put(write::correct))
        .route("/segments/{segment}/undo", post(write::undo));
    // Everything here needs a key, even an address that leads nowhere.
    let with_a_key = Router::new()
        .route("/projects", get(read::projects))
        .route("/lines-per-page", put(write::lines_per_page))
        .nest("/projects/{project}", project)
        .fallback(no_route)
        .method_not_allowed_fallback(no_route)
        .layer(from_fn_with_state(Arc::clone(&site), require_key));
    Router::new()
        .route("/api/session", post(enter))
        .nest("/api", with_a_key)
        .fallback(file)
        .method_not_allowed_fallback(no_route)
        .layer(DefaultBodyLimit::max(LARGEST_REQUEST))
        .layer(from_fn_with_state(Arc::clone(&site), guard))
        .with_state(site)
}

/// Around every request: refuse the ones from elsewhere before they are read,
/// and add the policy of the page to every answer.
async fn guard(State(site): State<Arc<Site>>, request: Request, next: Next) -> Response {
    let mut response = match access::check(request.uri(), request.headers(), site.port) {
        Ok(()) => next.run(request).await,
        Err(refused) => {
            let code = match refused {
                Refused::Host => "wrong_host",
                Refused::Origin => "wrong_origin",
            };
            let lang = site.context.lang();
            let message = lang.tr(
                "Cette page ne répond qu'à elle-même.",
                "This page only answers itself.",
            );
            ApiError::new(StatusCode::FORBIDDEN, code, message).into_response()
        }
    };
    const HEADERS: [(HeaderName, &str); 7] = [
        (header::CONTENT_SECURITY_POLICY, CONTENT_POLICY),
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        // Texts of a game, and a page that changes with the program.
        (header::CACHE_CONTROL, "no-store"),
        (
            HeaderName::from_static("cross-origin-resource-policy"),
            "same-origin",
        ),
        (
            HeaderName::from_static("cross-origin-opener-policy"),
            "same-origin",
        ),
    ];
    for (name, value) in HEADERS {
        let value = HeaderValue::from_static(value);
        response.headers_mut().insert(name, value);
    }
    response
}

async fn require_key(
    State(site): State<Arc<Site>>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let session = site.access.session(request.headers()).ok_or_else(|| {
        let message = site.context.lang().tr(
            "Rouvre cette page depuis le terminal.",
            "Open this page again from the terminal.",
        );
        ApiError::new(StatusCode::UNAUTHORIZED, "session_required", message)
    })?;
    request.extensions_mut().insert(session);
    Ok(next.run(request).await)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entering {
    ticket: String,
}

/// `POST /api/session`: a ticket for a key, with what the page must know.
async fn enter(State(site): State<Arc<Site>>, Json(asked): Json<Entering>) -> Answer {
    let lang = site.context.lang();
    let Some((key, target)) = site.access.enter(&asked.ticket) else {
        let message = lang.tr(
            "Cette adresse a déjà servi, ou elle est trop ancienne. Rouvre la page depuis le \
             terminal.",
            "This address was already used, or is too old. Open the page again from the terminal.",
        );
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "ticket_refused",
            message,
        ));
    };
    // The settings also hold the address of the server: only this one is read.
    let theme = site.context.settings().map(|settings| settings.theme);
    let names: serde_json::Map<String, Value> = [
        ("everything", Entry::Everything),
        ("correct", Entry::Correct),
        ("pointedOut", Entry::PointedOut),
        ("names", Entry::Names),
        ("scan", Entry::Scan),
    ]
    .into_iter()
    .map(|(name, entry)| (name.to_string(), json!(entry.named(lang))))
    // A button of the page has the name of the entry.
    .chain([("export".to_string(), json!(Entry::Export.label(lang)))])
    .collect();
    Ok(Json(json!({
        "key": key,
        "language": lang.code(),
        "theme": theme.unwrap_or_else(|_| "dark".to_string()),
        "names": names,
        "target": target,
    })))
}

async fn no_route() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "unknown_route", "unknown route")
}

/// A file of the page.
async fn file(State(site): State<Arc<Site>>, request: Request) -> Response {
    if !matches!(*request.method(), Method::GET | Method::HEAD) {
        return no_route().await.into_response();
    }
    let path = request.uri().path();
    match page::file(path) {
        Some((kind, bytes)) => ([(header::CONTENT_TYPE, kind)], bytes).into_response(),
        None if matches!(path, "/" | "/index.html") => {
            let lang = site.context.lang();
            let title = lang.tr(
                "Ce programme a été compilé sans sa page.",
                "This program was compiled without its page.",
            );
            let command = page::BUILD_COMMAND;
            let page = format!(
                "<!doctype html><meta charset=\"utf-8\"><title>Hoshi2Star</title>\
                 <p>{title}</p><pre>{command}</pre>"
            );
            axum::response::Html(page).into_response()
        }
        None => no_route().await.into_response(),
    }
}
