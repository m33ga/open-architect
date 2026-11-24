//! The notation rules the command layer validates against.
//!
//! Decision D-07 puts the metamodel registry in `oa-notation`. Until that
//! registry exists, the command layer reads the few rules it needs through
//! the small [`Notation`] trait, with [`UmlNotation`] as the built-in UML
//! implementation (SRS 3.22). Re-pointing the session at the registry later
//! means implementing this trait there.

use oa_model::{ConnectorType, DiagramType, ElementType};

/// Broad element categories the UML rules are written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementKind {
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

/// The rules of a modeling language that commands are checked against.
pub trait Notation: Send + Sync {
    /// The category of an element type.
    fn kind(&self, element_type: &ElementType) -> ElementKind;

    /// Checks whether a connector of `connector_type` with `stereotype` may
    /// join elements of the given types under strict syntax (FR-UML-356 to
    /// FR-UML-358).
    ///
    /// # Errors
    ///
    /// Returns a message naming the rule that forbids the connection.
    fn check_connection(
        &self,
        connector_type: &ConnectorType,
        stereotype: &str,
        source: &ElementType,
        target: &ElementType,
    ) -> Result<(), String>;

    /// `true` when an element of type `child` may be nested inside an
    /// element of type `parent`.
    fn can_nest(&self, parent: &ElementType, child: &ElementType) -> bool;

    /// `true` when an element of this type cannot stand alone in a package
    /// and must have an owning element (ports, pins, exposed interfaces).
    fn needs_owner(&self, element_type: &ElementType) -> bool;

    /// The default size of a new diagram object of this type.
    fn default_size(&self, element_type: &ElementType) -> (i64, i64);

    /// The element types this notation offers.
    fn element_types(&self) -> Vec<ElementType>;

    /// The connector types this notation offers.
    fn connector_types(&self) -> Vec<ConnectorType>;

    /// The diagram types this notation offers.
    fn diagram_types(&self) -> Vec<DiagramType>;
}

/// The built-in UML notation.
#[derive(Debug, Clone, Copy, Default)]
pub struct UmlNotation;

fn is(t: &ElementType, set: &[ElementType]) -> bool {
    set.contains(t)
}

/// Generalization may join these groups of compatible classifier types.
fn generalization_group(t: &ElementType) -> Option<u8> {
    use ElementType as E;
    Some(match t {
        E::Class | E::Entity => 1,
        E::Interface => 2,
        E::UseCase => 3,
        E::Actor => 4,
        E::Component => 5,
        E::Node | E::Device | E::ExecutionEnvironment => 6,
        E::Signal => 7,
        E::DataType | E::Enumeration | E::PrimitiveType => 8,
        E::Artifact | E::DeploymentSpecification => 9,
        E::Collaboration => 10,
        E::Activity | E::StateMachine | E::Interaction | E::ProtocolStateMachine => 11,
        E::InformationItem => 12,
        E::Requirement => 13,
        _ => return None,
    })
}

impl Notation for UmlNotation {
    fn kind(&self, element_type: &ElementType) -> ElementKind {
        use ElementType as E;
        match element_type {
            E::Class
            | E::Interface
            | E::DataType
            | E::Enumeration
            | E::PrimitiveType
            | E::Signal
            | E::Component
            | E::Actor
            | E::UseCase
            | E::Collaboration
            | E::Node
            | E::Device
            | E::ExecutionEnvironment
            | E::Artifact
            | E::DeploymentSpecification
            | E::Interaction
            | E::Activity
            | E::StateMachine
            | E::ProtocolStateMachine
            | E::InformationItem
            | E::Entity
            | E::Association => ElementKind::Classifier,
            E::Object
            | E::Part
            | E::Port
            | E::Sequence
            | E::TimeLine
            | E::CollaborationOccurrence
            | E::ProvidedInterface
            | E::RequiredInterface
            | E::MessageEndpoint => ElementKind::Instance,
            E::Action
            | E::ActionPin
            | E::ActivityParameter
            | E::ActivityPartition
            | E::ActivityRegion
            | E::CentralBufferNode
            | E::ConditionalNode
            | E::DataStore
            | E::Decision
            | E::Event
            | E::ExceptionHandler
            | E::ExpansionNode
            | E::ExpansionRegion
            | E::InterruptibleActivityRegion
            | E::LoopNode
            | E::MergeNode
            | E::ObjectNode
            | E::Parameter
            | E::Synchronization => ElementKind::ActivityNode,
            E::State | E::StateNode | E::EntryPoint | E::ExitPoint | E::Region => {
                ElementKind::StateVertex
            }
            E::Note
            | E::Text
            | E::Boundary
            | E::Comment
            | E::Label
            | E::DiagramFrame
            | E::UmlDiagram
            | E::Constraint => ElementKind::Annotation,
            E::Package => ElementKind::Package,
            _ => ElementKind::Other,
        }
    }

