//! Element and connector kinds known to the built-in notation.

use serde::{Deserialize, Serialize};

/// Counts the identifiers given to it, for the length of `ALL`.
macro_rules! count {
    () => { 0usize };
    ($head:ident $($tail:ident)*) => { 1usize + count!($($tail)*) };
}

/// Declares [`ElementKind`] from one table row per kind: the variant, its
/// documentation, its scene file name and its Element Group Style family.
macro_rules! element_kinds {
    ($( $(#[doc = $doc:literal])* $variant:ident => $name:literal, $family:ident; )*) => {
        /// The element notations with a native shape.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum ElementKind {
            $( $(#[doc = $doc])* $variant, )*
        }

        impl ElementKind {
            /// Every kind.
            pub const ALL: [Self; count!($($variant)*)] = [ $(Self::$variant,)* ];

            /// The snake case name used in scene files.
            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $name,)* }
            }

            /// The Element Group Style family (Table VIS-T3).
            pub const fn family(self) -> ElementFamily {
                match self { $(Self::$variant => ElementFamily::$family,)* }
            }
        }
    };
}

element_kinds! {
    /// UML Class.
    Class => "class", Classifier;
    /// UML Interface (rectangle or circle notation).
    Interface => "interface", Classifier;
    /// UML Enumeration.
    Enumeration => "enumeration", Classifier;
    /// UML Data Type.
    DataType => "data_type", Classifier;
    /// UML Primitive Type.
    PrimitiveType => "primitive_type", Classifier;
    /// UML Signal.
    Signal => "signal", Classifier;
    /// UML Object (instance specification).
    Object => "object", Classifier;
    /// UML Package.
    Package => "package", Package;
    /// Note.
    Note => "note", Note;
    /// Text element.
    Text => "text", Text;
    /// System Boundary.
    Boundary => "boundary", Boundary;
    /// Constraint.
    Constraint => "constraint", Note;
    /// UML Actor.
    Actor => "actor", Other;
    /// UML Use Case.
    UseCase => "use_case", Other;
    /// UML Component.
    Component => "component", Component;
    /// UML Node.
    Node => "node", Other;
    /// UML Device (a Node).
    Device => "device", Other;
    /// UML Execution Environment (a Node).
    ExecutionEnvironment => "execution_environment", Other;
    /// UML Artifact.
    Artifact => "artifact", Other;
    /// UML Deployment Specification: «deployment spec» over the name.
    DeploymentSpecification => "deployment_specification", Other;
    /// Requirement.
    Requirement => "requirement", Requirement;
    /// Part (property of a structured classifier), `name : Type`
    /// (Table VIS-T4).
    Part => "part", Classifier;
    /// Port: a small square on the owner's border (FR-VIS-161).
    Port => "port", Classifier;
    /// Provided (exposed) interface: a ball (FR-VIS-162).
    ProvidedInterface => "provided_interface", Classifier;
    /// Required (exposed) interface: a socket (FR-VIS-162).
    RequiredInterface => "required_interface", Classifier;
    /// Collaboration: a dashed ellipse.
    Collaboration => "collaboration", Other;
    /// Collaboration Use: a dashed ellipse with `name : Collaboration`.
    CollaborationUse => "collaboration_use", Other;
    /// Analysis «boundary» icon (FR-VIS-166).
    AnalysisBoundary => "analysis_boundary", Classifier;
    /// Analysis «control» icon (FR-VIS-166).
    AnalysisControl => "analysis_control", Classifier;
    /// Analysis «entity» icon (FR-VIS-166).
    AnalysisEntity => "analysis_entity", Classifier;
    /// The diamond of an n-ary Association (FR-VIS-169).
    NaryAssociation => "nary_association", Classifier;
    /// Information Item.
    InformationItem => "information_item", Classifier;
    /// Action: a rounded rectangle, with a rake for call behaviour actions.
    Action => "action", Activity;
    /// Activity: a rounded rectangle.
    Activity => "activity", Activity;
    /// Send Signal Action: a pentagon pointing right.
    SendSignal => "send_signal", Activity;
    /// Accept Event Action: a pentagon with a notch on the left.
    AcceptEvent => "accept_event", Activity;
    /// Accept Time Event Action: an hourglass.
    AcceptTime => "accept_time", Activity;
    /// Object Node: a rectangle.
    ObjectNode => "object_node", Activity;
    /// Action Pin or Activity Parameter: a small square on the border.
    Pin => "pin", Activity;
    /// Expansion Node: three adjoining squares.
    ExpansionNode => "expansion_node", Activity;
    /// Datastore: a rectangle with «datastore».
    DataStore => "data_store", Activity;
    /// Central Buffer Node: a rectangle with «centralBuffer».
    CentralBuffer => "central_buffer", Activity;
    /// Initial node or initial pseudostate: a filled circle (FR-VIS-175).
    Initial => "initial", ControlNode;
    /// Activity Final or Final State: a ring with a dot (FR-VIS-176).
    FinalNode => "final_node", ControlNode;
    /// Flow Final: a circle with a cross.
    FlowFinal => "flow_final", ControlNode;
    /// Decision, Merge or Choice: a diamond.
    Decision => "decision", ControlNode;
    /// Fork/Join (activity and state machine): a solid bar.
    ForkJoin => "fork_join", ControlNode;
    /// Activity Partition (swimlane, FR-VIS-186).
    Partition => "partition", Other;
    /// Expansion Region, Interruptible Activity Region or Structured
    /// Activity: a dashed rounded rectangle with its keyword (FR-VIS-188).
    ActivityRegion => "activity_region", Other;
    /// State, composite State or State Machine (FR-VIS-177).
    State => "state", Other;
    /// Junction: a small filled circle.
    Junction => "junction", ControlNode;
    /// Shallow History: a circle with `H`.
    ShallowHistory => "shallow_history", ControlNode;
    /// Deep History: a circle with `H*`.
    DeepHistory => "deep_history", ControlNode;
    /// Entry Point: a circle on the border of a State.
    EntryPoint => "entry_point", ControlNode;
    /// Exit Point: a circle with a cross on the border of a State.
    ExitPoint => "exit_point", ControlNode;
    /// Terminate: a cross.
    Terminate => "terminate", ControlNode;
    /// State Synch: a circle with an asterisk.
    Synch => "synch", ControlNode;
    /// Sequence Lifeline head: a rectangle with the name at the top
    /// (FR-VIS-178, FR-VIS-182).
    Lifeline => "lifeline", Classifier;
    /// Combined Fragment: a frame with an operator tab and operands
    /// (FR-VIS-183, FR-VIS-184).
    CombinedFragment => "combined_fragment", Interaction;
    /// Interaction Use: a `ref` frame with the referenced name centred.
    InteractionUse => "interaction_use", Interaction;
    /// State Invariant or Continuation: a rounded box on lifelines.
    Continuation => "continuation", Other;
    /// Timing diagram State or Value Lifeline: a band with the name
    /// turned upwards, its states and its timeline over the time axis
    /// (`exampleofatimingdiagram.png`).
    Timeline => "timeline", Other;
    /// Message Endpoint of a lost or found Message: a filled circle.
    MessageEndpoint => "message_endpoint", ControlNode;
    /// Diagram Gate: a small square on a frame.
    Gate => "gate", ControlNode;
    /// Diagram Frame or Interaction frame: a frame with a title tab
    /// (FR-VIS-193).
    DiagramFrame => "diagram_frame", Interaction;
    /// An element type without a native shape yet: a rectangle showing the
    /// stored type as a keyword above the name.
    Placeholder => "placeholder", Other;
}

