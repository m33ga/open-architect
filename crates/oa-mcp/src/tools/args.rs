//! Argument types shared by several tools, with their JSON Schemas and
//! their translation into `oa-app` specifications.
//!
//! Enumerations come from the metamodel vocabularies (FR-MCP-011), so a
//! client sees the valid element, connector and diagram types in the
//! schema itself.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Deserialize;

use oa_app::{AttributeSpec, EndSpec, OperationSpec, ParameterSpec, TagSpec};
use oa_model::{Aggregation, ConnectorType, DiagramType, ElementType, Navigability};
use oa_notation::NotationRegistry;

use crate::error::{ToolError, ToolResult};

/// An element type, by its stored name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub(super) struct ElementTypeName(pub String);

impl JsonSchema for ElementTypeName {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "ElementType".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        let names: Vec<&str> = ElementType::KNOWN.iter().map(ElementType::as_str).collect();
        json_schema!({
            "type": "string",
            "enum": names,
            "description": "Element type. Class diagrams use Class, Interface, Enumeration, \
                DataType, PrimitiveType, Package (via package_create), Note. metamodel_describe \
                lists the types of each diagram type."
        })
    }
}

/// An element type with the subtype and stereotype a UML name implies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ResolvedType {
    /// Stored type.
    pub element_type: ElementType,
    /// Stored subtype (`NType`).
    pub subtype: Option<i64>,
    /// Stereotype the name implies.
    pub stereotype: Option<&'static str>,
}

impl ElementTypeName {
    /// The stored type, subtype and stereotype of the name on a diagram of
    /// stored type `diagram_type` (an Initial node differs between state
    /// machines and activities).
    ///
    /// # Errors
    ///
    /// Fails for a name the metamodel does not know.
    pub(super) fn resolve_on(&self, diagram_type: Option<&str>) -> ToolResult<ResolvedType> {
        let stored = ElementType::parse(self.0.trim());
        if stored.is_other()
            && let Some(a) = oa_notation::element_alias(&self.0, diagram_type)
        {
            return Ok(ResolvedType {
                element_type: ElementType::parse(a.element_type),
                subtype: a.subtype,
                stereotype: a.stereotype,
            });
        }
        Ok(ResolvedType {
            element_type: self.resolve()?,
            subtype: None,
            stereotype: None,
        })
    }

    /// The element type.
    ///
    /// # Errors
    ///
    /// Fails for a name the metamodel does not know, listing close ones.
    pub(super) fn resolve(&self) -> ToolResult<ElementType> {
        let t = ElementType::parse(self.0.trim());
        if !t.is_other() {
            return Ok(t);
        }
        if let Some(a) = oa_notation::element_alias(&self.0, None) {
            return Ok(ElementType::parse(a.element_type));
        }
        // Case-insensitive match, and the friendly "Use Case" spelling.
        let wanted = self.0.trim().replace(' ', "");
        // The UML name of the element the baseline stores as `Sequence`.
        if wanted.eq_ignore_ascii_case("Lifeline") {
            return Ok(ElementType::Sequence);
        }
        if let Some(found) = ElementType::KNOWN
            .iter()
            .find(|k| k.as_str().eq_ignore_ascii_case(&wanted))
        {
            return Ok(found.clone());
        }
        Err(ToolError::new(format!(
            "unknown element type `{}`; use one of the types metamodel_describe lists, for \
             example Class, Interface, Enumeration, DataType, Component, Actor, UseCase or Note",
            self.0
        )))
    }
}

/// The diagram types offered to clients, by the names users know.
pub(super) const DIAGRAM_TYPE_NAMES: &[&str] = &[
    "Class",
    "Object",
    "Package",
    "Component",
    "Composite Structure",
    "Deployment",
    "Use Case",
    "Activity",
    "State Machine",
    "Sequence",
    "Communication",
    "Interaction Overview",
    "Timing",
    "Analysis",
    "Custom",
    "Profile",
];

/// A diagram type, by the name users see (`Class`) or the stored one
/// (`Logical`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub(super) struct DiagramTypeName(pub String);

impl JsonSchema for DiagramTypeName {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "DiagramType".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "enum": DIAGRAM_TYPE_NAMES,
            "description": "Diagram type. The stored names (Logical for Class, Statechart \
                for State Machine, ...) are accepted too; a Profile diagram is a Class \
                diagram."
        })
    }
}

