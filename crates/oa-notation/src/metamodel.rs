//! The metamodel half of the notation registry (D-07): element, connector
//! and diagram types by their stored type names, with the language rules
//! that validation, rendering, the toolbox and `metamodel_describe` read.
//!
//! Types are named by the strings the repository stores (`t_object.Object_Type`,
//! `t_connector.Connector_Type`, `t_diagram.Diagram_Type`), so this crate
//! needs no dependency on `oa-model`, and types added later by profiles and
//! MDG technologies are entries of the same tables (docs/decisions/0003).

use oa_geom::Size;

use crate::{ConnectorKind, ElementKind};

/// Broad element categories the language rules are written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementCategory {
    /// Classes, interfaces, data types, components, use cases, actors and
    /// other classifiers.
    Classifier,
    /// Instances: objects, parts, ports, lifelines.
    Instance,
    /// Activity nodes: actions, control nodes, object nodes.
    ActivityNode,
    /// State machine vertices: states and pseudo states.
    StateVertex,
    /// Diagram annotations: notes, text, boundaries, frames.
    Annotation,
    /// The element twin of a package.
    Package,
    /// Anything else (requirements, issues, MDG types).
    Other,
}

impl ElementCategory {
    /// Every category.
    pub const ALL: [Self; 7] = [
        Self::Classifier,
        Self::Instance,
        Self::ActivityNode,
        Self::StateVertex,
        Self::Annotation,
        Self::Package,
        Self::Other,
    ];

    /// `true` when elements of this category may own nested elements.
    /// Annotations own nothing, and a package owns its contents as a
    /// package, not as an element.
    pub const fn can_own_elements(self) -> bool {
        !matches!(self, Self::Annotation | Self::Package)
    }
}

/// A set of element types, given by categories and by type names.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TypeSet {
    /// Every type of these categories belongs to the set.
    pub categories: Vec<ElementCategory>,
    /// These types belong to the set.
    pub types: Vec<String>,
}

impl TypeSet {
    /// A set of named types.
    pub fn types(types: &[&str]) -> Self {
        Self {
            categories: Vec::new(),
            types: types.iter().map(|&t| t.to_owned()).collect(),
        }
    }

    /// A set of categories.
    pub fn categories(categories: &[ElementCategory]) -> Self {
        Self {
            categories: categories.to_vec(),
            types: Vec::new(),
        }
    }

    /// This set extended by named types.
    #[must_use]
    pub fn and_types(mut self, types: &[&str]) -> Self {
        self.types.extend(types.iter().map(|&t| t.to_owned()));
        self
    }

    /// `true` when the type `name` of category `category` is in the set.
    pub fn contains(&self, name: &str, category: ElementCategory) -> bool {
        self.categories.contains(&category) || self.types.iter().any(|t| t == name)
    }
}

/// Where an element type may be nested.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Nesting {
    /// Inside any element that can own elements.
    #[default]
    Anywhere,
    /// Only inside elements of this set.
    Only(TypeSet),
    /// Never inside an element.
    Never,
}

/// One element type of the metamodel.
#[derive(Debug, Clone, PartialEq)]
pub struct MetaElementType {
    /// The stored type name (`t_object.Object_Type`).
    pub name: String,
    /// Category the rules are written in.
    pub category: ElementCategory,
    /// The native notation that draws the type; `None` for types without a
    /// shape yet, which render as [`ElementKind::Placeholder`].
    pub kind: Option<ElementKind>,
    /// Default size of a new diagram object when it differs from the
    /// drawing kind's (Table VIS-T4); `None` takes the kind's size.
    pub default_size: Option<Size>,
    /// The type cannot stand alone in a package and needs an owning
    /// element (ports, pins, exposed interfaces).
    pub needs_owner: bool,
    /// Where the type may be nested.
    pub nesting: Nesting,
    /// Generalization joins types of the same group (FR-UML-357).
    pub generalization_group: Option<u8>,
    /// Notations selected by the stored subtype (`t_object.NType`), such as
    /// the pseudostate kinds of a `StateNode`; other subtypes use `kind`.
    pub subtype_kinds: Vec<(i64, ElementKind)>,
}

/// How the two ends of a connector are constrained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndRule {
    /// The ends are of the same type or of the same generalization group.
    CompatibleClassifiers,
    /// Both ends are in the set.
    Both(TypeSet),
    /// The source is in the set; the target is free.
    Source(TypeSet),
    /// At least one end is in the set.
    Either(TypeSet),
}

/// A connection legality rule (FR-UML-356 to FR-UML-358).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionRule {
    /// The stored connector type the rule applies to.
    pub connector_type: String,
    /// Lower case stereotypes the rule is limited to; empty applies to
    /// every stereotype that no earlier rule claimed.
    pub stereotypes: Vec<String>,
    /// The constraint on the ends.
    pub ends: EndRule,
    /// The rule in words, used in error messages.
    pub description: String,
}

/// One connector type of the metamodel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaConnectorType {
    /// The stored type name (`t_connector.Connector_Type`).
    pub name: String,
    /// The notation that draws it when no stereotype or end property
    /// selects another one; `None` draws a plain line.
    pub kind: Option<ConnectorKind>,
    /// Stereotypes (lower case) that select a different notation, such as
    /// `trace` on a Dependency.
    pub stereotype_kinds: Vec<(String, ConnectorKind)>,
}

