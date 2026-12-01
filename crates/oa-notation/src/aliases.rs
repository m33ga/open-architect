//! The UML names of elements the baseline stores under another type or a
//! subtype (research sections 7.1 and 7.2): an Initial node is a
//! `StateNode` of `NType` 3 on a state machine and 100 on an activity, a
//! Lifeline is a `Sequence` element, a Combined Fragment an
//! `InteractionFragment` whose `NType` is its operator.
//!
//! The table is data (D-07): MCP accepts these names wherever it accepts
//! an element type and lists the ones of a diagram type in
//! `metamodel_describe`, and Toolbox items that create them name the same
//! stored type and subtype.

/// One UML name and how the baseline stores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementAlias {
    /// The name users and agents know.
    pub name: &'static str,
    /// Stored element type (`t_object.Object_Type`).
    pub element_type: &'static str,
    /// Stored subtype (`t_object.NType`), when it selects the notation.
    pub subtype: Option<i64>,
    /// Stereotype applied on creation.
    pub stereotype: Option<&'static str>,
    /// Stored diagram types this row applies to; empty for every type.
    pub diagrams: &'static [&'static str],
    /// What it is, for `metamodel_describe`.
    pub description: &'static str,
}

const STATE: &[&str] = &["Statechart"];
const FLOW: &[&str] = &["Activity", "InteractionOverview", "Analysis"];
const INTERACTION: &[&str] = &["Sequence"];

const fn row(
    name: &'static str,
    element_type: &'static str,
    subtype: Option<i64>,
    diagrams: &'static [&'static str],
    description: &'static str,
) -> ElementAlias {
    ElementAlias {
        name,
        element_type,
        subtype,
        stereotype: None,
        diagrams,
        description,
    }
}

/// The built-in names, the diagram specific rows of a name first.
pub const ELEMENT_ALIASES: &[ElementAlias] = &[
    row(
        "Initial",
        "StateNode",
        Some(3),
        STATE,
        "initial pseudostate (filled dot)",
    ),
    row(
        "Initial",
        "StateNode",
        Some(100),
        FLOW,
        "initial node (filled dot)",
    ),
    row(
        "Final",
        "StateNode",
        Some(4),
        STATE,
        "final state (bull's eye)",
    ),
    row(
        "Final",
        "StateNode",
        Some(101),
        FLOW,
        "activity final node (bull's eye)",
    ),
    row(
        "ActivityFinal",
        "StateNode",
        Some(101),
        FLOW,
        "activity final node (bull's eye)",
    ),
    row(
        "FlowFinal",
        "StateNode",
        Some(102),
        FLOW,
        "flow final node (circle with a cross)",
    ),
    row(
        "ShallowHistory",
        "StateNode",
        Some(5),
        STATE,
        "shallow history pseudostate (H)",
    ),
    row(
        "History",
        "StateNode",
        Some(5),
        STATE,
        "shallow history pseudostate (H)",
    ),
    row(
        "DeepHistory",
        "StateNode",
        Some(15),
        STATE,
        "deep history pseudostate (H*)",
    ),
    row(
        "Junction",
        "StateNode",
        Some(10),
        STATE,
        "junction pseudostate (small dot)",
    ),
    row(
        "Choice",
        "StateNode",
        Some(11),
        STATE,
        "choice pseudostate (diamond)",
    ),
    row(
        "Terminate",
        "StateNode",
        Some(12),
        STATE,
        "terminate pseudostate (cross)",
    ),
    row("Synch", "StateNode", Some(6), STATE, "synch state"),
    row("Fork", "Synchronization", None, &[], "fork bar"),
    row("Join", "Synchronization", None, &[], "join bar"),
    row("Merge", "MergeNode", None, &[], "merge node (diamond)"),
    row(
        "Pin",
        "ActionPin",
        None,
        &[],
        "pin on an Action (give it the Action as owner)",
    ),
    row(
        "InputPin",
        "ActionPin",
        None,
        &[],
        "input pin on an Action (owner: the Action)",
    ),
    row(
        "OutputPin",
        "ActionPin",
        None,
        &[],
        "output pin on an Action (owner: the Action)",
    ),
    row(
        "Partition",
        "ActivityPartition",
        None,
        &[],
        "swimlane; put actions inside it",
    ),
    row(
        "Swimlane",
        "ActivityPartition",
        None,
        &[],
        "swimlane; put actions inside it",
    ),
    row(
        "AcceptEvent",
        "Event",
        Some(0),
        &[],
        "accept event action (notched pentagon)",
    ),
    row(
        "SendSignal",
        "Event",
        Some(1),
        &[],
        "send signal action (pentagon)",
    ),
    row(
        "Lifeline",
        "Sequence",
        None,
        &[],
        "lifeline: head and dashed stem",
    ),
    row(
        "StateLifeline",
        "TimeLine",
        Some(0),
        &[],
        "timing diagram state lifeline: `states` top to bottom, `transitions` [{time, state}]",
    ),
    row(
        "ValueLifeline",
        "TimeLine",
        Some(1),
        &[],
        "timing diagram value lifeline: `states` are its values, `transitions` [{time, state}]",
    ),
    row(
        "CombinedFragment",
        "InteractionFragment",
        None,
        INTERACTION,
        "combined fragment (alt, opt, loop, par, ...): set `operator` and `operands`",
    ),
    row(
        "Fragment",
        "InteractionFragment",
        None,
        INTERACTION,
        "combined fragment (alt, opt, loop, par, ...): set `operator` and `operands`",
    ),
    row(
        "InteractionUse",
        "InteractionOccurrence",
        None,
        &[],
        "interaction use (ref frame)",
    ),
    row(
        "Ref",
        "InteractionOccurrence",
        None,
        &[],
        "interaction use (ref frame)",
    ),
    row(
        "Continuation",
        "InteractionState",
        None,
        &[],
        "continuation",
    ),
    row(
        "Endpoint",
        "MessageEndpoint",
        None,
        &[],
        "end of a lost or found message",
    ),
    row(
        "SystemBoundary",
        "Boundary",
        None,
        &[],
        "system boundary; put use cases inside it",
    ),
    ElementAlias {
        name: "Stereotype",
        element_type: "Class",
        subtype: None,
        stereotype: Some("stereotype"),
        diagrams: &[],
        description: "stereotype of a profile (a Class with «stereotype»)",
    },
    ElementAlias {
        name: "Metaclass",
        element_type: "Class",
        subtype: None,
        stereotype: Some("metaclass"),
        diagrams: &[],
        description: "metaclass a stereotype extends (a Class with «metaclass»)",
    },
];