impl DiagramTypeName {
    /// The stored diagram type.
    ///
    /// # Errors
    ///
    /// Fails for an unknown name.
    pub(super) fn resolve(&self, notation: &NotationRegistry) -> ToolResult<DiagramType> {
        // A UML profile is drawn on a class diagram, as in the baseline.
        if matches!(
            self.0.trim().to_ascii_lowercase().as_str(),
            "profile" | "profile diagram"
        ) {
            return Ok(DiagramType::Logical);
        }
        notation
            .metamodel()
            .find_diagram_type(&self.0)
            .map(|t| DiagramType::parse(&t.name))
            .ok_or_else(|| {
                ToolError::new(format!(
                    "unknown diagram type `{}`; use one of: {}",
                    self.0,
                    DIAGRAM_TYPE_NAMES.join(", ")
                ))
            })
    }
}

/// Connector kinds offered besides the stored connector types: toolbox
/// entries that are a stored type with a stereotype or an end property.
const CONNECTOR_ALIASES: &[&str] = &["Composition", "Realization", "Include", "Extend", "Trace"];

/// A connector kind: a stored connector type or one of the toolbox
/// aliases.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub(super) struct ConnectorKindName(pub String);

impl JsonSchema for ConnectorKindName {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "ConnectorKind".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        let mut names: Vec<&str> = CONNECTOR_ALIASES.to_vec();
        names.extend(["Message", "Transition"]);
        names.extend(ConnectorType::KNOWN.iter().map(ConnectorType::as_str));
        json_schema!({
            "type": "string",
            "enum": names,
            "description": "Relationship kind. Generalization: source is the specific \
                element, target the general one. Realization (stored Realisation): source \
                implements the target interface. Aggregation and Composition: source is the \
                part, target the whole (the diamond is drawn at the target). Association: \
                use source_end and target_end for roles and multiplicities. Dependency and \
                Usage: source depends on target. NoteLink joins a Note to an element. \
                Include and Extend join use cases. Message (stored Sequence) is a message                 of a sequence, communication or timing diagram; Transition (stored StateFlow)                 joins states."
        })
    }
}

/// What a connector kind stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ConnectorKindSpec {
    /// Stored connector type.
    pub connector_type: ConnectorType,
    /// Stereotype the kind implies.
    pub stereotype: Option<&'static str>,
    /// Aggregation at the target (whole) end the kind implies.
    pub target_aggregation: Option<Aggregation>,
}

impl ConnectorKindName {
    /// The stored type and the properties the kind implies.
    ///
    /// # Errors
    ///
    /// Fails for an unknown kind.
    pub(super) fn resolve(&self) -> ToolResult<ConnectorKindSpec> {
        let name = self.0.trim();
        let plain = |connector_type| ConnectorKindSpec {
            connector_type,
            stereotype: None,
            target_aggregation: None,
        };
        let lower = name.to_ascii_lowercase();
        let spec = match lower.as_str() {
            "composition" => ConnectorKindSpec {
                connector_type: ConnectorType::Aggregation,
                stereotype: None,
                target_aggregation: Some(Aggregation::Composite),
            },
            "aggregation" => ConnectorKindSpec {
                connector_type: ConnectorType::Aggregation,
                stereotype: None,
                target_aggregation: Some(Aggregation::Shared),
            },
            "realization" | "realisation" | "interfacerealization" => {
                plain(ConnectorType::Realisation)
            }
            "include" | "extend" => ConnectorKindSpec {
                connector_type: ConnectorType::UseCase,
                stereotype: Some(if lower == "include" {
                    "include"
                } else {
                    "extend"
                }),
                target_aggregation: None,
            },
            "message" => plain(ConnectorType::Sequence),
            "transition" => plain(ConnectorType::StateFlow),
            "trace" => ConnectorKindSpec {
                connector_type: ConnectorType::Abstraction,
                stereotype: Some("trace"),
                target_aggregation: None,
            },
            _ => {
                let t = ConnectorType::KNOWN
                    .iter()
                    .find(|k| k.as_str().eq_ignore_ascii_case(name))
                    .cloned()
                    .ok_or_else(|| {
                        ToolError::new(format!(
                            "unknown connector type `{name}`; use Association, Aggregation, \
                             Composition, Generalization, Realization, Dependency, Usage, \
                             NoteLink or another kind from the tool's schema"
                        ))
                    })?;
                plain(t)
            }
        };
        Ok(spec)
    }
}

/// Visibility of a feature or element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum Scope {
    /// `+`.
    Public,
    /// `#`.
    Protected,
    /// `-`.
    Private,
    /// `~`.
    Package,
}

impl Scope {
    /// The stored text.
    pub(super) const fn stored(self) -> &'static str {
        match self {
            Self::Public => "Public",
            Self::Protected => "Protected",
            Self::Private => "Private",
            Self::Package => "Package",
        }
    }
}

