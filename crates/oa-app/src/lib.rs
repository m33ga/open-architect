//! Command layer of Open Architect.
//!
//! Decision D-04: every change to a model is a command object executed here
//! inside a repository transaction, with validation against the notation,
//! undo history, permission checks and change events. The desktop shell, the
//! MCP server and the command line are thin adapters over this crate, so they
//! behave identically.
//!
//! - [`Session`]: a session over an open repository. It executes typed
//!   [`Command`]s alone or as atomic batches with local aliases, records each
//!   as one named undo step, undoes and redoes them, catches panics at the
//!   command boundary (NFR-026) and notifies subscribers with
//!   [`ChangeEvent`]s.
//! - [`Queries`]: typed reads for the front ends (project information, the
//!   package tree, element, connector and diagram details, search and
//!   relationships).
//! - [`Notation`]: the language rules commands are validated against, with the
//!   built-in [`UmlNotation`]; the metamodel registry of `oa-notation` takes
//!   its place later (decision D-07).
//! - [`AppInfo`]: the product identity every front end reports.
//!
//! Layering: depends on `oa-render`, `oa-layout`, `oa-notation`, `oa-repo`,
//! `oa-model` and `oa-geom`. It must never depend on a front end.

// Lower layers this crate builds on (docs/architecture.md section 3). The
// imports keep the declared dependency edges in place until real code uses
// them, so the layering check always sees the intended graph.
use oa_geom as _;
use oa_layout as _;
use oa_notation as _;
use oa_render as _;

mod command;
mod error;
mod events;
mod exec;
mod history;
mod notation;
mod query;
mod refs;
mod session;

pub use command::{
    AttributePatch, AttributeSpec, Command, ConnectorPatch, DiagramPatch, ElementPatch,
    ElementSpec, End, EndSpec, OperationPatch, OperationSpec, PackagePatch, ParameterPatch,
    ParameterSpec, Placement, TagSpec,
};
pub use error::{AppError, AppResult};
pub use events::{ChangeEvent, Origin, SubscriptionId};
pub use exec::CreatedItem;
pub use history::DEFAULT_HISTORY_LIMIT;
pub use notation::{ElementKind, Notation, UmlNotation};
pub use oa_repo::{IntegrityReport, OpenMode, SearchKind, SearchQuery};
pub use query::{
    AttributeDetails, ConnectorDetails, ConstraintDetails, Details, DiagramDetails, ElementDetails,
    EndDetails, ItemSummary, LinkDetails, LinkedConnector, ObjectDetails, OperationDetails,
    ParameterDetails, ProjectInfo, Queries, RelatedElement, TagDetails, Traverse, TreeNode,
};
pub use refs::{Item, Owner, Ref, Resolver};
pub use session::{Outcome, Session, SessionOptions};

/// Product name shown to users.
pub const PRODUCT_NAME: &str = "Open Architect";

/// Identity of the running Open Architect build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppInfo {
    /// Human readable product name.
    pub name: &'static str,
    /// Semantic version of the workspace.
    pub version: &'static str,
}

impl AppInfo {
    /// Returns the identity of this build.
    pub const fn current() -> Self {
        Self {
            name: PRODUCT_NAME,
            version: env!("CARGO_PKG_VERSION"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AppInfo, PRODUCT_NAME};

    #[test]
    fn current_reports_product_name() {
        assert_eq!(AppInfo::current().name, PRODUCT_NAME);
        assert_eq!(PRODUCT_NAME, "Open Architect");
    }

    #[test]
    fn current_reports_a_semantic_version() {
        let version = AppInfo::current().version;
        let parts: Vec<&str> = version.split('.').collect();
        assert_eq!(parts.len(), 3, "version {version} is not MAJOR.MINOR.PATCH");
        for part in parts {
            assert!(
                part.parse::<u64>().is_ok(),
                "version component {part:?} of {version} is not numeric"
            );
        }
    }
}
