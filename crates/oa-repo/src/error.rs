//! Errors of repository access.

use std::fmt;
use std::path::PathBuf;

/// The kind of model item a lookup was for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    /// A package.
    Package,
    /// An element.
    Element,
    /// An attribute.
    Attribute,
    /// An operation.
    Operation,
    /// A parameter.
    Parameter,
    /// A connector.
    Connector,
    /// A diagram.
    Diagram,
    /// A diagram object.
    DiagramObject,
    /// A diagram link.
    DiagramLink,
    /// A tagged value.
    TaggedValue,
    /// A constraint.
    Constraint,
}

impl fmt::Display for ItemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Package => "package",
            Self::Element => "element",
            Self::Attribute => "attribute",
            Self::Operation => "operation",
            Self::Parameter => "parameter",
            Self::Connector => "connector",
            Self::Diagram => "diagram",
            Self::DiagramObject => "diagram object",
            Self::DiagramLink => "diagram link",
            Self::TaggedValue => "tagged value",
            Self::Constraint => "constraint",
        })
    }
}

/// An error of repository access.
#[derive(Debug)]
pub enum Error {
    /// The SQLite library reported an error.
    Sqlite(rusqlite::Error),
    /// A file system operation failed.
    Io(std::io::Error),
    /// The file is not an EA repository (the core tables are missing).
    NotARepository(PathBuf),
    /// Another process holds the file.
    Locked(PathBuf),
    /// The file to create already exists.
    AlreadyExists(PathBuf),
    /// The repository was opened read only.
    ReadOnly,
    /// No item with the given key exists.
    NotFound {
        /// What was looked up.
        kind: ItemKind,
        /// The key, as text.
        key: String,
    },
    /// The request breaks a storage rule (for example a duplicate parameter
    /// name within an operation).
    Invalid(String),
}

impl Error {
    pub(crate) fn not_found(kind: ItemKind, key: impl fmt::Display) -> Self {
        Self::NotFound {
            kind,
            key: key.to_string(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(e) => write!(f, "database error: {e}"),
            Self::Io(e) => write!(f, "file error: {e}"),
            Self::NotARepository(p) => write!(
                f,
                "{} is not an Open Architect or EA project file (t_package and t_object are missing)",
                p.display()
            ),
            Self::Locked(p) => write!(
                f,
                "{} is in use by another program; close it there or open it read only",
                p.display()
            ),
            Self::AlreadyExists(p) => write!(f, "{} already exists", p.display()),
            Self::ReadOnly => f.write_str("the project is open read only"),
            Self::NotFound { kind, key } => write!(f, "no {kind} with key {key}"),
            Self::Invalid(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(e) => Some(e),
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

/// Result of repository access.
pub type Result<T, E = Error> = std::result::Result<T, E>;
