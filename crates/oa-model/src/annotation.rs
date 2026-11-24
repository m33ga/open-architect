//! Tagged values, stereotype owners and constraints attached to model items.

use serde::{Deserialize, Serialize};

use crate::id::{AttributeId, ConnectorId, DiagramId, ElementId, Guid, OperationId, PackageId};

/// The value written in the value column of a tag whose text lives in the
/// notes column (FR-ELM-129).
pub const MEMO: &str = "<memo>";

/// Longest value stored inline; longer values use the memo convention.
pub const MAX_INLINE_TAG_VALUE: usize = 255;

/// The owner of a tagged value, which decides the table it lives in
/// (FR-REPO-154, research section 15).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum TagOwner {
    /// `t_objectproperties`.
    Element(ElementId),
    /// `t_attributetag`.
    Attribute(AttributeId),
    /// `t_operationtag`.
    Operation(OperationId),
    /// `t_connectortag`.
    Connector(ConnectorId),
    /// `t_taggedvalue`, `BaseClass ASSOCIATION_SOURCE`.
    ConnectorSource(ConnectorId),
    /// `t_taggedvalue`, `BaseClass ASSOCIATION_TARGET`.
    ConnectorTarget(ConnectorId),
    /// `t_taggedvalue` keyed by the parameter GUID.
    Parameter(Guid),
}

/// Identity of a tagged value row: integer keys in the per owner tables, a
/// GUID in `t_taggedvalue`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TagId {
    /// `PropertyID` of `t_objectproperties`, `t_attributetag`,
    /// `t_operationtag` or `t_connectortag`.
    Row(i64),
    /// `PropertyID` of `t_taggedvalue`.
    Guid(Guid),
}

/// A tagged value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaggedValue {
    /// Row identity.
    pub id: TagId,
    /// Owner.
    pub owner: TagOwner,
    /// Tag name.
    pub name: String,
    /// Stored value column (`<memo>` for long values).
    pub value: String,
    /// Notes column: memo text or tag notes.
    pub notes: String,
    /// The row's own `ea_guid` (integer keyed tables only).
    pub guid: Option<Guid>,
}

impl TaggedValue {
    /// The effective value: the notes text for memo tags, else the value.
    pub fn text(&self) -> &str {
        if self.value == MEMO {
            &self.notes
        } else {
            &self.value
        }
    }

    /// Stores `text` as the value, using the memo convention when it is
    /// longer than [`MAX_INLINE_TAG_VALUE`] characters.
    pub fn set_text(&mut self, text: &str) {
        if text.chars().count() > MAX_INLINE_TAG_VALUE {
            MEMO.clone_into(&mut self.value);
            text.clone_into(&mut self.notes);
        } else {
            if self.value == MEMO {
                self.notes.clear();
            }
            text.clone_into(&mut self.value);
        }
    }
}

/// An item that can carry stereotypes. The first stereotype is stored in the
/// owner's `Stereotype` column, the full list in a `t_xref` row
/// (FR-REPO-155).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum StereotypeOwner {
    /// An element, `element property`.
    Element(ElementId),
    /// A package, through its element twin.
    Package(PackageId),
    /// An attribute, `attribute property`.
    Attribute(AttributeId),
    /// An operation, `operation property`.
    Operation(OperationId),
    /// A connector, `connector property`.
    Connector(ConnectorId),
    /// A connector source end, `connectorSrcEnd property`.
    ConnectorSource(ConnectorId),
    /// A connector target end, `connectorDestEnd property`.
    ConnectorTarget(ConnectorId),
    /// A diagram, `diagram property`.
    Diagram(DiagramId),
}

/// The owner of a constraint (research section 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum ConstraintOwner {
    /// `t_objectconstraint`.
    Element(ElementId),
    /// `t_attributeconstraints`.
    Attribute(AttributeId),
    /// `t_operationpres` (pre-conditions).
    OperationPre(OperationId),
    /// `t_operationposts` (post-conditions).
    OperationPost(OperationId),
    /// `t_connectorconstraint`.
    Connector(ConnectorId),
}

/// A constraint. Its identity is `(owner, name)` plus, for elements, its type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Constraint {
    /// Owner.
    pub owner: ConstraintOwner,
    /// The constraint text, which is also its key.
    pub name: String,
    /// Constraint type (`Invariant`, `Pre-condition`, `OCL`, ...).
    pub kind: String,
    /// Notes.
    pub notes: String,
    /// Status (elements only).
    pub status: String,
    /// Weight (elements only).
    pub weight: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{MEMO, TagId, TagOwner, TaggedValue};
    use crate::id::ElementId;

    fn tag() -> TaggedValue {
        TaggedValue {
            id: TagId::Row(1),
            owner: TagOwner::Element(ElementId(1)),
            name: "cost".into(),
            value: String::new(),
            notes: String::new(),
            guid: None,
        }
    }

    /// FR-ELM-129: long values use the memo convention.
    #[test]
    fn long_values_are_memos() {
        let mut t = tag();
        let long = "x".repeat(300);
        t.set_text(&long);
        assert_eq!(t.value, MEMO);
        assert_eq!(t.text(), long);
        t.set_text("short");
        assert_eq!(t.value, "short");
        assert_eq!(t.notes, "");
    }
}