impl MetaConnectorType {
    /// The notation for a connector of this type with `stereotype`.
    pub fn kind_for(&self, stereotype: &str) -> Option<ConnectorKind> {
        let stereotype = stereotype.to_ascii_lowercase();
        self.stereotype_kinds
            .iter()
            .find(|(s, _)| *s == stereotype)
            .map(|(_, k)| *k)
            .or(self.kind)
    }
}

/// One diagram type of the metamodel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaDiagramType {
    /// The stored type name (`t_diagram.Diagram_Type`).
    pub name: String,
    /// The name shown to users.
    pub label: String,
    /// The kind abbreviation in the export frame title (FR-VIS-298).
    pub frame_kind: String,
}

/// The toolbox of a diagram type: the element and connector types offered
/// for it, by stored type name, in toolbox order (FR-MCP-029). Other types
/// may still be placed on the diagram; these are the ones the language
/// expects there.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Toolbox {
    /// Element types.
    pub elements: Vec<String>,
    /// Connector types; a stereotype that selects a notation is written
    /// `Type:stereotype` (`UseCase:include`).
    pub connectors: Vec<String>,
}

/// The metamodel tables of the registry.
#[derive(Debug, Clone, Default)]
pub struct Metamodel {
    pub(crate) elements: Vec<MetaElementType>,
    pub(crate) connectors: Vec<MetaConnectorType>,
    pub(crate) diagrams: Vec<MetaDiagramType>,
    pub(crate) rules: Vec<ConnectionRule>,
    pub(crate) toolboxes: Vec<(String, Toolbox)>,
}

impl Metamodel {
    /// An element type by stored name.
    pub fn element_type(&self, name: &str) -> Option<&MetaElementType> {
        self.elements.iter().find(|t| t.name == name)
    }

    /// A connector type by stored name.
    pub fn connector_type(&self, name: &str) -> Option<&MetaConnectorType> {
        self.connectors.iter().find(|t| t.name == name)
    }

    /// A diagram type by stored name.
    pub fn diagram_type(&self, name: &str) -> Option<&MetaDiagramType> {
        self.diagrams.iter().find(|t| t.name == name)
    }

    /// Every element type, in registration order.
    pub fn element_types(&self) -> &[MetaElementType] {
        &self.elements
    }

    /// Every connector type, in registration order.
    pub fn connector_types(&self) -> &[MetaConnectorType] {
        &self.connectors
    }

    /// Every diagram type, in registration order.
    pub fn diagram_types(&self) -> &[MetaDiagramType] {
        &self.diagrams
    }

    /// Every connection rule, in the order they are tried.
    pub fn connection_rules(&self) -> &[ConnectionRule] {
        &self.rules
    }

    /// Registers or replaces an element type.
    pub fn register_element_type(&mut self, def: MetaElementType) {
        match self.elements.iter_mut().find(|t| t.name == def.name) {
            Some(existing) => *existing = def,
            None => self.elements.push(def),
        }
    }

    /// Registers or replaces a connector type.
    pub fn register_connector_type(&mut self, def: MetaConnectorType) {
        match self.connectors.iter_mut().find(|t| t.name == def.name) {
            Some(existing) => *existing = def,
            None => self.connectors.push(def),
        }
    }

    /// Registers or replaces a diagram type.
    pub fn register_diagram_type(&mut self, def: MetaDiagramType) {
        match self.diagrams.iter_mut().find(|t| t.name == def.name) {
            Some(existing) => *existing = def,
            None => self.diagrams.push(def),
        }
    }

    /// The toolbox of a diagram type, by stored name.
    pub fn toolbox(&self, diagram_type: &str) -> Option<&Toolbox> {
        self.toolboxes
            .iter()
            .find(|(name, _)| name == diagram_type)
            .map(|(_, t)| t)
    }

    /// Registers or replaces the toolbox of a diagram type.
    pub fn register_toolbox(&mut self, diagram_type: &str, toolbox: Toolbox) {
        match self
            .toolboxes
            .iter_mut()
            .find(|(name, _)| name == diagram_type)
        {
            Some(existing) => existing.1 = toolbox,
            None => self.toolboxes.push((diagram_type.to_owned(), toolbox)),
        }
    }

    /// A diagram type by stored name or by the name shown to users, in any
    /// case (`Class` finds `Logical`, `use case` finds `Use Case`).
    pub fn find_diagram_type(&self, name: &str) -> Option<&MetaDiagramType> {
        let wanted = name.trim();
        self.diagram_type(wanted).or_else(|| {
            self.diagrams.iter().find(|t| {
                t.name.eq_ignore_ascii_case(wanted)
                    || t.label.eq_ignore_ascii_case(wanted)
                    || format!("{} diagram", t.label).eq_ignore_ascii_case(wanted)
            })
        })
    }

    /// The connection rule that decides whether a connector of
    /// `connector_type` with `stereotype` may join two types, if any.
    pub fn rule_for(&self, connector_type: &str, stereotype: &str) -> Option<&ConnectionRule> {
        let stereotype = stereotype.to_ascii_lowercase();
        self.rules.iter().find(|r| {
            r.connector_type == connector_type
                && (r.stereotypes.is_empty() || r.stereotypes.contains(&stereotype))
        })
    }

    /// Appends a connection rule; earlier rules take precedence.
    pub fn add_connection_rule(&mut self, rule: ConnectionRule) {
        self.rules.push(rule);
    }

    /// The category of an element type; unknown types are
    /// [`ElementCategory::Other`].
    pub fn category(&self, element_type: &str) -> ElementCategory {
        self.element_type(element_type)
            .map_or(ElementCategory::Other, |t| t.category)
    }

