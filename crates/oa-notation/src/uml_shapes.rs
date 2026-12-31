//! Registration of the composite structure, activity, state machine and
//! interaction notations (milestone M5): their shapes and drawing
//! definitions with the Table VIS-T4 default and minimum sizes.

use crate::registry::{ElementTypeDef, NotationRegistry};
use crate::shapes::{
    ActionShape, ActivityRegionShape, BorderSquareShape, ClassifierShape, CollaborationShape,
    ContinuationShape, ExpansionNodeShape, ExposedInterfaceShape, FrameShape, Icon, IconFigure,
    IconShape, OwnerFrameShape, PartitionShape, PentagonShape, StateShape, TimelineShape,
};
use crate::{ConnectorKind, ElementKind, Metamodel};

/// Shape id of a Use Case in rectangle notation (FR-UML-064).
pub(crate) const USE_CASE_RECTANGLE_SHAPE: &str = "use-case-rectangle";

/// Shape id of the owner of a diagram drawn as its frame (`SF=1`).
pub(crate) const OWNER_FRAME_SHAPE: &str = "owner-frame";

/// The notations of the stored element types drawn by the shapes of this
/// module (research section 7.1).
const NOTATIONS: &[(&str, ElementKind)] = &[
    ("Action", ElementKind::Action),
    ("ActionPin", ElementKind::Pin),
    ("Activity", ElementKind::Activity),
    ("ActivityParameter", ElementKind::Pin),
    ("ActivityPartition", ElementKind::Partition),
    ("ActivityRegion", ElementKind::ActivityRegion),
    ("Association", ElementKind::NaryAssociation),
    ("CentralBufferNode", ElementKind::CentralBuffer),
    ("Collaboration", ElementKind::Collaboration),
    ("CollaborationOccurrence", ElementKind::CollaborationUse),
    ("ConditionalNode", ElementKind::ActivityRegion),
    ("DataStore", ElementKind::DataStore),
    ("Decision", ElementKind::Decision),
    ("DiagramFrame", ElementKind::DiagramFrame),
    ("Entity", ElementKind::AnalysisEntity),
    ("EntryPoint", ElementKind::EntryPoint),
    ("Event", ElementKind::AcceptEvent),
    ("ExitPoint", ElementKind::ExitPoint),
    ("ExpansionNode", ElementKind::ExpansionNode),
    ("ExpansionRegion", ElementKind::ActivityRegion),
    ("InformationItem", ElementKind::InformationItem),
    ("Interaction", ElementKind::DiagramFrame),
    ("InteractionFragment", ElementKind::CombinedFragment),
    ("InteractionOccurrence", ElementKind::InteractionUse),
    ("InteractionState", ElementKind::Continuation),
    ("InterruptibleActivityRegion", ElementKind::ActivityRegion),
    ("LoopNode", ElementKind::ActivityRegion),
    ("MergeNode", ElementKind::Decision),
    ("MessageEndpoint", ElementKind::MessageEndpoint),
    ("ObjectNode", ElementKind::ObjectNode),
    ("Parameter", ElementKind::Pin),
    ("Part", ElementKind::Part),
    ("Port", ElementKind::Port),
    ("ProtocolStateMachine", ElementKind::State),
    ("ProvidedInterface", ElementKind::ProvidedInterface),
    ("Region", ElementKind::ActivityRegion),
    ("RequiredInterface", ElementKind::RequiredInterface),
    ("Sequence", ElementKind::Lifeline),
    ("State", ElementKind::State),
    ("StateMachine", ElementKind::State),
    ("StateNode", ElementKind::Initial),
    ("Synchronization", ElementKind::ForkJoin),
    ("TimeLine", ElementKind::Timeline),
    ("UMLDiagram", ElementKind::DiagramFrame),
];