/// Parameter direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum ParameterDirection {
    /// Input (default).
    In,
    /// Output.
    Out,
    /// Input and output.
    Inout,
    /// Return value.
    Return,
}

impl ParameterDirection {
    /// The stored text.
    pub(super) const fn stored(self) -> &'static str {
        match self {
            Self::In => "in",
            Self::Out => "out",
            Self::Inout => "inout",
            Self::Return => "return",
        }
    }
}

/// A tagged value.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TagArg {
    /// Tag name.
    pub name: String,
    /// Tag value.
    #[serde(default)]
    pub value: String,
}

impl From<&TagArg> for TagSpec {
    fn from(t: &TagArg) -> Self {
        Self {
            name: t.name.clone(),
            value: t.value.clone(),
        }
    }
}

/// An attribute to create.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AttributeArg {
    /// Name.
    pub name: String,
    /// Type name (`String`, `int`, a class name, ...); `int` when omitted,
    /// except on an Enumeration, where an untyped attribute is a literal
    /// shown by its name only.
    #[serde(default, rename = "type")]
    pub type_name: Option<String>,
    /// Visibility; `private` when omitted.
    #[serde(default)]
    pub scope: Option<Scope>,
    /// Multiplicity such as `0..1`, `1..*` or `*`.
    #[serde(default)]
    pub multiplicity: Option<String>,
    /// Initial value.
    #[serde(default)]
    pub default: Option<String>,
    /// Static (class level) attribute.
    #[serde(default)]
    pub is_static: bool,
    /// An enumeration literal: use for the values of an Enumeration, with
    /// no type.
    #[serde(default)]
    pub is_literal: bool,
    /// Stereotypes.
    #[serde(default)]
    pub stereotypes: Vec<String>,
    /// Notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// Alias for later references in the same batch (`$alias`).
    #[serde(default, rename = "as")]
    pub alias: Option<String>,
}

impl AttributeArg {
    /// The `oa-app` specification.
    pub(super) fn spec(&self) -> AttributeSpec {
        AttributeSpec {
            name: self.name.clone(),
            type_name: self.type_name.clone().unwrap_or_default(),
            classifier: None,
            scope: self.scope.map(|s| s.stored().to_owned()),
            stereotypes: self.stereotypes.clone(),
            default: self.default.clone().unwrap_or_default(),
            is_static: self.is_static,
            is_literal: self.is_literal,
            multiplicity: self.multiplicity.clone(),
            notes: self.notes.clone().unwrap_or_default(),
            local: self.alias.clone(),
        }
    }
}

/// An operation parameter.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ParameterArg {
    /// Name.
    pub name: String,
    /// Type name.
    #[serde(default, rename = "type")]
    pub type_name: Option<String>,
    /// Direction; `in` when omitted.
    #[serde(default)]
    pub direction: Option<ParameterDirection>,
    /// Default value.
    #[serde(default)]
    pub default: Option<String>,
    /// Notes.
    #[serde(default)]
    pub notes: Option<String>,
}

impl ParameterArg {
    /// The `oa-app` specification.
    pub(super) fn spec(&self) -> ParameterSpec {
        ParameterSpec {
            name: self.name.clone(),
            type_name: self.type_name.clone().unwrap_or_default(),
            kind: self.direction.map(|d| d.stored().to_owned()),
            default: self.default.clone().unwrap_or_default(),
            notes: self.notes.clone().unwrap_or_default(),
        }
    }
}

/// An operation to create.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct OperationArg {
    /// Name.
    pub name: String,
    /// Return type; `void` when omitted.
    #[serde(default)]
    pub return_type: Option<String>,
    /// Visibility; `public` when omitted.
    #[serde(default)]
    pub scope: Option<Scope>,
    /// Parameters in order.
    #[serde(default)]
    pub parameters: Vec<ParameterArg>,
    /// Static (class level) operation.
    #[serde(default)]
    pub is_static: bool,
    /// Abstract operation (shown in italics).
    #[serde(default)]
    pub is_abstract: bool,
    /// Stereotypes.
    #[serde(default)]
    pub stereotypes: Vec<String>,
    /// Notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// Alias for later references in the same batch (`$alias`).
    #[serde(default, rename = "as")]
    pub alias: Option<String>,
}

impl OperationArg {
    /// The `oa-app` specification.
    pub(super) fn spec(&self) -> OperationSpec {
        OperationSpec {
            name: self.name.clone(),
            return_type: self.return_type.clone(),
            scope: self.scope.map(|s| s.stored().to_owned()),
            parameters: self.parameters.iter().map(ParameterArg::spec).collect(),
            is_static: self.is_static,
            is_abstract: self.is_abstract,
            stereotypes: self.stereotypes.clone(),
            notes: self.notes.clone().unwrap_or_default(),
            local: self.alias.clone(),
        }
    }
}

