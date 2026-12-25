//! Global, multilingual terminology library.
//!
//! The core owns language-neutral persistence and normalization. Engine-owned
//! semantic classification and language-specific morphology live behind
//! dedicated adapters and never leak into this module's repository queries.

pub mod analyzer;
pub mod language;
pub mod manual;
pub mod names;
pub mod normalize;
pub mod renamed;
pub mod repository;
pub mod resolver;
pub mod save;
pub mod scanner;
pub mod service;
pub mod translator;
pub mod types;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum TerminologyError {
    #[error("invalid terminology input: {0}")]
    InvalidInput(String),
    #[error("terminology entry not found: {0}")]
    NotFound(String),
    #[error("terminology analyzer failed: {0}")]
    Analyzer(String),
    /// Worth trying again with fewer terms.
    #[error("the gateway cut the request after its time limit (HTTP 524)")]
    GatewayTimeout,
    /// Not what was shown to the person who changes it: here is what it is now.
    #[error("terminology entry changed in the meantime: {}", .0.id)]
    Changed(Box<types::TerminologyEntryView>),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

pub type Result<T> = std::result::Result<T, TerminologyError>;