/// Notations selected by `t_object.NType` (research section 7.2):
/// `StateNode` pseudostates and `Event` senders and receivers: Enterprise
/// Architect 17.2 draws an Event with `NType` 0 as a send signal and one
/// with 1 as an accept event (probe events and the example model's "Order
/// Cancel Request", diagram 46), the reverse of its user guide.
const SUBTYPE_NOTATIONS: &[(&str, i64, ElementKind)] = &[
    ("StateNode", 3, ElementKind::Initial),
    ("StateNode", 4, ElementKind::FinalNode),
    ("StateNode", 5, ElementKind::ShallowHistory),
    ("StateNode", 6, ElementKind::Synch),
    ("StateNode", 10, ElementKind::Junction),
    ("StateNode", 11, ElementKind::Decision),
    ("StateNode", 12, ElementKind::Terminate),
    ("StateNode", 13, ElementKind::EntryPoint),
    ("StateNode", 14, ElementKind::ExitPoint),
    ("StateNode", 15, ElementKind::DeepHistory),
    ("StateNode", 100, ElementKind::Initial),
    ("StateNode", 101, ElementKind::FinalNode),
    ("StateNode", 102, ElementKind::FlowFinal),
    ("Event", 0, ElementKind::SendSignal),
    ("Event", 1, ElementKind::AcceptEvent),
];

/// Connector notations of this module: stored connector type, default
/// notation and notations selected by stereotype.
/// A connector notation row: type, default notation, stereotype notations.
type ConnectorNotation = (
    &'static str,
    ConnectorKind,
    &'static [(&'static str, ConnectorKind)],
);

const CONNECTOR_NOTATIONS: &[ConnectorNotation] = &[
    ("Assembly", ConnectorKind::Assembly, &[]),
    ("Connector", ConnectorKind::Connector, &[]),
    ("InterruptFlow", ConnectorKind::InterruptFlow, &[]),
    (
        "Dependency",
        ConnectorKind::Dependency,
        &[
            ("trace", ConnectorKind::Trace),
            ("use", ConnectorKind::Usage),
            ("abstraction", ConnectorKind::Abstraction),
            ("represents", ConnectorKind::Represents),
            ("occurrence", ConnectorKind::Occurrence),
            ("rolebinding", ConnectorKind::RoleBinding),
        ],
    ),
];

/// Assigns the notations above to the built-in metamodel.
pub(crate) fn assign_notations(m: &mut Metamodel) {
    for &(name, kind) in NOTATIONS {
        if let Some(t) = m.elements.iter_mut().find(|t| t.name == name) {
            t.kind = Some(kind);
        }
    }
    for &(name, subtype, kind) in SUBTYPE_NOTATIONS {
        if let Some(t) = m.elements.iter_mut().find(|t| t.name == name) {
            t.subtype_kinds.push((subtype, kind));
        }
    }
    for &(name, kind, stereotypes) in CONNECTOR_NOTATIONS {
        if let Some(t) = m.connectors.iter_mut().find(|t| t.name == name) {
            t.kind = Some(kind);
            t.stereotype_kinds = stereotypes
                .iter()
                .map(|&(s, k)| (s.to_owned(), k))
                .collect();
        }
    }
}

/// Kinds drawn at a fixed size: autosize keeps their default size
/// (FR-VIS-153).
pub(crate) const fn fixed_size(kind: ElementKind) -> bool {
    use ElementKind as K;
    matches!(
        kind,
        K::Port
            | K::ProvidedInterface
            | K::RequiredInterface
            | K::AnalysisBoundary
            | K::AnalysisControl
            | K::AnalysisEntity
            | K::NaryAssociation
            | K::AcceptTime
            | K::Pin
            | K::ExpansionNode
            | K::Initial
            | K::FinalNode
            | K::FlowFinal
            | K::Decision
            | K::ForkJoin
            | K::Junction
            | K::ShallowHistory
            | K::DeepHistory
            | K::EntryPoint
            | K::ExitPoint
            | K::Terminate
            | K::Synch
            | K::MessageEndpoint
            | K::Gate
    )
}

const fn classifier(keyword: Option<&'static str>, icon: Icon, name_top: bool) -> ClassifierShape {
    ClassifierShape {
        keyword,
        icon,
        node: false,
        name_top,
    }
}

/// Registers the shapes and drawing definitions.
pub(crate) fn register(r: &mut NotationRegistry) {
    register_shapes(r);
    register_definitions(r);
}

/// One drawing definition: kind, display name, default size, minimum size
/// and shape id.
type DefinitionRow = (
    ElementKind,
    &'static str,
    (f64, f64),
    (f64, f64),
    &'static str,
);

