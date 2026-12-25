//! The answers of the server: JSON, and for an error the code `--json` gives.

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{FromRequest, FromRequestParts};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{json, Value};

use super::server::Site;
use crate::cli::output::{exit, CliError};

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: String,
    details: Option<Value>,
}

pub type Answer = Result<Json<Value>, ApiError>;

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }

    /// What is answered.
    pub fn body(&self) -> Value {
        let mut error = json!({ "code": self.code, "message": self.message });
        if let Some(details) = &self.details {
            error["details"] = details.clone();
        }
        json!({ "error": error })
    }
}

impl Site {
    /// An error of the commands, without the API key if it holds it.
    pub fn refused(&self, error: CliError) -> ApiError {
        let status = match (error.code, error.exit) {
            ("project_not_found" | "unknown_segment" | "unknown_term", _) => StatusCode::NOT_FOUND,
            (_, exit::USAGE) => StatusCode::BAD_REQUEST,
            (_, exit::BUSY | exit::EXPORT_REFUSED) => StatusCode::CONFLICT,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        ApiError {
            status,
            code: error.code,
            message: self.context.ui.masked(&error.message),
            details: error.details.map(|details| *details),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, axum::Json(self.body())).into_response()
    }
}

/// A request that is not what the route expects. The reason is for a developer:
/// the page never sends one.
fn invalid(status: StatusCode, reason: String) -> ApiError {
    let code = match status {
        StatusCode::PAYLOAD_TOO_LARGE => "request_too_large",
        _ => "invalid_input",
    };
    ApiError::new(status, code, reason)
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        invalid(rejection.status(), rejection.body_text())
    }
}

impl From<PathRejection> for ApiError {
    fn from(rejection: PathRejection) -> Self {
        invalid(rejection.status(), rejection.body_text())
    }
}

impl From<QueryRejection> for ApiError {
    fn from(rejection: QueryRejection) -> Self {
        invalid(rejection.status(), rejection.body_text())
    }
}

/// `axum::Json`, whose refusals are answers of this server.
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(ApiError))]
pub struct Json<T>(pub T);

impl<T: serde::Serialize> IntoResponse for Json<T> {
    fn into_response(self) -> Response {
        axum::Json(self.0).into_response()
    }
}

#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(ApiError))]
pub struct Path<T>(pub T);

#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(ApiError))]
pub struct Query<T>(pub T);