    /// The notation that draws an element type.
    pub fn element_kind(&self, element_type: &str) -> ElementKind {
        self.element_type(element_type)
            .and_then(|t| t.kind)
            .unwrap_or(ElementKind::Placeholder)
    }

    /// The notation that draws an element of a stored type and subtype
    /// (`t_object.NType`): a `StateNode` of subtype 11 is a Choice diamond,
    /// an `Event` of subtype 1 a Send Signal pentagon.
    pub fn element_kind_for(&self, element_type: &str, subtype: i64) -> ElementKind {
        let Some(t) = self.element_type(element_type) else {
            return ElementKind::Placeholder;
        };
        t.subtype_kinds
            .iter()
            .find(|(s, _)| *s == subtype)
            .map(|(_, k)| *k)
            .or(t.kind)
            .unwrap_or(ElementKind::Placeholder)
    }

    /// `true` when the type needs an owning element.
    pub fn needs_owner(&self, element_type: &str) -> bool {
        self.element_type(element_type)
            .is_some_and(|t| t.needs_owner)
    }

    /// `true` when an element of type `child` may be nested inside an
    /// element of type `parent`.
    pub fn can_nest(&self, parent: &str, child: &str) -> bool {
        let parent_category = self.category(parent);
        if !parent_category.can_own_elements() {
            return false;
        }
        match self.element_type(child).map(|t| &t.nesting) {
            None | Some(Nesting::Anywhere) => true,
            Some(Nesting::Only(set)) => set.contains(parent, parent_category),
            Some(Nesting::Never) => false,
        }
    }

    /// Checks whether a connector of `connector_type` with `stereotype` may
    /// join elements of the given types under strict syntax (FR-UML-356 to
    /// FR-UML-358). The first rule for the connector type whose stereotype
    /// list matches decides; a connector type without rules joins anything.
    ///
    /// # Errors
    ///
    /// Returns a message naming the rule that forbids the connection.
    pub fn check_connection(
        &self,
        connector_type: &str,
        stereotype: &str,
        source: &str,
        target: &str,
    ) -> Result<(), String> {
        let stereotype = stereotype.to_ascii_lowercase();
        let Some(rule) = self.rules.iter().find(|r| {
            r.connector_type == connector_type
                && (r.stereotypes.is_empty() || r.stereotypes.contains(&stereotype))
        }) else {
            return Ok(());
        };
        let (sc, tc) = (self.category(source), self.category(target));
        let ok = match &rule.ends {
            EndRule::CompatibleClassifiers => {
                source == target || {
                    let group = |t: &str| self.element_type(t).and_then(|d| d.generalization_group);
                    group(source)
                        .zip(group(target))
                        .is_some_and(|(a, b)| a == b)
                }
            }
            EndRule::Both(set) => set.contains(source, sc) && set.contains(target, tc),
            EndRule::Source(set) => set.contains(source, sc),
            EndRule::Either(set) => set.contains(source, sc) || set.contains(target, tc),
        };
        if ok {
            Ok(())
        } else {
            Err(format!(
                "a {connector_type} cannot join {source} to {target} under strict UML syntax: {}",
                rule.description
            ))
        }
    }

    /// The default size of a new diagram object of an element type
    /// (FR-VIS-148).
    pub fn default_size(
        &self,
        element_type: &str,
        kind_size: impl Fn(ElementKind) -> Size,
    ) -> Size {
        match self.element_type(element_type) {
            Some(MetaElementType {
                default_size: Some(size),
                ..
            }) => *size,
            Some(t) => kind_size(t.kind.unwrap_or(ElementKind::Placeholder)),
            None => kind_size(ElementKind::Placeholder),
        }
    }

    /// The built-in UML metamodel (SRS 3.22, Table VIS-T4).
    pub fn uml() -> Self {
        let mut m = Self::default();
        builtin_elements(&mut m);
        builtin_connectors(&mut m);
        builtin_diagrams(&mut m);
        builtin_rules(&mut m);
        builtin_toolboxes(&mut m);
        crate::uml_shapes::assign_notations(&mut m);
        m
    }
}

/// Element rows: stored name, category, drawing kind, size override,
/// generalization group.
type ElementRow = (
    &'static str,
    ElementCategory,
    Option<ElementKind>,
    Option<(f64, f64)>,
    Option<u8>,
);