fn register_shapes(r: &mut NotationRegistry) {
    use IconFigure as F;
    r.register_shape("part", classifier(None, Icon::None, false));
    r.register_shape("lifeline", classifier(None, Icon::None, true));
    r.register_shape(
        "data-store",
        classifier(Some("datastore"), Icon::None, false),
    );
    r.register_shape(
        "central-buffer",
        classifier(Some("centralBuffer"), Icon::None, false),
    );
    r.register_shape(
        "information-item",
        classifier(Some("information"), Icon::None, false),
    );
    r.register_shape(
        USE_CASE_RECTANGLE_SHAPE,
        classifier(None, Icon::UseCase, false),
    );
    r.register_shape("border-square", BorderSquareShape);
    r.register_shape(
        "provided-interface",
        ExposedInterfaceShape { required: false },
    );
    r.register_shape(
        "required-interface",
        ExposedInterfaceShape { required: true },
    );
    r.register_shape("collaboration", CollaborationShape);
    for (id, figure) in [
        ("initial", F::Initial),
        ("final", F::Final),
        ("flow-final", F::CircleCross),
        ("decision", F::Diamond),
        ("fork-join", F::Bar),
        ("accept-time", F::Hourglass),
        ("junction", F::Dot),
        ("shallow-history", F::History { deep: false }),
        ("deep-history", F::History { deep: true }),
        ("entry-point", F::Circle),
        ("exit-point", F::CircleCross),
        ("terminate", F::Cross),
        ("synch", F::Synch),
        ("message-endpoint", F::Dot),
        ("gate", F::Square),
        ("analysis-boundary", F::Boundary),
        ("analysis-control", F::Control),
        ("analysis-entity", F::Entity),
    ] {
        r.register_shape(id, IconShape { figure });
    }
    r.register_shape(
        "action",
        ActionShape {
            activity: false,
            keyword: None,
        },
    );
    r.register_shape(
        "activity",
        ActionShape {
            activity: true,
            keyword: None,
        },
    );
    r.register_shape("send-signal", PentagonShape { send: true });
    r.register_shape("accept-event", PentagonShape { send: false });
    r.register_shape("expansion-node", ExpansionNodeShape);
    r.register_shape("partition", PartitionShape);
    r.register_shape("activity-region", ActivityRegionShape);
    r.register_shape("state", StateShape);
    r.register_shape(
        "combined-fragment",
        FrameShape {
            keyword: None,
            centred_name: false,
        },
    );
    r.register_shape(
        "interaction-use",
        FrameShape {
            keyword: Some("ref"),
            centred_name: true,
        },
    );
    r.register_shape(
        "diagram-frame",
        FrameShape {
            keyword: None,
            centred_name: false,
        },
    );
    r.register_shape(OWNER_FRAME_SHAPE, OwnerFrameShape);
    r.register_shape("continuation", ContinuationShape);
    r.register_shape("timeline", TimelineShape);
}