    #[expect(clippy::too_many_lines, reason = "one match arm per connector rule")]
    fn check_connection(
        &self,
        connector_type: &ConnectorType,
        stereotype: &str,
        source: &ElementType,
        target: &ElementType,
    ) -> Result<(), String> {
        use ConnectorType as C;
        use ElementType as E;
        let (sk, tk) = (self.kind(source), self.kind(target));
        let both = |f: &dyn Fn(&ElementType) -> bool| f(source) && f(target);
        let semantic = |k: ElementKind| k != ElementKind::Annotation;
        let fail = |rule: &str| {
            Err(format!(
                "a {connector_type} cannot join {source} to {target} under strict UML syntax: {rule}"
            ))
        };
        let stereo = stereotype.to_ascii_lowercase();
        match connector_type {
            C::Generalization => {
                if source == target
                    || generalization_group(source)
                        .zip(generalization_group(target))
                        .is_some_and(|(a, b)| a == b)
                {
                    Ok(())
                } else {
                    fail("Generalization joins classifiers of compatible kinds (FR-UML-357)")
                }
            }
            C::UseCase if stereo == "include" || stereo == "extend" => {
                if both(&|t| *t == E::UseCase) {
                    Ok(())
                } else {
                    fail("Include and Extend join Use Cases only")
                }
            }
            C::StateFlow | C::ProtocolTransition => {
                if sk == ElementKind::StateVertex && tk == ElementKind::StateVertex {
                    Ok(())
                } else {
                    fail("Transitions join state machine vertices only")
                }
            }
            C::ControlFlow | C::InterruptFlow => {
                // Initial and final nodes are stored as StateNode.
                if both(&|t| {
                    self.kind(t) == ElementKind::ActivityNode
                        || matches!(t, E::StateNode | E::Activity)
                }) {
                    Ok(())
                } else {
                    fail("flows join activity nodes only")
                }
            }
            C::ObjectFlow => {
                let ok = |t: &ElementType| {
                    matches!(
                        self.kind(t),
                        ElementKind::ActivityNode | ElementKind::StateVertex
                    ) || matches!(t, E::Activity | E::Object)
                };
                if both(&ok) {
                    Ok(())
                } else {
                    fail("Object Flows join activity nodes, States and Objects")
                }
            }
            C::Sequence => {
                let ok = |t: &ElementType| {
                    matches!(
                        t,
                        E::Sequence
                            | E::Actor
                            | E::Object
                            | E::Part
                            | E::MessageEndpoint
                            | E::InteractionFragment
                            | E::InteractionOccurrence
                            | E::TimeLine
                            | E::Boundary
                    )
                };
                if both(&ok) {
                    Ok(())
                } else {
                    fail("Messages join Lifelines, Actors, Gates and Endpoints")
                }
            }
            C::Assembly => {
                if both(&|t| {
                    matches!(
                        t,
                        E::Interface | E::ProvidedInterface | E::RequiredInterface | E::Port
                    )
                }) {
                    Ok(())
                } else {
                    fail("Assembly joins interfaces or Ports")
                }
            }
            C::Delegate => {
                if both(&|t| {
                    matches!(
                        t,
                        E::Port
                            | E::Part
                            | E::Interface
                            | E::ProvidedInterface
                            | E::RequiredInterface
                    )
                }) {
                    Ok(())
                } else {
                    fail("Delegate joins Ports, Parts or interfaces")
                }
            }
            C::Deployment | C::Manifest => {
                if *source == E::Artifact || *source == E::DeploymentSpecification {
                    Ok(())
                } else {
                    fail("Deployment and Manifest start at an Artifact")
                }
            }
            C::Package => {
                if both(&|t| *t == E::Package) {
                    Ok(())
                } else {
                    fail("Package Import and Merge join Packages")
                }
            }
            C::CommunicationPath => {
                if both(&|t| {
                    matches!(
                        t,
                        E::Node | E::Device | E::ExecutionEnvironment | E::Object | E::Part
                    )
                }) {
                    Ok(())
                } else {
                    fail("Communication Paths join deployment targets")
                }
            }
            C::Extension => {
                if *source == E::Class {
                    Ok(())
                } else {
                    fail("Extension starts at a Stereotype")
                }
            }
            C::Association | C::Aggregation | C::Collaboration => {
                let ok = |k: ElementKind| {
                    matches!(
                        k,
                        ElementKind::Classifier | ElementKind::Instance | ElementKind::Other
                    )
                };
                if ok(sk) && ok(tk) {
                    Ok(())
                } else {
                    fail("Associations join classifiers or instances")
                }
            }
            C::NoteLink => {
                if sk == ElementKind::Annotation || tk == ElementKind::Annotation {
                    Ok(())
                } else {
                    fail("a Note Link needs a Note, Text or Constraint at one end")
                }
            }
            C::Dependency if matches!(stereo.as_str(), "represents" | "occurrence") => {
                if matches!(source, E::Collaboration | E::CollaborationOccurrence) {
                    Ok(())
                } else {
                    fail("Represents and Occurrence start at a Collaboration or Collaboration Use")
                }
            }
            C::Dependency
            | C::Abstraction
            | C::Realisation
            | C::Usage
            | C::Substitution
            | C::InformationFlow
            | C::Nesting
            | C::Instantiation
            | C::UseCase => {
                if semantic(sk) && semantic(tk) {
                    Ok(())
                } else {
                    fail("relationships join model elements, not annotations")
                }
            }
            _ => Ok(()),
        }
    }