#[expect(clippy::too_many_lines, reason = "the built-in table is data")]
fn builtin_elements(m: &mut Metamodel) {
    use ElementCategory as C;
    use ElementKind as K;
    // Sizes of types without a native shape follow Table VIS-T4 where it
    // lists them; the others keep the generic rectangle.
    let rows: &[ElementRow] = &[
        ("Action", C::ActivityNode, None, Some((90.0, 50.0)), None),
        ("ActionPin", C::ActivityNode, None, Some((15.0, 15.0)), None),
        (
            "Activity",
            C::Classifier,
            None,
            Some((90.0, 50.0)),
            Some(11),
        ),
        (
            "ActivityParameter",
            C::ActivityNode,
            None,
            Some((15.0, 15.0)),
            None,
        ),
        (
            "ActivityPartition",
            C::ActivityNode,
            None,
            Some((200.0, 100.0)),
            None,
        ),
        ("ActivityRegion", C::ActivityNode, None, None, None),
        ("Actor", C::Classifier, Some(K::Actor), None, Some(4)),
        ("Artifact", C::Classifier, Some(K::Artifact), None, Some(9)),
        ("Association", C::Classifier, None, None, None),
        ("Boundary", C::Annotation, Some(K::Boundary), None, None),
        (
            "CentralBufferNode",
            C::ActivityNode,
            None,
            Some((90.0, 50.0)),
            None,
        ),
        ("Change", C::Other, None, None, None),
        ("Class", C::Classifier, Some(K::Class), None, Some(1)),
        (
            "Collaboration",
            C::Classifier,
            None,
            Some((90.0, 50.0)),
            Some(10),
        ),
        ("CollaborationOccurrence", C::Instance, None, None, None),
        ("Comment", C::Annotation, Some(K::Note), None, None),
        (
            "Component",
            C::Classifier,
            Some(K::Component),
            None,
            Some(5),
        ),
        ("ConditionalNode", C::ActivityNode, None, None, None),
        ("Constraint", C::Annotation, Some(K::Constraint), None, None),
        ("DataStore", C::ActivityNode, None, Some((90.0, 50.0)), None),
        ("DataType", C::Classifier, Some(K::DataType), None, Some(8)),
        ("Decision", C::ActivityNode, None, Some((40.0, 40.0)), None),
        ("Defect", C::Other, None, None, None),
        (
            "DeploymentSpecification",
            C::Classifier,
            Some(K::DeploymentSpecification),
            None,
            Some(9),
        ),
        ("Device", C::Classifier, Some(K::Device), None, Some(6)),
        ("DiagramFrame", C::Annotation, None, None, None),
        ("Entity", C::Classifier, None, Some((50.0, 50.0)), Some(1)),
        ("EntryPoint", C::StateVertex, None, Some((20.0, 20.0)), None),
        (
            "Enumeration",
            C::Classifier,
            Some(K::Enumeration),
            None,
            Some(8),
        ),
        ("Event", C::ActivityNode, None, Some((90.0, 40.0)), None),
        ("ExceptionHandler", C::ActivityNode, None, None, None),
        (
            "ExecutionEnvironment",
            C::Classifier,
            Some(K::ExecutionEnvironment),
            None,
            Some(6),
        ),
        ("ExitPoint", C::StateVertex, None, Some((20.0, 20.0)), None),
        (
            "ExpansionNode",
            C::ActivityNode,
            None,
            Some((15.0, 15.0)),
            None,
        ),
        ("ExpansionRegion", C::ActivityNode, None, None, None),
        ("Feature", C::Other, None, None, None),
        ("GUIElement", C::Other, None, None, None),
        ("InformationItem", C::Classifier, None, None, Some(12)),
        ("Interaction", C::Classifier, None, None, Some(11)),
        (
            "InteractionFragment",
            C::Other,
            None,
            Some((120.0, 80.0)),
            None,
        ),
        (
            "InteractionOccurrence",
            C::Other,
            None,
            Some((120.0, 80.0)),
            None,
        ),
        ("InteractionState", C::Other, None, Some((80.0, 30.0)), None),
        (
            "Interface",
            C::Classifier,
            Some(K::Interface),
            None,
            Some(2),
        ),
        (
            "InterruptibleActivityRegion",
            C::ActivityNode,
            None,
            Some((100.0, 100.0)),
            None,
        ),
        ("Issue", C::Other, None, None, None),
        ("Label", C::Annotation, Some(K::Text), None, None),
        ("LoopNode", C::ActivityNode, None, None, None),
        ("MergeNode", C::ActivityNode, None, Some((40.0, 40.0)), None),
        (
            "MessageEndpoint",
            C::Instance,
            None,
            Some((10.0, 10.0)),
            None,
        ),
        ("Node", C::Classifier, Some(K::Node), None, Some(6)),
        ("Note", C::Annotation, Some(K::Note), None, None),
        ("Object", C::Instance, Some(K::Object), None, None),
        (
            "ObjectNode",
            C::ActivityNode,
            None,
            Some((90.0, 50.0)),
            None,
        ),
        ("Package", C::Package, Some(K::Package), None, None),
        ("Parameter", C::ActivityNode, None, Some((15.0, 15.0)), None),
        ("Part", C::Instance, None, Some((90.0, 30.0)), None),
        ("Port", C::Instance, None, Some((15.0, 15.0)), None),
        (
            "PrimitiveType",
            C::Classifier,
            Some(K::PrimitiveType),
            None,
            Some(8),
        ),
        ("ProtocolStateMachine", C::Classifier, None, None, Some(11)),
        (
            "ProvidedInterface",
            C::Instance,
            None,
            Some((15.0, 15.0)),
            None,
        ),
        ("Region", C::StateVertex, None, None, None),
        ("Report", C::Other, None, None, None),
        (
            "RequiredInterface",
            C::Instance,
            None,
            Some((15.0, 15.0)),
            None,
        ),
        (
            "Requirement",
            C::Other,
            Some(K::Requirement),
            None,
            Some(13),
        ),
        ("Risk", C::Other, None, None, None),
        ("Screen", C::Other, None, None, None),
        ("Sequence", C::Instance, None, Some((90.0, 50.0)), None),
        ("Signal", C::Classifier, Some(K::Signal), None, Some(7)),
        ("State", C::StateVertex, None, Some((90.0, 60.0)), None),
        (
            "StateMachine",
            C::Classifier,
            None,
            Some((90.0, 60.0)),
            Some(11),
        ),
        ("StateNode", C::StateVertex, None, Some((20.0, 20.0)), None),
        (
            "Synchronization",
            C::ActivityNode,
            None,
            Some((100.0, 6.0)),
            None,
        ),
        ("Task", C::Other, None, None, None),
        ("Test", C::Other, None, None, None),
        ("Text", C::Annotation, Some(K::Text), None, None),
        ("TimeLine", C::Instance, None, None, None),
        ("Trigger", C::Other, None, None, None),
        ("UMLDiagram", C::Annotation, None, None, None),
        ("UseCase", C::Classifier, Some(K::UseCase), None, Some(3)),
        ("User", C::Other, None, None, None),
        ("EmbeddedElement", C::Other, None, None, None),
        ("ProxyConnector", C::Other, None, None, None),
    ];
    for &(name, category, kind, size, group) in rows {
        m.register_element_type(MetaElementType {
            name: name.to_owned(),
            category,
            kind,
            default_size: size.map(|(w, h)| Size::new(w, h)),
            needs_owner: false,
            nesting: Nesting::Anywhere,
            generalization_group: group,
            subtype_kinds: Vec::new(),
        });
    }
    let owned = |m: &mut Metamodel, name: &str, nesting: Nesting| {
        if let Some(t) = m.elements.iter_mut().find(|t| t.name == name) {
            t.needs_owner = true;
            t.nesting = nesting;
        }
    };
    owned(
        m,
        "Port",
        Nesting::Only(TypeSet::categories(&[C::Classifier, C::Instance])),
    );
    owned(
        m,
        "ActionPin",
        Nesting::Only(TypeSet::types(&["Action", "Activity"])),
    );
    for name in ["ProvidedInterface", "RequiredInterface"] {
        owned(
            m,
            name,
            Nesting::Only(TypeSet::types(&["Class", "Component", "Part", "Port"])),
        );
    }
    if let Some(t) = m.elements.iter_mut().find(|t| t.name == "Package") {
        t.nesting = Nesting::Never;
    }
}

