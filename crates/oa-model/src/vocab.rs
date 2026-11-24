//! Open type vocabularies: element, connector and diagram types.
//!
//! Each vocabulary lists the types EA's base seed defines (research sections
//! 7.1, 9.1 and 12.1) and keeps any other stored string in an `Other`
//! variant, so MDG and future types survive a round trip unchanged.

use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! open_vocabulary {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident = $text:literal,)* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(from = "String", into = "String")]
        pub enum $name {
            $($(#[$vdoc])* $variant,)*
            /// A type string this vocabulary does not know, kept verbatim.
            Other(String),
        }

        impl $name {
            /// Every known type, in vocabulary order.
            pub const KNOWN: &'static [Self] = &[$(Self::$variant,)*];

            /// The stored type string.
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $text,)*
                    Self::Other(other) => other,
                }
            }

            /// The type for a stored string; matching is exact (EA type
            /// strings are case sensitive).
            pub fn parse(text: &str) -> Self {
                match text {
                    $($text => Self::$variant,)*
                    other => Self::Other(other.to_owned()),
                }
            }

            /// `true` when the string is not one of the known types.
            pub fn is_other(&self) -> bool {
                matches!(self, Self::Other(_))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self::parse(&value)
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self::parse(value)
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.as_str().to_owned()
            }
        }
    };
}

open_vocabulary!(
    /// `t_object.Object_Type`.
    ElementType {
        /// Action.
        Action = "Action",
        /// Action pin.
        ActionPin = "ActionPin",
        /// Activity.
        Activity = "Activity",
        /// Activity parameter.
        ActivityParameter = "ActivityParameter",
        /// Activity partition.
        ActivityPartition = "ActivityPartition",
        /// Activity region.
        ActivityRegion = "ActivityRegion",
        /// Actor.
        Actor = "Actor",
        /// Artifact.
        Artifact = "Artifact",
        /// N-ary association node.
        Association = "Association",
        /// System boundary.
        Boundary = "Boundary",
        /// Central buffer node.
        CentralBufferNode = "CentralBufferNode",
        /// Change.
        Change = "Change",
        /// Class.
        Class = "Class",
        /// Collaboration.
        Collaboration = "Collaboration",
        /// Collaboration use.
        CollaborationOccurrence = "CollaborationOccurrence",
        /// Comment.
        Comment = "Comment",
        /// Component.
        Component = "Component",
        /// Conditional node.
        ConditionalNode = "ConditionalNode",
        /// Constraint element.
        Constraint = "Constraint",
        /// Data store.
        DataStore = "DataStore",
        /// Data type.
        DataType = "DataType",
        /// Decision node.
        Decision = "Decision",
        /// Defect.
        Defect = "Defect",
        /// Deployment specification.
        DeploymentSpecification = "DeploymentSpecification",
        /// Device.
        Device = "Device",
        /// Diagram frame.
        DiagramFrame = "DiagramFrame",
        /// Entity.
        Entity = "Entity",
        /// Entry point.
        EntryPoint = "EntryPoint",
        /// Enumeration.
        Enumeration = "Enumeration",
        /// Event.
        Event = "Event",
        /// Exception handler.
        ExceptionHandler = "ExceptionHandler",
        /// Execution environment.
        ExecutionEnvironment = "ExecutionEnvironment",
        /// Exit point.
        ExitPoint = "ExitPoint",
        /// Expansion node.
        ExpansionNode = "ExpansionNode",
        /// Expansion region.
        ExpansionRegion = "ExpansionRegion",
        /// Feature.
        Feature = "Feature",
        /// User interface element.
        GuiElement = "GUIElement",
        /// Information item.
        InformationItem = "InformationItem",
        /// Interaction.
        Interaction = "Interaction",
        /// Interaction fragment.
        InteractionFragment = "InteractionFragment",
        /// Interaction occurrence.
        InteractionOccurrence = "InteractionOccurrence",
        /// Interaction state.
        InteractionState = "InteractionState",
        /// Interface.
        Interface = "Interface",
        /// Interruptible activity region.
        InterruptibleActivityRegion = "InterruptibleActivityRegion",
        /// Issue.
        Issue = "Issue",
        /// Label.
        Label = "Label",
        /// Loop node.
        LoopNode = "LoopNode",
        /// Merge node.
        MergeNode = "MergeNode",
        /// Message endpoint.
        MessageEndpoint = "MessageEndpoint",
        /// Node.
        Node = "Node",
        /// Note.
        Note = "Note",
        /// Object (instance specification).
        Object = "Object",
        /// Object node.
        ObjectNode = "ObjectNode",
        /// Package (the element twin of a package).
        Package = "Package",
        /// Parameter.
        Parameter = "Parameter",
        /// Part.
        Part = "Part",
        /// Port.
        Port = "Port",
        /// Primitive type.
        PrimitiveType = "PrimitiveType",
        /// Protocol state machine.
        ProtocolStateMachine = "ProtocolStateMachine",
        /// Provided interface.
        ProvidedInterface = "ProvidedInterface",
        /// Region.
        Region = "Region",
        /// Report.
        Report = "Report",
        /// Required interface.
        RequiredInterface = "RequiredInterface",
        /// Requirement.
        Requirement = "Requirement",
        /// Risk.
        Risk = "Risk",
        /// Screen.
        Screen = "Screen",
        /// Sequence lifeline.
        Sequence = "Sequence",
        /// Signal.
        Signal = "Signal",
        /// State.
        State = "State",
        /// State machine.
        StateMachine = "StateMachine",
        /// Pseudo state or activity initial, final and similar nodes.
        StateNode = "StateNode",
        /// Fork and join bar.
        Synchronization = "Synchronization",
        /// Task.
        Task = "Task",
        /// Test.
        Test = "Test",
        /// Text.
        Text = "Text",
        /// Timing lifeline.
        TimeLine = "TimeLine",
        /// Trigger.
        Trigger = "Trigger",
        /// Diagram reference.
        UmlDiagram = "UMLDiagram",
        /// Use case.
        UseCase = "UseCase",
        /// User.
        User = "User",
        /// Embedded element.
        EmbeddedElement = "EmbeddedElement",
        /// Proxy connector.
        ProxyConnector = "ProxyConnector",
    }
);

