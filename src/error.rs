// searchex/src/error.rs

use thiserror::Error;

/// What can go wrong talking to a search backend.
#[derive(Debug, Error)]
pub enum SearchError {
    /// The backend rejected or failed an operation (network, server, I/O).
    #[error("search backend error: {0}")]
    Backend(String),

    /// A document was missing the id field, or an id couldn't be represented.
    #[error("invalid document: {0}")]
    InvalidDocument(String),
}

pub type Result<T> = std::result::Result<T, SearchError>;
