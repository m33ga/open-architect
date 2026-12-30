//! The repository traits: reading, writing inside a transaction, and the
//! repository itself (decision D-03).
//!
//! Errors: every method returns [`crate::Error::NotFound`] when a key does
//! not exist, [`crate::Error::Invalid`] when a request breaks a storage rule,
//! and [`crate::Error::Sqlite`] for storage failures.

#![expect(
    clippy::missing_errors_doc,
    reason = "the module documentation lists the errors every method shares"
)]

use std::collections::HashMap;
use std::path::Path;

use oa_model::codec::Stereotype;
use oa_model::{
    Attribute, AttributeId, Connector, ConnectorId, Constraint, ConstraintOwner, Diagram,
    DiagramId, DiagramLink, DiagramLinkId, DiagramObject, DiagramObjectId, Element, ElementId,
    ElementType, Guid, Operation, OperationId, Package, PackageId, Parameter, StereotypeOwner,
    TagOwner, TaggedValue,
};

use crate::changes::{ChangeSet, ModelChange};
use crate::error::Result;
use crate::integrity::IntegrityReport;
use crate::search::{ProjectStats, SearchHit, SearchQuery};

/// The few fields of an element a tree view shows, read without the rest
/// of the row (see [`ModelRead::package_element_summaries`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementSummary {
    /// Id.
    pub id: ElementId,
    /// GUID.
    pub guid: Guid,
    /// Name.
    pub name: String,
    /// Stored type.
    pub element_type: ElementType,
    /// First stereotype.
    pub stereotype: String,
    /// Scope.
    pub scope: String,
}

impl From<Element> for ElementSummary {
    fn from(e: Element) -> Self {
        Self {
            id: e.id,
            guid: e.guid,
            name: e.name,
            element_type: e.element_type,
            stereotype: e.stereotype,
            scope: e.scope,
        }
    }
}

/// Typed read access to a model.
///
/// Lists are returned in browser order: by stored position (`TPos` or
/// `Pos`), then by name (FR-REPO-207).
pub trait ModelRead {
    /// Counts and root packages of the project.
    fn stats(&self) -> Result<ProjectStats>;

    /// The package with the given id.
    fn package(&self, id: PackageId) -> Result<Package>;
    /// The package with the given GUID.
    fn find_package(&self, guid: &Guid) -> Result<Option<Package>>;
    /// The model root nodes.
    fn root_packages(&self) -> Result<Vec<Package>>;
    /// The packages directly under `parent`.
    fn child_packages(&self, parent: PackageId) -> Result<Vec<Package>>;

    /// The element with the given id.
    fn element(&self, id: ElementId) -> Result<Element>;
    /// The element with the given GUID.
    fn find_element(&self, guid: &Guid) -> Result<Option<Element>>;
    /// The top level elements of a package, excluding package twins.
    fn package_elements(&self, package: PackageId) -> Result<Vec<Element>>;
    /// The elements nested directly under `parent`.
    fn child_elements(&self, parent: ElementId) -> Result<Vec<Element>>;

    /// The attribute with the given id.
    fn attribute(&self, id: AttributeId) -> Result<Attribute>;
    /// The attribute with the given GUID.
    fn find_attribute(&self, guid: &Guid) -> Result<Option<Attribute>>;
    /// The attributes of an element in order.
    fn attributes(&self, owner: ElementId) -> Result<Vec<Attribute>>;
    /// The operation with the given id.
    fn operation(&self, id: OperationId) -> Result<Operation>;
    /// The operation with the given GUID.
    fn find_operation(&self, guid: &Guid) -> Result<Option<Operation>>;
    /// The operations of an element in order.
    fn operations(&self, owner: ElementId) -> Result<Vec<Operation>>;
    /// The parameter with the given GUID.
    fn find_parameter(&self, guid: &Guid) -> Result<Option<Parameter>>;
    /// The parameters of an operation in order.
    fn parameters(&self, operation: OperationId) -> Result<Vec<Parameter>>;

    /// The connector with the given id.
    fn connector(&self, id: ConnectorId) -> Result<Connector>;
    /// The connector with the given GUID.
    fn find_connector(&self, guid: &Guid) -> Result<Option<Connector>>;
    /// The connectors with `element` at either end.
    fn element_connectors(&self, element: ElementId) -> Result<Vec<Connector>>;

    /// The diagram with the given id.
    fn diagram(&self, id: DiagramId) -> Result<Diagram>;
    /// The diagram with the given GUID.
    fn find_diagram(&self, guid: &Guid) -> Result<Option<Diagram>>;
    /// The diagrams owned directly by a package (not by an element in it).
    fn package_diagrams(&self, package: PackageId) -> Result<Vec<Diagram>>;
    /// The child diagrams of an element.
    fn element_diagrams(&self, element: ElementId) -> Result<Vec<Diagram>>;
    /// The diagrams on which `element` is placed.
    fn diagrams_showing(&self, element: ElementId) -> Result<Vec<DiagramId>>;
    /// The top level elements of a package like [`ModelRead::package_elements`],
    /// with only the fields a tree view shows; much faster for packages
    /// with many elements.
    fn package_element_summaries(&self, package: PackageId) -> Result<Vec<ElementSummary>> {
        Ok(self
            .package_elements(package)?
            .into_iter()
            .map(ElementSummary::from)
            .collect())
    }