/// How to build a diagram of a stored type with `diagram_build`, for
/// `metamodel_describe` and the tool descriptions.
pub fn diagram_guide(diagram_type: &str) -> Option<&'static str> {
    Some(match diagram_type {
        "Sequence" => {
            "diagram_build type Sequence: elements Lifeline (with `classifier` for `name : \
             Class`) and Actor, left to right in the order given; connectors of type Message in \
             time order, each with `kind` synchronous (default), asynchronous, reply, create or \
             delete, `arguments` and, for replies, the returned value as the name. A \
             CombinedFragment element has `operator` (alt, opt, loop, par, break, ...) and \
             `operands` (guards); messages inside it name it in `fragment` (and `operand`, 0 \
             first); a fragment inside a fragment uses `in` and `operand`. An InteractionUse \
             goes after `after` messages and spans the lifelines named in `covers` (every \
             lifeline there is at its height when omitted). The layout spaces lifelines, messages, activations \
             and fragments as Enterprise Architect draws them; never give coordinates."
        }
        "Collaboration" => {
            "diagram_build type Communication: Object or Lifeline elements, connectors of type \
             Message in order (numbered 1, 2, ... on the link joining the two objects; the \
             link is drawn even without an Association)."
        }
        "Timing" => {
            "diagram_build type Timing: StateLifeline elements with `states` (top to bottom) \
             and `transitions` [{time, state, event, time_constraint, duration_constraint}] in \
             time order (a transition at time 0 sets the starting state, otherwise it is the \
             first state), ValueLifeline elements whose `states` are their values; Message \
             connectors between lifelines with `send_time` and `receive_time`. The lifelines \
             are stacked top down in the order given and the time axis runs from 0 to a \
             little after the last time; never give coordinates."
        }
        "Activity" => {
            "diagram_build type Activity: Initial, Action, Decision, Merge, Fork, Join, Final, \
             FlowFinal, ObjectNode; ControlFlow (with `guard`) and ObjectFlow connectors. \
             Swimlanes are Partition elements; put nodes in a lane with `in`. Pins and \
             parameters go `in` their Action or Activity and sit on its border."
        }
        "Statechart" => {
            "diagram_build type State Machine: Initial, State, Choice, Junction, History, \
             Final; Transition connectors with `name` (the trigger), `guard`. Substates go \
             `in` their composite State; `operands` names a State's regions."
        }
        "Use Case" => {
            "diagram_build type Use Case: Actor and UseCase elements, a SystemBoundary with \
             the use cases `in` it; Association between actors and use cases, Include and \
             Extend between use cases, Generalization."
        }
        "CompositeStructure" => {
            "diagram_build type Composite Structure: a Class with Part elements `in` it \
             (`classifier` gives `name : Type`) and Port elements `in` it (drawn on its \
             border); Connector joins Parts and Ports."
        }
        "InteractionOverview" => {
            "diagram_build type Interaction Overview: Initial, InteractionUse (ref frames) or \
             Interaction elements, Decision, Merge, Fork, Join, Final, joined by ControlFlow \
             connectors with guards."
        }
        "Package" => {
            "diagram_build type Package: Package elements (created as packages) with Class or \
             Package elements `in` them; Dependency with stereotype import or merge."
        }
        "Deployment" => {
            "diagram_build type Deployment: Node, Device, ExecutionEnvironment, Artifact; \
             nest with `in` a Node; CommunicationPath between nodes, Deployment from an \
             artifact to its node."
        }
        "Component" => {
            "diagram_build type Component: Component and Interface elements; Realization from \
             the providing component to the interface, Usage from the requiring one; Ports \
             `in` a Component."
        }
        "Object" => {
            "diagram_build type Object: Object elements with `classifier` (name : Class), \
             joined by Association links."
        }
        "Logical" => {
            "diagram_build type Class: Class, Interface, Enumeration (literals are untyped \
             attributes), DataType; Association with ends, Composition and Aggregation (source \
             is the part), Generalization, Realization, Dependency. For a UML profile: \
             Metaclass and Stereotype elements and Extension from the stereotype to the \
             metaclass."
        }
        _ => return None,
    })
}

