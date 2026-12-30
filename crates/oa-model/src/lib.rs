//! Domain types and identifiers of an Open Architect model.
//!
//! The types mirror the baseline's repository model (decision D-03): a
//! package tree, elements with features, connectors with two ends, diagrams
//! with placed objects and links, tagged values, stereotypes and constraints.
//! The [`codec`] module holds the typed parsers and writers for every encoded
//! string the repository stores; they round trip byte for byte so that data
//! Open Architect does not change is never rewritten (FR-REPO-144). Mapping
//! to rows stays in `oa-repo`.
//!
//! Layering: depends only on `oa-geom`.

// The domain structs mirror the stored flag columns one to one.
#![allow(
    clippy::struct_excessive_bools,
    reason = "domain structs mirror the stored flag columns"
)]

// Lower layer this crate builds on (docs/architecture.md section 3). Diagram
// geometry here is integer based like the stored format; conversion to
// `oa-geom` happens in the layers that render.
use oa_geom as _;

mod annotation;
pub mod codec;
mod connector;
mod diagram;
mod element;
mod feature;
mod id;
mod package;
mod vocab;

pub use annotation::{
    Constraint, ConstraintOwner, MAX_INLINE_TAG_VALUE, MEMO, StereotypeOwner, TagId, TagOwner,
    TaggedValue,
};
pub use connector::{Aggregation, CachedLabels, Connector, ConnectorEnd, Direction, Navigability};
pub use diagram::{
    DEFAULT_DIAGRAM_PDATA, DEFAULT_SWIMLANES, Diagram, DiagramLink, DiagramObject,
    default_diagram_style,
};
pub use element::{DATASTORE_STEREOTYPE, Element, NO_LANGUAGE};
pub use feature::{Attribute, Operation, Parameter, ParameterKind, parse_parameter_list};
pub use id::{
    AttributeId, ConnectorId, DiagramId, DiagramLinkId, DiagramObjectId, ElementId, Guid,
    InvalidGuid, OperationId, PackageId, new_duid,
};
pub use package::{EA_ZERO_DATE, Package};
pub use vocab::{ConnectorType, DiagramType, ElementType};

/// The tree position (`TPos`) of an item added after siblings at
/// `positions`. Enterprise Architect writes 0, so that the browser sorts new
/// items by name, until the user orders the siblings by hand; after that
/// the new item goes last.
pub fn next_position(positions: impl IntoIterator<Item = i64>) -> i64 {
    match positions.into_iter().max() {
        Some(largest) if largest > 0 => largest + 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::next_position;

    #[test]
    fn new_items_sort_by_name_until_siblings_are_ordered() {
        assert_eq!(next_position([]), 0);
        assert_eq!(next_position([0, 0, 0]), 0);
        assert_eq!(next_position([0, 1, 2]), 3);
    }
}