/// Element Group Style families (Table VIS-T3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementFamily {
    /// Class, Interface, Data Type, Enumeration, Signal, Object.
    Classifier,
    /// Package.
    Package,
    /// Component.
    Component,
    /// Requirement.
    Requirement,
    /// Note and Constraint.
    Note,
    /// Text element.
    Text,
    /// System Boundary.
    Boundary,
    /// Activities, actions and object nodes.
    Activity,
    /// Control nodes and pseudostates (Decision, Final, History, ...).
    ControlNode,
    /// Frames drawn without fill: fragments and diagram frames.
    Interaction,
    /// Families whose group colours are still to be calibrated.
    Other,
}

/// Connector types with notation (Table VIS-T5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectorKind {
    /// Association.
    Association,
    /// Aggregation (shared).
    Aggregation,
    /// Composition (composite aggregation).
    Composition,
    /// Generalization.
    Generalization,
    /// Realization.
    Realization,
    /// Dependency.
    Dependency,
    /// Usage («use»).
    Usage,
    /// Abstraction («abstraction»).
    Abstraction,
    /// Package Import («import»).
    PackageImport,
    /// Package Merge («merge»).
    PackageMerge,
    /// Trace («trace»).
    Trace,
    /// Nesting (containment).
    Nesting,
    /// Note Link.
    NoteLink,
    /// Information Flow («flow»).
    InformationFlow,
    /// Use Case Include («include»).
    Include,
    /// Use Case Extend («extend»).
    Extend,
    /// Use (Actor to Use Case).
    Use,
    /// Communication Path.
    CommunicationPath,
    /// Deployment («deploy»).
    Deployment,
    /// Manifest («manifest»).
    Manifest,
    /// Delegate («delegate»).
    Delegate,
    /// Control Flow, Object Flow and State Transition: a solid line with an
    /// open arrowhead at the target.
    Flow,
    /// Interrupt Flow: a lightning shaped line with an open arrowhead
    /// (FR-VIS-251).
    InterruptFlow,
    /// Assembly: a solid line with ball and socket at the middle
    /// (FR-VIS-163).
    Assembly,
    /// Composite structure Connector: a plain solid line.
    Connector,
    /// Role Binding: a dashed line with an open arrowhead.
    RoleBinding,
    /// Represents («represents»).
    Represents,
    /// Occurrence («occurrence»).
    Occurrence,
    /// Profile Extension: a solid line with a filled triangle at the
    /// extended metaclass (UML 2.5.1 12.3.3).
    Extension,
}