/// Connector rows: stored name, default notation, notation by stereotype.
type ConnectorRow = (
    &'static str,
    Option<ConnectorKind>,
    &'static [(&'static str, ConnectorKind)],
);

fn builtin_connectors(m: &mut Metamodel) {
    use ConnectorKind as K;
    let rows: &[ConnectorRow] = &[
        ("Abstraction", Some(K::Abstraction), &[("trace", K::Trace)]),
        ("Aggregation", Some(K::Aggregation), &[]),
        ("Assembly", None, &[]),
        ("Association", Some(K::Association), &[]),
        ("Collaboration", Some(K::Association), &[]),
        ("CommunicationPath", Some(K::CommunicationPath), &[]),
        ("Connector", Some(K::Association), &[]),
        ("ControlFlow", Some(K::Flow), &[]),
        ("Delegate", Some(K::Delegate), &[]),
        (
            "Dependency",
            Some(K::Dependency),
            &[
                ("trace", K::Trace),
                ("use", K::Usage),
                ("abstraction", K::Abstraction),
            ],
        ),
        ("Deployment", Some(K::Deployment), &[]),
        ("ERLink", Some(K::Association), &[]),
        ("Extension", Some(K::Extension), &[]),
        ("Generalization", Some(K::Generalization), &[]),
        ("InformationFlow", Some(K::InformationFlow), &[]),
        ("Instantiation", Some(K::Dependency), &[]),
        ("InterruptFlow", Some(K::Flow), &[]),
        ("Manifest", Some(K::Manifest), &[]),
        ("Nesting", Some(K::Nesting), &[]),
        ("NoteLink", Some(K::NoteLink), &[]),
        ("ObjectFlow", Some(K::Flow), &[]),
        (
            "Package",
            Some(K::PackageImport),
            &[("import", K::PackageImport), ("merge", K::PackageMerge)],
        ),
        ("ProtocolConformance", None, &[]),
        ("ProtocolTransition", Some(K::Flow), &[]),
        ("Realisation", Some(K::Realization), &[]),
        ("Sequence", None, &[]),
        ("StateFlow", Some(K::Flow), &[]),
        ("Substitution", Some(K::Dependency), &[]),
        ("Usage", Some(K::Usage), &[]),
        (
            "UseCase",
            Some(K::Use),
            &[("include", K::Include), ("extend", K::Extend)],
        ),
    ];
    for &(name, kind, stereotypes) in rows {
        m.register_connector_type(MetaConnectorType {
            name: name.to_owned(),
            kind,
            stereotype_kinds: stereotypes
                .iter()
                .map(|&(s, k)| (s.to_owned(), k))
                .collect(),
        });
    }
}

fn builtin_diagrams(m: &mut Metamodel) {
    // FR-VIS-298: the keywords of Enterprise Architect 17.2's saved
    // images; Analysis is inferred.
    for (name, label, frame) in [
        ("Activity", "Activity", "act"),
        ("Analysis", "Analysis", "analysis"),
        ("Collaboration", "Communication", "sd"),
        ("Component", "Component", "cmp"),
        (
            "CompositeStructure",
            "Composite Structure",
            "composite structure",
        ),
        ("Custom", "Custom", "custom"),
        ("Deployment", "Deployment", "deployment"),
        ("InteractionOverview", "Interaction Overview", "sd"),
        ("Logical", "Class", "class"),
        ("Object", "Object", "object"),
        ("Package", "Package", "pkg"),
        ("Sequence", "Sequence", "sd"),
        ("Statechart", "State Machine", "stm"),
        ("Timing", "Timing", "sd"),
        ("Use Case", "Use Case", "uc"),
    ] {
        m.register_diagram_type(MetaDiagramType {
            name: name.to_owned(),
            label: label.to_owned(),
            frame_kind: frame.to_owned(),
        });
    }
}