/// The interaction operators of a Combined Fragment by `NType` (UML
/// order; research section 7.2, subtype 0 `alt` observed).
pub const FRAGMENT_OPERATORS: [&str; 12] = [
    "alt", "opt", "break", "par", "loop", "critical", "neg", "assert", "strict", "seq", "ignore",
    "consider",
];

/// The stored subtype of an interaction operator, case insensitive.
pub fn fragment_operator(name: &str) -> Option<i64> {
    let wanted = name.trim();
    FRAGMENT_OPERATORS
        .iter()
        .position(|o| o.eq_ignore_ascii_case(wanted))
        .and_then(|i| i64::try_from(i).ok())
}

/// The row for `name` on a diagram of stored type `diagram_type` (any
/// diagram when `None`): a row for that diagram type, else the first
/// row of the name. Case and spaces are ignored.
pub fn element_alias(name: &str, diagram_type: Option<&str>) -> Option<&'static ElementAlias> {
    let wanted: String = name.chars().filter(|c| !c.is_whitespace()).collect();
    let mut rows = ELEMENT_ALIASES
        .iter()
        .filter(|a| a.name.eq_ignore_ascii_case(&wanted));
    let first = rows.clone().next()?;
    Some(
        diagram_type
            .and_then(|d| rows.find(|a| a.diagrams.contains(&d)))
            .unwrap_or(first),
    )
}

/// The names a diagram of stored type `diagram_type` offers beyond its
/// stored types: rows for that diagram type, and rows for every diagram
/// whose stored type the diagram's toolbox lists.
pub fn aliases_for(diagram_type: &str, toolbox: &[String]) -> Vec<&'static ElementAlias> {
    let mut out: Vec<&'static ElementAlias> = Vec::new();
    for a in ELEMENT_ALIASES {
        let fits = if a.diagrams.is_empty() {
            toolbox.iter().any(|t| t == a.element_type)
                && !ELEMENT_ALIASES
                    .iter()
                    .any(|b| b.name == a.name && !b.diagrams.is_empty())
        } else {
            a.diagrams.contains(&diagram_type)
        };
        if fits && !out.iter().any(|o| o.name == a.name) {
            out.push(a);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{aliases_for, element_alias, fragment_operator};
    use crate::NotationRegistry;

    #[test]
    fn initial_and_final_depend_on_the_diagram() {
        assert_eq!(
            element_alias("Initial", Some("Statechart"))
                .unwrap()
                .subtype,
            Some(3)
        );
        assert_eq!(
            element_alias("initial", Some("Activity")).unwrap().subtype,
            Some(100)
        );
        assert_eq!(
            element_alias("Final", Some("Activity")).unwrap().subtype,
            Some(101)
        );
        assert_eq!(element_alias("Final", None).unwrap().subtype, Some(4));
        assert_eq!(
            element_alias("Flow Final", None).unwrap().subtype,
            Some(102)
        );
        assert!(element_alias("Class", None).is_none());
        assert_eq!(fragment_operator("Loop"), Some(4));
        assert_eq!(fragment_operator("nope"), None);
    }

    /// Every row names a stored type, and its subtype selects a notation
    /// the type has.
    #[test]
    fn rows_name_types_with_notation() {
        let r = NotationRegistry::builtin();
        let m = r.metamodel();
        for a in super::ELEMENT_ALIASES {
            assert!(m.element_type(a.element_type).is_some(), "{}", a.name);
            let kind = m.element_kind_for(a.element_type, a.subtype.unwrap_or(0));
            assert_ne!(kind, crate::ElementKind::Placeholder, "{}", a.name);
        }
        let activity: Vec<&str> = aliases_for("Activity", &m.toolbox("Activity").unwrap().elements)
            .iter()
            .map(|a| a.name)
            .collect();
        assert!(
            activity.contains(&"Initial") && activity.contains(&"Fork"),
            "{activity:?}"
        );
        assert!(!activity.contains(&"ShallowHistory"), "{activity:?}");
    }
}