/// Table VIS-T4; values marked [unverified] in the SRS are provisional,
/// measured ones are noted in docs/research/vis-calibration-notes.md.
#[expect(clippy::too_many_lines, reason = "the built-in table is data")]
fn register_definitions(r: &mut NotationRegistry) {
    use ElementKind as K;
    let rect = (20.0, 20.0);
    let point = (10.0, 10.0);
    let rows: &[DefinitionRow] = &[
        (K::Part, "Part", (90.0, 30.0), rect, "part"),
        (K::Port, "Port", (15.0, 15.0), point, "border-square"),
        (
            K::ProvidedInterface,
            "Provided Interface",
            (15.0, 15.0),
            point,
            "provided-interface",
        ),
        (
            K::RequiredInterface,
            "Required Interface",
            (15.0, 15.0),
            point,
            "required-interface",
        ),
        (
            K::Collaboration,
            "Collaboration",
            (90.0, 50.0),
            rect,
            "collaboration",
        ),
        (
            K::CollaborationUse,
            "Collaboration Use",
            (90.0, 50.0),
            rect,
            "collaboration",
        ),
        (
            K::AnalysisBoundary,
            "Boundary",
            (50.0, 50.0),
            point,
            "analysis-boundary",
        ),
        (
            K::AnalysisControl,
            "Control",
            (50.0, 50.0),
            point,
            "analysis-control",
        ),
        (
            K::AnalysisEntity,
            "Entity",
            (50.0, 50.0),
            point,
            "analysis-entity",
        ),
        (
            K::NaryAssociation,
            "N-ary Association",
            (40.0, 40.0),
            point,
            "decision",
        ),
        (
            K::InformationItem,
            "Information Item",
            (90.0, 70.0),
            rect,
            "information-item",
        ),
        (K::Action, "Action", (90.0, 50.0), rect, "action"),
        (K::Activity, "Activity", (90.0, 50.0), rect, "activity"),
        (K::SendSignal, "Send", (90.0, 40.0), rect, "send-signal"),
        (
            K::AcceptEvent,
            "Receive",
            (90.0, 40.0),
            rect,
            "accept-event",
        ),
        (
            K::AcceptTime,
            "Accept Time Event",
            (40.0, 40.0),
            point,
            "accept-time",
        ),
        (K::ObjectNode, "Object Node", (90.0, 50.0), rect, "part"),
        (K::Pin, "Pin", (15.0, 15.0), point, "border-square"),
        (
            K::ExpansionNode,
            "Expansion Node",
            (45.0, 15.0),
            point,
            "expansion-node",
        ),
        (K::DataStore, "Datastore", (90.0, 50.0), rect, "data-store"),
        (
            K::CentralBuffer,
            "Central Buffer Node",
            (90.0, 50.0),
            rect,
            "central-buffer",
        ),
        (K::Initial, "Initial", (20.0, 20.0), point, "initial"),
        (K::FinalNode, "Final", (20.0, 20.0), point, "final"),
        (
            K::FlowFinal,
            "Flow Final",
            (20.0, 20.0),
            point,
            "flow-final",
        ),
        (K::Decision, "Decision", (40.0, 40.0), point, "decision"),
        (
            K::ForkJoin,
            "Fork/Join",
            (100.0, 6.0),
            (6.0, 6.0),
            "fork-join",
        ),
        (K::Partition, "Partition", (200.0, 100.0), rect, "partition"),
        (
            K::ActivityRegion,
            "Region",
            (100.0, 100.0),
            rect,
            "activity-region",
        ),
        (K::State, "State", (90.0, 60.0), rect, "state"),
        (K::Junction, "Junction", (20.0, 20.0), point, "junction"),
        (
            K::ShallowHistory,
            "History",
            (20.0, 20.0),
            point,
            "shallow-history",
        ),
        (
            K::DeepHistory,
            "Deep History",
            (20.0, 20.0),
            point,
            "deep-history",
        ),
        (K::EntryPoint, "Entry", (20.0, 20.0), point, "entry-point"),
        (K::ExitPoint, "Exit", (20.0, 20.0), point, "exit-point"),
        (K::Terminate, "Terminate", (30.0, 30.0), point, "terminate"),
        (K::Synch, "Synch", (20.0, 20.0), point, "synch"),
        (K::Lifeline, "Lifeline", (90.0, 50.0), rect, "lifeline"),
        (
            K::CombinedFragment,
            "Fragment",
            (120.0, 80.0),
            rect,
            "combined-fragment",
        ),
        (
            K::InteractionUse,
            "Interaction Occurrence",
            (120.0, 80.0),
            rect,
            "interaction-use",
        ),
        (
            K::Continuation,
            "State/Continuation",
            (80.0, 30.0),
            rect,
            "continuation",
        ),
        (
            K::MessageEndpoint,
            "Endpoint",
            (10.0, 10.0),
            (6.0, 6.0),
            "message-endpoint",
        ),
        (K::Gate, "Diagram Gate", (10.0, 10.0), (6.0, 6.0), "gate"),
        (
            K::Timeline,
            "Timeline",
            (560.0, 90.0),
            (200.0, 40.0),
            "timeline",
        ),
        (
            K::DiagramFrame,
            "Diagram Frame",
            (200.0, 150.0),
            rect,
            "diagram-frame",
        ),
    ];
    for &(kind, name, size, min, shape) in rows {
        r.register_element(ElementTypeDef {
            kind,
            name,
            keyword: None,
            default_size: oa_geom::Size::new(size.0, size.1),
            min_size: oa_geom::Size::new(min.0, min.1),
            shape,
        });
    }
}