/// Toolboxes of the built-in diagram types, from the UML diagram kinds
/// (SRS chapter 3).
#[expect(clippy::too_many_lines, reason = "the built-in toolbox table is data")]
fn builtin_toolboxes(m: &mut Metamodel) {
    const ANNOTATIONS: &[&str] = &["Note", "Text", "Boundary"];
    let rows: &[(&str, &[&str], &[&str])] = &[
        (
            "Logical",
            &[
                "Class",
                "Interface",
                "Enumeration",
                "DataType",
                "PrimitiveType",
                "Signal",
                "Package",
                "Object",
                "Constraint",
            ],
            &[
                "Association",
                "Aggregation",
                "Generalization",
                "Realisation",
                "Dependency",
                "Usage",
                "Abstraction",
                "Nesting",
                "InformationFlow",
                "Extension",
                "NoteLink",
            ],
        ),
        (
            "Object",
            &["Object", "Class", "Interface", "Package"],
            &["Association", "Dependency", "Instantiation", "NoteLink"],
        ),
        (
            "Package",
            &["Package", "Class", "Interface"],
            &[
                "Package:import",
                "Package:merge",
                "Dependency",
                "Nesting",
                "NoteLink",
            ],
        ),
        (
            "Component",
            &[
                "Component",
                "Interface",
                "Port",
                "ProvidedInterface",
                "RequiredInterface",
                "Artifact",
                "Class",
                "Package",
            ],
            &[
                "Assembly",
                "Delegate",
                "Realisation",
                "Usage",
                "Dependency",
                "Association",
                "InformationFlow",
                "NoteLink",
            ],
        ),
        (
            "CompositeStructure",
            &[
                "Class",
                "Part",
                "Port",
                "Interface",
                "Collaboration",
                "CollaborationOccurrence",
            ],
            &[
                "Connector",
                "Delegate",
                "Assembly",
                "Dependency",
                "Realisation",
                "NoteLink",
            ],
        ),
        (
            "Deployment",
            &[
                "Node",
                "Device",
                "ExecutionEnvironment",
                "Artifact",
                "DeploymentSpecification",
                "Component",
            ],
            &[
                "CommunicationPath",
                "Deployment",
                "Manifest",
                "Dependency",
                "Association",
                "NoteLink",
            ],
        ),
        (
            "Use Case",
            &["Actor", "UseCase", "Package"],
            &[
                "Association",
                "UseCase:include",
                "UseCase:extend",
                "Generalization",
                "Dependency",
                "Realisation",
                "NoteLink",
            ],
        ),
        (
            "Activity",
            &[
                "Activity",
                "Action",
                "ActivityPartition",
                "Decision",
                "MergeNode",
                "Synchronization",
                "StateNode",
                "ObjectNode",
                "CentralBufferNode",
                "DataStore",
                "ActionPin",
                "ActivityParameter",
                "ExpansionRegion",
                "InterruptibleActivityRegion",
            ],
            &["ControlFlow", "ObjectFlow", "InterruptFlow", "NoteLink"],
        ),
        (
            "Statechart",
            &[
                "State",
                "StateNode",
                "StateMachine",
                "EntryPoint",
                "ExitPoint",
                "Synchronization",
            ],
            &["StateFlow", "NoteLink"],
        ),
        (
            "Sequence",
            &[
                "Sequence",
                "Actor",
                "InteractionFragment",
                "InteractionOccurrence",
                "MessageEndpoint",
            ],
            &["Sequence", "NoteLink"],
        ),
        (
            "Collaboration",
            &["Object", "Actor", "Sequence"],
            &["Collaboration", "Association", "NoteLink"],
        ),
        (
            "InteractionOverview",
            &[
                "Interaction",
                "InteractionOccurrence",
                "Decision",
                "MergeNode",
                "Synchronization",
                "StateNode",
            ],
            &["ControlFlow", "NoteLink"],
        ),
        ("Timing", &["TimeLine", "Actor"], &["Sequence", "NoteLink"]),
        (
            "Analysis",
            &[
                "Class",
                "Activity",
                "Action",
                "Object",
                "Requirement",
                "Actor",
            ],
            &[
                "InformationFlow",
                "Dependency",
                "Association",
                "ControlFlow",
                "ObjectFlow",
                "NoteLink",
            ],
        ),
        (
            "Custom",
            &[
                "Requirement",
                "Feature",
                "Issue",
                "Change",
                "Defect",
                "Risk",
                "Class",
            ],
            &[
                "Realisation",
                "Dependency",
                "Abstraction:trace",
                "Aggregation",
                "Association",
                "NoteLink",
            ],
        ),
    ];
    for &(diagram, elements, connectors) in rows {
        m.register_toolbox(
            diagram,
            Toolbox {
                elements: elements
                    .iter()
                    .chain(ANNOTATIONS)
                    .map(|&t| t.to_owned())
                    .collect(),
                connectors: connectors.iter().map(|&t| t.to_owned()).collect(),
            },
        );
    }
}