    fn can_nest(&self, parent: &ElementType, child: &ElementType) -> bool {
        use ElementType as E;
        if matches!(
            self.kind(parent),
            ElementKind::Annotation | ElementKind::Package
        ) || *child == E::Package
        {
            return false;
        }
        match child {
            E::Port => matches!(
                self.kind(parent),
                ElementKind::Classifier | ElementKind::Instance
            ),
            E::ActionPin => matches!(parent, E::Action | E::Activity),
            E::ProvidedInterface | E::RequiredInterface => {
                matches!(parent, E::Class | E::Component | E::Part | E::Port)
            }
            _ => true,
        }
    }

    fn needs_owner(&self, element_type: &ElementType) -> bool {
        is(
            element_type,
            &[
                ElementType::Port,
                ElementType::ActionPin,
                ElementType::ProvidedInterface,
                ElementType::RequiredInterface,
            ],
        )
    }

    fn default_size(&self, element_type: &ElementType) -> (i64, i64) {
        use ElementType as E;
        match element_type {
            E::Actor => (45, 90),
            E::Note | E::Text | E::Comment | E::Constraint => (120, 60),
            E::Decision | E::MergeNode => (50, 50),
            E::StateNode => (20, 20),
            E::Synchronization => (100, 10),
            E::Port | E::ActionPin | E::ProvidedInterface | E::RequiredInterface => (15, 15),
            E::Package => (120, 90),
            E::Boundary => (300, 200),
            E::Sequence => (90, 250),
            E::UseCase | E::Action | E::Activity | E::State => (110, 60),
            _ => (120, 70),
        }
    }

