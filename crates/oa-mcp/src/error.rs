//! Tool errors (FR-MCP-012): returned to the client as tool results with
//! `isError: true` and a message that names the problem and how to fix the
//! call. Protocol errors are left to the SDK for protocol faults.

use std::fmt;

use oa_app::AppError;

/// Why a tool call failed. The message is written for the model calling the
/// tool: it says what is wrong and what to do instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolError(pub String);

impl ToolError {
    /// An error with a message.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    /// Prefixes the message with where it happened.
    #[must_use]
    pub fn context(self, at: impl fmt::Display) -> Self {
        Self(format!("{at}: {}", self.0))
    }
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ToolError {}

fn hint(error: &AppError) -> &'static str {
    match error.root() {
        AppError::NotFound(_) => {
            " Refer to items by GUID (`{...}`), by path (`Model/Package/Element`) or, inside \
             one model_apply or diagram_build call, by `$alias`; use model_search or \
             package_list to find them."
        }
        AppError::Panic(_) => " Nothing was changed; this is a bug, please report it.",
        _ => "",
    }
}

impl From<AppError> for ToolError {
    fn from(error: AppError) -> Self {
        let message = match &error {
            AppError::InBatch { index, error } => {
                format!("operation {index} failed, nothing was changed: {error}")
            }
            other => other.to_string(),
        };
        Self(format!("{message}{}", hint(&error)))
    }
}

/// Result of a tool handler.
pub type ToolResult<T> = Result<T, ToolError>;