    /// The number of direct children of a package in the Browser: its
    /// packages, diagrams and top level elements.
    fn package_child_count(&self, package: PackageId) -> Result<usize> {
        Ok(self.child_packages(package)?.len()
            + self.package_diagrams(package)?.len()
            + self.package_elements(package)?.len())
    }

    /// For the top level elements of a package: how many nested elements,
    /// child diagrams, attributes and operations each has, in one pass
    /// (a Browser level of a large package). Elements without any are
    /// absent.
    fn package_element_child_counts(
        &self,
        package: PackageId,
    ) -> Result<HashMap<ElementId, usize>> {
        let mut out = HashMap::new();
        for e in self.package_elements(package)? {
            let n = self.child_elements(e.id)?.len()
                + self.element_diagrams(e.id)?.len()
                + self.attributes(e.id)?.len()
                + self.operations(e.id)?.len();
            if n > 0 {
                out.insert(e.id, n);
            }
        }
        Ok(out)
    }
    /// The diagram object with the given id.
    fn diagram_object(&self, id: DiagramObjectId) -> Result<DiagramObject>;
    /// The objects of a diagram, front most last (descending z-order).
    fn diagram_objects(&self, diagram: DiagramId) -> Result<Vec<DiagramObject>>;
    /// The diagram link with the given id.
    fn diagram_link(&self, id: DiagramLinkId) -> Result<DiagramLink>;
    /// The links of a diagram.
    fn diagram_links(&self, diagram: DiagramId) -> Result<Vec<DiagramLink>>;

    /// The tagged values of an owner in stored order.
    fn tagged_values(&self, owner: &TagOwner) -> Result<Vec<TaggedValue>>;
    /// The stereotypes applied to an owner, in order.
    fn stereotypes(&self, owner: StereotypeOwner) -> Result<Vec<Stereotype>>;
    /// The constraints of an owner.
    fn constraints(&self, owner: ConstraintOwner) -> Result<Vec<Constraint>>;
    /// Every `t_xref` row owned by the item with this GUID, in stored
    /// order (see [`crate::xref`]).
    fn cross_references(&self, client: &Guid) -> Result<Vec<crate::CrossReference>>;

    /// Searches names, aliases and notes (FR-MCP-026).
    fn search(&self, query: &SearchQuery) -> Result<Vec<SearchHit>>;
    /// Runs the project integrity check in report only mode (FR-REPO-105 to
    /// FR-REPO-107, FR-REPO-110).
    fn check_integrity(&self) -> Result<IntegrityReport>;
}

/// Typed write access, available inside a transaction.
///
/// Inserts ignore the id of the value passed in and return the assigned id.
/// Updates write only the columns whose value changed and stamp
/// `ModifiedDate` on packages, elements and diagrams (FR-REPO-163).
/// Deletes remove everything the item owns.
pub trait ModelWrite: ModelRead {
    /// Stores a package and, unless it is a root, its element twin
    /// (FR-REPO-146, FR-REPO-147).
    fn insert_package(&mut self, package: &Package) -> Result<PackageId>;
    /// Updates a package and keeps its twin in sync.
    fn update_package(&mut self, package: &Package) -> Result<()>;
    /// Deletes a package with all its contents.
    fn delete_package(&mut self, id: PackageId) -> Result<()>;

    /// Stores an element.
    fn insert_element(&mut self, element: &Element) -> Result<ElementId>;
    /// Updates an element; moving it moves its nested elements and child
    /// diagrams along, and a package twin keeps its package in sync.
    fn update_element(&mut self, element: &Element) -> Result<()>;
    /// Deletes an element with its features, nested elements, connectors,
    /// child diagrams and placements.
    fn delete_element(&mut self, id: ElementId) -> Result<()>;

    /// Stores an attribute.
    fn insert_attribute(&mut self, attribute: &Attribute) -> Result<AttributeId>;
    /// Updates an attribute.
    fn update_attribute(&mut self, attribute: &Attribute) -> Result<()>;
    /// Deletes an attribute.
    fn delete_attribute(&mut self, id: AttributeId) -> Result<()>;
    /// Stores an operation.
    fn insert_operation(&mut self, operation: &Operation) -> Result<OperationId>;
    /// Updates an operation.
    fn update_operation(&mut self, operation: &Operation) -> Result<()>;
    /// Deletes an operation with its parameters.
    fn delete_operation(&mut self, id: OperationId) -> Result<()>;
    /// Stores a parameter.
    fn insert_parameter(&mut self, parameter: &Parameter) -> Result<()>;
    /// Updates a parameter, found by GUID.
    fn update_parameter(&mut self, parameter: &Parameter) -> Result<()>;
    /// Deletes a parameter.
    fn delete_parameter(&mut self, guid: &Guid) -> Result<()>;