#[expect(clippy::too_many_lines, reason = "the built-in rule table is data")]
fn builtin_rules(m: &mut Metamodel) {
    use ElementCategory as C;
    let rule =
        |m: &mut Metamodel, types: &[&str], stereotypes: &[&str], ends: EndRule, text: &str| {
            for t in types {
                m.add_connection_rule(ConnectionRule {
                    connector_type: (*t).to_owned(),
                    stereotypes: stereotypes.iter().map(|&s| s.to_owned()).collect(),
                    ends: ends.clone(),
                    description: text.to_owned(),
                });
            }
        };
    rule(
        m,
        &["Generalization"],
        &[],
        EndRule::CompatibleClassifiers,
        "Generalization joins classifiers of compatible kinds (FR-UML-357)",
    );
    rule(
        m,
        &["UseCase"],
        &["include", "extend"],
        EndRule::Both(TypeSet::types(&["UseCase"])),
        "Include and Extend join Use Cases only",
    );
    rule(
        m,
        &["StateFlow", "ProtocolTransition"],
        &[],
        EndRule::Both(TypeSet::categories(&[C::StateVertex])),
        "Transitions join state machine vertices only",
    );
    // Initial and final nodes are stored as StateNode.
    rule(
        m,
        &["ControlFlow", "InterruptFlow"],
        &[],
        EndRule::Both(TypeSet::categories(&[C::ActivityNode]).and_types(&[
            "StateNode",
            "Activity",
            "Interaction",
            "InteractionOccurrence",
        ])),
        "flows join activity nodes only",
    );
    rule(
        m,
        &["ObjectFlow"],
        &[],
        EndRule::Both(
            TypeSet::categories(&[C::ActivityNode, C::StateVertex])
                .and_types(&["Activity", "Object"]),
        ),
        "Object Flows join activity nodes, States and Objects",
    );
    rule(
        m,
        &["Sequence"],
        &[],
        EndRule::Both(TypeSet::types(&[
            "Sequence",
            "Actor",
            "Object",
            "Part",
            "MessageEndpoint",
            "InteractionFragment",
            "InteractionOccurrence",
            "TimeLine",
            "Boundary",
        ])),
        "Messages join Lifelines, Actors, Gates and Endpoints",
    );
    rule(
        m,
        &["Assembly"],
        &[],
        EndRule::Both(TypeSet::types(&[
            "Interface",
            "ProvidedInterface",
            "RequiredInterface",
            "Port",
        ])),
        "Assembly joins interfaces or Ports",
    );
    rule(
        m,
        &["Delegate"],
        &[],
        EndRule::Both(TypeSet::types(&[
            "Port",
            "Part",
            "Interface",
            "ProvidedInterface",
            "RequiredInterface",
        ])),
        "Delegate joins Ports, Parts or interfaces",
    );
    rule(
        m,
        &["Deployment", "Manifest"],
        &[],
        EndRule::Source(TypeSet::types(&["Artifact", "DeploymentSpecification"])),
        "Deployment and Manifest start at an Artifact",
    );
    rule(
        m,
        &["Package"],
        &[],
        EndRule::Both(TypeSet::types(&["Package"])),
        "Package Import and Merge join Packages",
    );
    rule(
        m,
        &["CommunicationPath"],
        &[],
        EndRule::Both(TypeSet::types(&[
            "Node",
            "Device",
            "ExecutionEnvironment",
            "Object",
            "Part",
        ])),
        "Communication Paths join deployment targets",
    );
    rule(
        m,
        &["Extension"],
        &[],
        EndRule::Source(TypeSet::types(&["Class"])),
        "Extension starts at a Stereotype",
    );
    rule(
        m,
        &["Association", "Aggregation", "Collaboration"],
        &[],
        EndRule::Both(TypeSet::categories(&[C::Classifier, C::Instance, C::Other])),
        "Associations join classifiers or instances",
    );
    rule(
        m,
        &["NoteLink"],
        &[],
        EndRule::Either(TypeSet::categories(&[C::Annotation])),
        "a Note Link needs a Note, Text or Constraint at one end",
    );
    rule(
        m,
        &["Dependency"],
        &["represents", "occurrence"],
        EndRule::Source(TypeSet::types(&[
            "Collaboration",
            "CollaborationOccurrence",
        ])),
        "Represents and Occurrence start at a Collaboration or Collaboration Use",
    );
    let semantic: Vec<ElementCategory> =
        C::ALL.into_iter().filter(|c| *c != C::Annotation).collect();
    rule(
        m,
        &[
            "Dependency",
            "Abstraction",
            "Realisation",
            "Usage",
            "Substitution",
            "InformationFlow",
            "Nesting",
            "Instantiation",
            "UseCase",
        ],
        &[],
        EndRule::Both(TypeSet::categories(&semantic)),
        "relationships join model elements, not annotations",
    );
}

#[cfg(test)]
mod tests {
    use super::{ElementCategory, Metamodel};
    use crate::{ConnectorKind, ElementKind};

    fn legal(c: &str, s: &str, a: &str, b: &str) -> bool {
        Metamodel::uml().check_connection(c, s, a, b).is_ok()
    }