open_vocabulary!(
    /// `t_connector.Connector_Type`.
    ConnectorType {
        /// Abstraction.
        Abstraction = "Abstraction",
        /// Aggregation and composition.
        Aggregation = "Aggregation",
        /// Assembly.
        Assembly = "Assembly",
        /// Association.
        Association = "Association",
        /// Collaboration.
        Collaboration = "Collaboration",
        /// Communication path.
        CommunicationPath = "CommunicationPath",
        /// Composite structure connector.
        Connector = "Connector",
        /// Control flow.
        ControlFlow = "ControlFlow",
        /// Delegate.
        Delegate = "Delegate",
        /// Dependency.
        Dependency = "Dependency",
        /// Deployment.
        Deployment = "Deployment",
        /// Entity relationship link.
        ErLink = "ERLink",
        /// Extension (stereotype to metaclass).
        Extension = "Extension",
        /// Generalization.
        Generalization = "Generalization",
        /// Information flow.
        InformationFlow = "InformationFlow",
        /// Instantiation.
        Instantiation = "Instantiation",
        /// Interrupt flow.
        InterruptFlow = "InterruptFlow",
        /// Manifest.
        Manifest = "Manifest",
        /// Nesting.
        Nesting = "Nesting",
        /// Note link.
        NoteLink = "NoteLink",
        /// Object flow.
        ObjectFlow = "ObjectFlow",
        /// Package import and merge.
        Package = "Package",
        /// Protocol conformance.
        ProtocolConformance = "ProtocolConformance",
        /// Protocol transition.
        ProtocolTransition = "ProtocolTransition",
        /// Realization (British spelling as stored).
        Realisation = "Realisation",
        /// Sequence message.
        Sequence = "Sequence",
        /// State transition.
        StateFlow = "StateFlow",
        /// Substitution.
        Substitution = "Substitution",
        /// Usage.
        Usage = "Usage",
        /// Use case include and extend.
        UseCase = "UseCase",
    }
);

open_vocabulary!(
    /// `t_diagram.Diagram_Type`.
    DiagramType {
        /// Activity diagram.
        Activity = "Activity",
        /// Analysis diagram.
        Analysis = "Analysis",
        /// Communication diagram.
        Collaboration = "Collaboration",
        /// Component diagram.
        Component = "Component",
        /// Composite structure diagram.
        CompositeStructure = "CompositeStructure",
        /// Custom and extended diagrams.
        Custom = "Custom",
        /// Deployment diagram.
        Deployment = "Deployment",
        /// Interaction overview diagram.
        InteractionOverview = "InteractionOverview",
        /// Class diagram.
        Logical = "Logical",
        /// Object diagram.
        Object = "Object",
        /// Package diagram.
        Package = "Package",
        /// Sequence diagram.
        Sequence = "Sequence",
        /// State machine diagram.
        Statechart = "Statechart",
        /// Timing diagram.
        Timing = "Timing",
        /// Use case diagram (stored with a space).
        UseCase = "Use Case",
    }
);

#[cfg(test)]
mod tests {
    use super::{ConnectorType, DiagramType, ElementType};

    #[test]
    fn known_strings_parse_to_variants() {
        assert_eq!(ElementType::parse("GUIElement"), ElementType::GuiElement);
        assert_eq!(
            ConnectorType::parse("Realisation"),
            ConnectorType::Realisation
        );
        assert_eq!(DiagramType::parse("Use Case"), DiagramType::UseCase);
    }

    #[test]
    fn unknown_strings_are_preserved() {
        let t = ElementType::parse("ArchiMate_BusinessActor");
        assert!(t.is_other());
        assert_eq!(t.as_str(), "ArchiMate_BusinessActor");
        assert!(
            ElementType::parse("class").is_other(),
            "matching is case sensitive"
        );
    }

    #[test]
    fn every_known_type_round_trips() {
        for t in ElementType::KNOWN {
            assert_eq!(&ElementType::parse(t.as_str()), t);
        }
        for t in ConnectorType::KNOWN {
            assert_eq!(&ConnectorType::parse(t.as_str()), t);
        }
        for t in DiagramType::KNOWN {
            assert_eq!(&DiagramType::parse(t.as_str()), t);
        }
    }

    #[test]
    fn serializes_as_the_stored_string() {
        let json = serde_json::to_string(&ElementType::UseCase).unwrap();
        assert_eq!(json, "\"UseCase\"");
        let back: ElementType = serde_json::from_str("\"Custom::Thing\"").unwrap();
        assert_eq!(back, ElementType::Other("Custom::Thing".into()));
    }
}
