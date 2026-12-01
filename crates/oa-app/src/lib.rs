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
//! - Validation reads the language rules from the metamodel of the
//!   `oa-notation` registry (decision D-07, docs/decisions/0003), the same
//!   registry the renderer draws with.
//! - [`AppInfo`]: the product identity every front end reports.
//!
//! Layering: depends on `oa-render`, `oa-layout`, `oa-notation`, `oa-repo`,
//! `oa-model` and `oa-geom`. It must never depend on a front end.

mod command;
mod edit;
mod error;
mod events;
mod exec;
mod format;
mod history;
mod query;
mod refs;
mod scene;
mod session;
mod timing;
mod view;

/// `true` for the connector types stored as diagram bound Messages:
/// `Sequence` (sequence and timing diagrams) and `Collaboration`
/// (communication diagrams).
pub fn is_message_type(t: &oa_model::ConnectorType) -> bool {
    matches!(
        t,
        oa_model::ConnectorType::Sequence | oa_model::ConnectorType::Collaboration
    )
}

pub use command::{
    AttributePatch, AttributeSpec, Command, ConnectorPatch, DiagramPatch, ElementPatch,
    ElementSpec, End, EndSpec, LayoutSpec, MessageKind, MessageSpec, OperationPatch, OperationSpec,
    PackagePatch, ParameterPatch, ParameterSpec, PartitionSpec, PastedElement, Placement, TagSpec,
    TimelineSpec, TransitionSpec,
};
pub use edit::{
    Arrangement, DiagramDisplayOptions, DiagramOptionsPatch, LinkAppearance, ParameterDisplay,
    ZOrder,
};
pub use error::{AppError, AppResult};
pub use events::{ChangeEvent, Origin, SubscriptionId};
pub use exec::CreatedItem;
pub use history::DEFAULT_HISTORY_LIMIT;
pub use oa_repo::Error as RepoError;
pub use oa_repo::{
    ChangeKind, IntegrityReport, ItemRef, ModelChange, ModelRead, OpenMode, SearchKind, SearchQuery,
};
pub use query::{
    AttributeDetails, ConnectorDetails, ConstraintDetails, Details, DiagramDetails,
    DiagramOverview, ElementDetails, EndDetails, ItemSummary, LinkDetails, LinkedConnector,
    MessageDetails, ObjectDetails, OperationDetails, ParameterDetails, ProjectInfo, Queries,
    RelatedElement, TagDetails, Traverse, TreeNode,
};
pub use refs::{Item, Owner, Ref, Resolver};
pub use scene::{DiagramProjection, stored_label_slot};
pub use session::{Outcome, Session, SessionOptions, Transaction};
pub use view::{BrowserMatch, BrowserNode, DiagramIndex, IndexedLink, IndexedObject, NodeKind};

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

    /// The repository vocabularies and the notation registry name the same
    /// types (decision D-07): every type `oa-model` knows has a metamodel
    /// entry, and every metamodel entry is a type `oa-model` knows.
    #[test]
    fn metamodel_covers_the_model_vocabularies() {
        use oa_model::{ConnectorType, DiagramType, ElementType};
        let registry = oa_notation::NotationRegistry::builtin();
        let m = registry.metamodel();
        for t in ElementType::KNOWN {
            assert!(m.element_type(t.as_str()).is_some(), "element type {t}");
        }
        for t in m.element_types() {
            assert!(!ElementType::parse(&t.name).is_other(), "{}", t.name);
        }
        for t in ConnectorType::KNOWN {
            assert!(m.connector_type(t.as_str()).is_some(), "connector type {t}");
        }
        for t in m.connector_types() {
            assert!(!ConnectorType::parse(&t.name).is_other(), "{}", t.name);
        }
        for t in DiagramType::KNOWN {
            assert!(m.diagram_type(t.as_str()).is_some(), "diagram type {t}");
        }
        for rule in m.connection_rules() {
            assert!(
                !ConnectorType::parse(&rule.connector_type).is_other(),
                "{}",
                rule.connector_type
            );
        }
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