impl ConnectorKind {
    /// Every kind.
    pub const ALL: [Self; 29] = [
        Self::Association,
        Self::Aggregation,
        Self::Composition,
        Self::Generalization,
        Self::Realization,
        Self::Dependency,
        Self::Usage,
        Self::Abstraction,
        Self::PackageImport,
        Self::PackageMerge,
        Self::Trace,
        Self::Nesting,
        Self::NoteLink,
        Self::InformationFlow,
        Self::Include,
        Self::Extend,
        Self::Use,
        Self::CommunicationPath,
        Self::Deployment,
        Self::Manifest,
        Self::Delegate,
        Self::Flow,
        Self::InterruptFlow,
        Self::Assembly,
        Self::Connector,
        Self::RoleBinding,
        Self::Represents,
        Self::Occurrence,
        Self::Extension,
    ];

    /// The snake case name used in scene files.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Association => "association",
            Self::Aggregation => "aggregation",
            Self::Composition => "composition",
            Self::Generalization => "generalization",
            Self::Realization => "realization",
            Self::Dependency => "dependency",
            Self::Usage => "usage",
            Self::Abstraction => "abstraction",
            Self::PackageImport => "package_import",
            Self::PackageMerge => "package_merge",
            Self::Trace => "trace",
            Self::Nesting => "nesting",
            Self::NoteLink => "note_link",
            Self::InformationFlow => "information_flow",
            Self::Include => "include",
            Self::Extend => "extend",
            Self::Use => "use",
            Self::CommunicationPath => "communication_path",
            Self::Deployment => "deployment",
            Self::Manifest => "manifest",
            Self::Delegate => "delegate",
            Self::Flow => "flow",
            Self::InterruptFlow => "interrupt_flow",
            Self::Assembly => "assembly",
            Self::Connector => "connector",
            Self::RoleBinding => "role_binding",
            Self::Represents => "represents",
            Self::Occurrence => "occurrence",
            Self::Extension => "extension",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ConnectorKind, ElementKind};

    #[test]
    fn serde_names_match_name() {
        for kind in ElementKind::ALL {
            let json = serde_json::to_string(&kind).unwrap();
            assert_eq!(json, format!("\"{}\"", kind.name()));
        }
        for kind in ConnectorKind::ALL {
            let json = serde_json::to_string(&kind).unwrap();
            assert_eq!(json, format!("\"{}\"", kind.name()));
        }
    }

    #[test]
    fn names_are_unique() {
        let mut names: Vec<&str> = ElementKind::ALL.iter().map(|k| k.name()).collect();
        names.sort_unstable();
        let before = names.len();
        names.dedup();
        assert_eq!(before, names.len());
    }
}
