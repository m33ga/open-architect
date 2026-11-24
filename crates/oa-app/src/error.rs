//! Errors of the command layer.

use std::fmt;

/// Why a command, batch, query, undo or redo failed. Commands that fail
/// leave the model unchanged.
#[derive(Debug)]
pub enum AppError {
    /// A referenced item does not exist.
    NotFound(String),
    /// The request breaks a model rule; the message says which and how to
    /// correct it (FR-MCP-012).
    Invalid(String),
    /// The repository failed.
    Repository(oa_repo::Error),
    /// A command panicked; the model was left unchanged (NFR-026).
    Panic(String),
    /// A command of a batch failed; nothing of the batch was applied.
    InBatch {
        /// Zero based position of the failing command.
        index: usize,
        /// Why it failed.
        error: Box<AppError>,
    },
}

impl AppError {
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }

    /// The error without batch position wrappers.
    pub fn root(&self) -> &Self {
        match self {
            Self::InBatch { error, .. } => error.root(),
            other => other,
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(what) => write!(f, "not found: {what}"),
            Self::Invalid(message) => f.write_str(message),
            Self::Repository(e) => e.fmt(f),
            Self::Panic(message) => {
                write!(f, "internal error, the change was not applied: {message}")
            }
            Self::InBatch { index, error } => write!(f, "command {index}: {error}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Repository(e) => Some(e),
            Self::InBatch { error, .. } => Some(error.as_ref()),
            _ => None,
        }
    }
}

impl From<oa_repo::Error> for AppError {
    fn from(value: oa_repo::Error) -> Self {
        match value {
            oa_repo::Error::NotFound { kind, key } => Self::NotFound(format!("{kind} {key}")),
            oa_repo::Error::Invalid(message) => Self::Invalid(message),
            other => Self::Repository(other),
        }
    }
}

/// Result of the command layer.
pub type AppResult<T> = Result<T, AppError>;
