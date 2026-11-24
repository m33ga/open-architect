//! Element and connector kinds known to the built-in notation.

use serde::{Deserialize, Serialize};

/// The element types with native shapes in milestone M2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    /// UML Class.
    Class,
    /// UML Interface (rectangle or circle notation).
    Interface,
    /// UML Enumeration.
    Enumeration,
    /// UML Data Type.
    DataType,
    /// UML Primitive Type.
    PrimitiveType,
    /// UML Signal.
    Signal,
    /// UML Object (instance specification).
    Object,
    /// UML Package.
    Package,
    /// Note.
    Note,
    /// Text element.
    Text,
    /// System Boundary.
    Boundary,
    /// Constraint.
    Constraint,
    /// UML Actor.
    Actor,
    /// UML Use Case.
    UseCase,
    /// UML Component.
    Component,
    /// UML Node.
    Node,
    /// UML Device (a Node).
    Device,
    /// UML Execution Environment (a Node).
    ExecutionEnvironment,
    /// UML Artifact.
    Artifact,
    /// Requirement.
    Requirement,
    /// An element type without a native shape yet: a rectangle showing the
    /// stored type as a keyword above the name.
    Placeholder,
}

impl ElementKind {
    /// Every kind.
    pub const ALL: [Self; 21] = [
        Self::Class,
        Self::Interface,
        Self::Enumeration,
        Self::DataType,
        Self::PrimitiveType,
        Self::Signal,
        Self::Object,
        Self::Package,
        Self::Note,
        Self::Text,
        Self::Boundary,
        Self::Constraint,
        Self::Actor,
        Self::UseCase,
        Self::Component,
        Self::Node,
        Self::Device,
        Self::ExecutionEnvironment,
        Self::Artifact,
        Self::Requirement,
        Self::Placeholder,
    ];

    /// The snake case name used in scene files.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Class => "class",
            Self::Interface => "interface",
            Self::Enumeration => "enumeration",
            Self::DataType => "data_type",
            Self::PrimitiveType => "primitive_type",
            Self::Signal => "signal",
            Self::Object => "object",
            Self::Package => "package",
            Self::Note => "note",
            Self::Text => "text",
            Self::Boundary => "boundary",
            Self::Constraint => "constraint",
            Self::Actor => "actor",
            Self::UseCase => "use_case",
            Self::Component => "component",
            Self::Node => "node",
            Self::Device => "device",
            Self::ExecutionEnvironment => "execution_environment",
            Self::Artifact => "artifact",
            Self::Requirement => "requirement",
            Self::Placeholder => "placeholder",
        }
    }

    /// The Element Group Style family (Table VIS-T3).
    pub const fn family(self) -> ElementFamily {
        match self {
            Self::Class
            | Self::Interface
            | Self::Enumeration
            | Self::DataType
            | Self::PrimitiveType
            | Self::Signal
            | Self::Object => ElementFamily::Classifier,
            Self::Package => ElementFamily::Package,
            Self::Component => ElementFamily::Component,
            Self::Requirement => ElementFamily::Requirement,
            Self::Note | Self::Constraint => ElementFamily::Note,
            Self::Text => ElementFamily::Text,
            Self::Boundary => ElementFamily::Boundary,
            Self::Actor
            | Self::UseCase
            | Self::Node
            | Self::Device
            | Self::ExecutionEnvironment
            | Self::Artifact
            | Self::Placeholder => ElementFamily::Other,
        }
    }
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
    /// Families whose group colours are still to be calibrated.
    Other,
}

/// Connector types with notation in milestone M2 (Table VIS-T5).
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
    /// Control Flow, Object Flow, Interrupt Flow and State Transition: a
    /// solid line with an open arrowhead at the target.
    Flow,
}

impl ConnectorKind {
    /// Every kind.
    pub const ALL: [Self; 22] = [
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
}