    fn element_types(&self) -> Vec<ElementType> {
        ElementType::KNOWN.to_vec()
    }

    fn connector_types(&self) -> Vec<ConnectorType> {
        ConnectorType::KNOWN.to_vec()
    }

    fn diagram_types(&self) -> Vec<DiagramType> {
        DiagramType::KNOWN.to_vec()
    }
}

#[cfg(test)]
mod tests {
    use oa_model::{ConnectorType as C, ElementType as E};

    use super::{Notation, UmlNotation};

    #[expect(clippy::needless_pass_by_value, reason = "terse table rows")]
    fn legal(c: C, s: &str, a: E, b: E) -> bool {
        UmlNotation.check_connection(&c, s, &a, &b).is_ok()
    }

    /// FR-UML-357: a legal and an illegal pair for each rule.
    #[test]
    fn fr_uml_357_connector_legality_table() {
        assert!(legal(C::Generalization, "", E::Class, E::Class));
        assert!(!legal(C::Generalization, "", E::UseCase, E::Class));
        assert!(legal(C::UseCase, "include", E::UseCase, E::UseCase));
        assert!(!legal(C::UseCase, "extend", E::Actor, E::UseCase));
        assert!(legal(C::StateFlow, "", E::State, E::StateNode));
        assert!(!legal(C::StateFlow, "", E::Class, E::Class));
        assert!(legal(C::ControlFlow, "", E::Action, E::Decision));
        assert!(!legal(C::ControlFlow, "", E::Class, E::Action));
        assert!(legal(C::Sequence, "", E::Sequence, E::Actor));
        assert!(!legal(C::Sequence, "", E::Class, E::Sequence));
        assert!(legal(C::Assembly, "", E::Port, E::Interface));
        assert!(!legal(C::Assembly, "", E::Class, E::Port));
        assert!(legal(C::Delegate, "", E::Port, E::Part));
        assert!(!legal(C::Delegate, "", E::Actor, E::Part));
        assert!(legal(C::Deployment, "", E::Artifact, E::Node));
        assert!(!legal(C::Manifest, "", E::Class, E::Artifact));
        assert!(legal(C::Package, "import", E::Package, E::Package));
        assert!(!legal(C::Package, "merge", E::Class, E::Package));
        assert!(legal(C::CommunicationPath, "", E::Node, E::Device));
        assert!(!legal(C::CommunicationPath, "", E::Class, E::Node));
        assert!(legal(
            C::Dependency,
            "represents",
            E::Collaboration,
            E::Class
        ));
        assert!(!legal(C::Dependency, "occurrence", E::Class, E::Class));
    }

    /// FR-UML-358: general relationships join any non annotation elements.
    #[test]
    fn fr_uml_358_general_relationships() {
        for c in [
            C::Dependency,
            C::Abstraction,
            C::Realisation,
            C::Usage,
            C::InformationFlow,
        ] {
            assert!(legal(c.clone(), "", E::Requirement, E::Requirement), "{c}");
            assert!(!legal(c, "", E::Note, E::Class));
        }
        assert!(legal(C::Association, "", E::Class, E::Object));
        assert!(!legal(C::Association, "", E::Action, E::Class));
        assert!(legal(C::NoteLink, "", E::Note, E::Class));
        assert!(!legal(C::NoteLink, "", E::Class, E::Class));
    }

    #[test]
    fn ownership_rules() {
        let n = UmlNotation;
        assert!(n.can_nest(&E::Class, &E::Class));
        assert!(n.can_nest(&E::Class, &E::Port));
        assert!(!n.can_nest(&E::Note, &E::Class));
        assert!(!n.can_nest(&E::Component, &E::Package));
        assert!(!n.can_nest(&E::Actor, &E::ActionPin));
        assert!(n.needs_owner(&E::Port));
        assert!(!n.needs_owner(&E::Class));
    }
}