    /// Stores a connector.
    fn insert_connector(&mut self, connector: &Connector) -> Result<ConnectorId>;
    /// Updates a connector.
    fn update_connector(&mut self, connector: &Connector) -> Result<()>;
    /// Deletes a connector with its diagram links.
    fn delete_connector(&mut self, id: ConnectorId) -> Result<()>;

    /// Stores a diagram.
    fn insert_diagram(&mut self, diagram: &Diagram) -> Result<DiagramId>;
    /// Updates a diagram.
    fn update_diagram(&mut self, diagram: &Diagram) -> Result<()>;
    /// Deletes a diagram with its objects and links (not the elements).
    fn delete_diagram(&mut self, id: DiagramId) -> Result<()>;
    /// Places an element on a diagram.
    fn insert_diagram_object(&mut self, object: &DiagramObject) -> Result<DiagramObjectId>;
    /// Updates a placement.
    fn update_diagram_object(&mut self, object: &DiagramObject) -> Result<()>;
    /// Removes a placement.
    fn delete_diagram_object(&mut self, id: DiagramObjectId) -> Result<()>;
    /// Shows a connector on a diagram.
    fn insert_diagram_link(&mut self, link: &DiagramLink) -> Result<DiagramLinkId>;
    /// Updates a link.
    fn update_diagram_link(&mut self, link: &DiagramLink) -> Result<()>;
    /// Removes a link.
    fn delete_diagram_link(&mut self, id: DiagramLinkId) -> Result<()>;

    /// Sets the tag `name` of `owner` to `text` (updating the first tag of
    /// that name or adding one), using the memo convention for long values.
    fn set_tagged_value(&mut self, owner: &TagOwner, name: &str, text: &str) -> Result<()>;
    /// Removes every tag `name` of `owner`. Returns whether one existed.
    fn remove_tagged_value(&mut self, owner: &TagOwner, name: &str) -> Result<bool>;
    /// Replaces the stereotypes of `owner`: the first goes to the owner's
    /// stereotype column, the list to its `t_xref` row (FR-REPO-155).
    fn set_stereotypes(&mut self, owner: StereotypeOwner, stereotypes: &[Stereotype])
    -> Result<()>;
    /// Replaces the partitions of an element (Combined Fragment operands,
    /// State regions): its `Partitions` cross reference, removed when
    /// `partitions` is empty [inferred encoding, see `crate::xref`].
    fn set_partitions(
        &mut self,
        element: ElementId,
        partitions: &[crate::StoredPartition],
    ) -> Result<()>;
    /// Replaces the states and transitions of a timing diagram lifeline,
    /// stored as Enterprise Architect stores them: the states in its
    /// `Partitions` cross reference, the transitions in its `RunState`
    /// (see [`crate::StoredTimeline`]). Removes the `Timeline` record of
    /// Open Architect 0.1.
    fn set_timeline(&mut self, element: ElementId, timeline: &crate::StoredTimeline) -> Result<()>;
    /// Adds or replaces a constraint (same owner, name and kind).
    fn put_constraint(&mut self, constraint: &Constraint) -> Result<()>;
    /// Removes a constraint. Returns whether it existed.
    fn remove_constraint(&mut self, owner: ConstraintOwner, name: &str) -> Result<bool>;

    /// Runs the integrity check in recover mode, fixing what it can
    /// (FR-REPO-106, FR-REPO-108).
    fn recover_integrity(&mut self) -> Result<IntegrityReport>;
}

/// A model repository: read access plus atomic, recorded transactions.
pub trait Repository: ModelRead {
    /// The file or connection this repository was opened from.
    fn location(&self) -> &Path;

    /// `true` when opened read only.
    fn is_read_only(&self) -> bool;

    /// Where the backup copy taken before the first write is, if one was
    /// taken in this session (NFR-027).
    fn backup_path(&self) -> Option<&Path>;

    /// Runs `work` in one transaction. On success the transaction commits
    /// and the recorded change set is returned; on error or panic nothing
    /// is written (NFR-020).
    ///
    /// # Errors
    ///
    /// Returns the error of `work`, or a storage error.
    fn transact(
        &mut self,
        work: &mut dyn FnMut(&mut dyn ModelWrite) -> Result<()>,
    ) -> Result<ChangeSet>;

    /// Applies a recorded change set forward (redo) or in reverse (undo) in
    /// one transaction and returns what changed.
    ///
    /// # Errors
    ///
    /// Fails without writing when the stored rows no longer match.
    fn apply(&mut self, changes: &ChangeSet, reverse: bool) -> Result<Vec<ModelChange>>;
}