    /// FR-UML-357: a legal and an illegal pair for each rule.
    #[test]
    fn fr_uml_357_connector_legality_table() {
        assert!(legal("Generalization", "", "Class", "Class"));
        assert!(!legal("Generalization", "", "UseCase", "Class"));
        assert!(legal("Generalization", "", "Class", "Entity"));
        assert!(legal("UseCase", "include", "UseCase", "UseCase"));
        assert!(!legal("UseCase", "Extend", "Actor", "UseCase"));
        assert!(legal("StateFlow", "", "State", "StateNode"));
        assert!(!legal("StateFlow", "", "Class", "Class"));
        assert!(legal("ControlFlow", "", "Action", "Decision"));
        assert!(!legal("ControlFlow", "", "Class", "Action"));
        assert!(legal("Sequence", "", "Sequence", "Actor"));
        assert!(!legal("Sequence", "", "Class", "Sequence"));
        assert!(legal("Assembly", "", "Port", "Interface"));
        assert!(!legal("Assembly", "", "Class", "Port"));
        assert!(legal("Delegate", "", "Port", "Part"));
        assert!(!legal("Delegate", "", "Actor", "Part"));
        assert!(legal("Deployment", "", "Artifact", "Node"));
        assert!(!legal("Manifest", "", "Class", "Artifact"));
        assert!(legal("Package", "import", "Package", "Package"));
        assert!(!legal("Package", "merge", "Class", "Package"));
        assert!(legal("CommunicationPath", "", "Node", "Device"));
        assert!(!legal("CommunicationPath", "", "Class", "Node"));
        assert!(legal("Dependency", "represents", "Collaboration", "Class"));
        assert!(!legal("Dependency", "occurrence", "Class", "Class"));
    }

    /// FR-UML-358: general relationships join any non annotation elements.
    #[test]
    fn fr_uml_358_general_relationships() {
        for c in [
            "Dependency",
            "Abstraction",
            "Realisation",
            "Usage",
            "InformationFlow",
        ] {
            assert!(legal(c, "", "Requirement", "Requirement"), "{c}");
            assert!(!legal(c, "", "Note", "Class"), "{c}");
        }
        assert!(legal("Association", "", "Class", "Object"));
        assert!(!legal("Association", "", "Action", "Class"));
        assert!(legal("NoteLink", "", "Note", "Class"));
        assert!(!legal("NoteLink", "", "Class", "Class"));
        assert!(
            legal("ArchiMate_Flow", "", "Note", "Class"),
            "no rule, no limit"
        );
        let message = Metamodel::uml()
            .check_connection("NoteLink", "", "Class", "Class")
            .unwrap_err();
        assert!(message.contains("Note Link"), "{message}");
    }

    #[test]
    fn ownership_rules() {
        let m = Metamodel::uml();
        assert!(m.can_nest("Class", "Class"));
        assert!(m.can_nest("Class", "Port"));
        assert!(!m.can_nest("Note", "Class"));
        assert!(!m.can_nest("Component", "Package"));
        assert!(!m.can_nest("Actor", "ActionPin"));
        assert!(m.can_nest("Action", "ActionPin"));
        assert!(m.needs_owner("Port"));
        assert!(!m.needs_owner("Class"));
        assert!(!m.needs_owner("Unknown_Type"));
        assert_eq!(m.category("Unknown_Type"), ElementCategory::Other);
    }

    #[test]
    fn types_map_to_their_notation() {
        let m = Metamodel::uml();
        assert_eq!(m.element_kind("Class"), ElementKind::Class);
        assert_eq!(m.element_kind("Action"), ElementKind::Action);
        assert_eq!(m.element_kind("Screen"), ElementKind::Placeholder);
        assert_eq!(m.element_kind_for("StateNode", 11), ElementKind::Decision);
        assert_eq!(m.element_kind_for("StateNode", 100), ElementKind::Initial);
        assert_eq!(m.element_kind_for("Event", 0), ElementKind::SendSignal);
        assert_eq!(m.element_kind_for("Event", 1), ElementKind::AcceptEvent);
        assert_eq!(m.element_kind("ArchiMate_Actor"), ElementKind::Placeholder);
        let dep = m.connector_type("Dependency").unwrap();
        assert_eq!(dep.kind_for(""), Some(ConnectorKind::Dependency));
        assert_eq!(dep.kind_for("Trace"), Some(ConnectorKind::Trace));
        assert_eq!(m.diagram_type("Logical").unwrap().frame_kind, "class");
        assert_eq!(m.diagram_type("Use Case").unwrap().frame_kind, "uc");
    }

    /// FR-MCP-029: every diagram type has a toolbox naming registered types
    /// only, and the class diagram offers what a class diagram needs.
    #[test]
    fn fr_mcp_029_toolboxes_name_registered_types() {
        let m = Metamodel::uml();
        for d in m.diagram_types() {
            let toolbox = m.toolbox(&d.name).unwrap_or_else(|| panic!("{}", d.name));
            for e in &toolbox.elements {
                assert!(m.element_type(e).is_some(), "{}: {e}", d.name);
            }
            for c in &toolbox.connectors {
                let name = c.split(':').next().unwrap_or_default();
                assert!(m.connector_type(name).is_some(), "{}: {c}", d.name);
            }
        }
        let class = m.toolbox("Logical").unwrap();
        for e in ["Class", "Interface", "Enumeration", "Note"] {
            assert!(class.elements.iter().any(|t| t == e), "{e}");
        }
        assert!(class.connectors.iter().any(|t| t == "Generalization"));
        assert_eq!(m.find_diagram_type("class").unwrap().name, "Logical");
        assert_eq!(
            m.find_diagram_type("Use Case diagram").unwrap().name,
            "Use Case"
        );
        assert_eq!(
            m.find_diagram_type("State Machine").unwrap().name,
            "Statechart"
        );
        assert!(m.find_diagram_type("Flowchart").is_none());
        assert_eq!(
            m.rule_for("Generalization", "").unwrap().ends,
            super::EndRule::CompatibleClassifiers
        );
    }

    #[test]
    fn names_are_unique() {
        let m = Metamodel::uml();
        let mut names: Vec<&str> = m.element_types().iter().map(|t| t.name.as_str()).collect();
        let before = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(before, names.len());
        assert_eq!(m.diagram_types().len(), 15);
    }
}