/// Navigability of a connector end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum NavigabilityArg {
    /// Navigable: an open arrowhead at this end.
    Navigable,
    /// Not navigable: a cross at this end when shown.
    NonNavigable,
    /// Unspecified: nothing drawn.
    Unspecified,
}

/// Aggregation kind at a connector end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum AggregationArg {
    /// No aggregation.
    None,
    /// Shared aggregation: hollow diamond at this end.
    Shared,
    /// Composition: filled diamond at this end.
    Composite,
}

/// Role properties of a connector end.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct EndArg {
    /// Role name, shown near this end.
    #[serde(default)]
    pub role: Option<String>,
    /// Multiplicity such as `1`, `0..1`, `0..*` or `1..*`, shown near this
    /// end.
    #[serde(default)]
    pub multiplicity: Option<String>,
    /// Navigability of this end.
    #[serde(default)]
    pub navigability: Option<NavigabilityArg>,
    /// Aggregation at this end (the whole). Prefer the Aggregation and
    /// Composition kinds, which set it at the target.
    #[serde(default)]
    pub aggregation: Option<AggregationArg>,
    /// Role visibility.
    #[serde(default)]
    pub access: Option<Scope>,
    /// Ordered collection (`{ordered}`).
    #[serde(default)]
    pub ordered: Option<bool>,
    /// Role notes.
    #[serde(default)]
    pub notes: Option<String>,
}

impl EndArg {
    /// The `oa-app` specification.
    pub(super) fn spec(&self) -> EndSpec {
        EndSpec {
            role: self.role.clone(),
            multiplicity: self.multiplicity.clone(),
            aggregation: self.aggregation.map(|a| match a {
                AggregationArg::None => Aggregation::None,
                AggregationArg::Shared => Aggregation::Shared,
                AggregationArg::Composite => Aggregation::Composite,
            }),
            navigability: self.navigability.map(|n| match n {
                NavigabilityArg::Navigable => Navigability::Navigable,
                NavigabilityArg::NonNavigable => Navigability::NonNavigable,
                NavigabilityArg::Unspecified => Navigability::Unspecified,
            }),
            access: self.access.map(|s| s.stored().to_owned()),
            owned: None,
            ordered: self.ordered,
            notes: self.notes.clone(),
        }
    }
}

/// Connector direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum DirectionArg {
    /// No direction.
    Unspecified,
    /// From source to target.
    SourceToTarget,
    /// From target to source.
    TargetToSource,
    /// Both ways.
    BiDirectional,
}

impl DirectionArg {
    /// The stored direction.
    pub(super) fn stored(self) -> oa_model::Direction {
        match self {
            Self::Unspecified => oa_model::Direction::Unspecified,
            Self::SourceToTarget => oa_model::Direction::SourceToDestination,
            Self::TargetToSource => oa_model::Direction::DestinationToSource,
            Self::BiDirectional => oa_model::Direction::BiDirectional,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ConnectorKindName, DiagramTypeName, ElementTypeName};
    use oa_model::{Aggregation, ConnectorType, DiagramType, ElementType};
    use oa_notation::NotationRegistry;

    #[test]
    fn friendly_names_resolve() {
        assert_eq!(
            ElementTypeName("class".into()).resolve().unwrap(),
            ElementType::Class
        );
        assert_eq!(
            ElementTypeName("Use Case".into()).resolve().unwrap(),
            ElementType::UseCase
        );
        assert!(ElementTypeName("Klass".into()).resolve().is_err());
        let registry = NotationRegistry::builtin();
        assert_eq!(
            DiagramTypeName("Class".into()).resolve(&registry).unwrap(),
            DiagramType::Logical
        );
        assert_eq!(
            DiagramTypeName("Logical".into())
                .resolve(&registry)
                .unwrap(),
            DiagramType::Logical
        );
        let composition = ConnectorKindName("Composition".into()).resolve().unwrap();
        assert_eq!(composition.connector_type, ConnectorType::Aggregation);
        assert_eq!(composition.target_aggregation, Some(Aggregation::Composite));
        assert_eq!(
            ConnectorKindName("Realization".into())
                .resolve()
                .unwrap()
                .connector_type,
            ConnectorType::Realisation
        );
        assert_eq!(
            ConnectorKindName("include".into())
                .resolve()
                .unwrap()
                .stereotype,
            Some("include")
        );
        assert!(ConnectorKindName("Inheritance".into()).resolve().is_err());
    }
}
