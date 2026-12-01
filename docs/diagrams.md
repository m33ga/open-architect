# Diagram types

Open Architect draws the UML diagram types of Enterprise Architect and stores them the way Enterprise Architect does, so a diagram keeps its type, its layout and its look when it moves between the two tools.

## How diagrams are drawn

The diagram canvas is drawn by Open Architect's own Rust renderer, not by the web view or the operating system. The renderer was calibrated against Enterprise Architect's public documentation screenshots: text metrics, line pitch, label placement, arrowheads, compartments, gradients and shadows are measured from those images and recorded in the requirements (SRS chapter 5) and in decisions [0001](decisions/0001-rendering-core.md) and [0007](decisions/0007-fidelity-calibration.md). The same renderer paints the window, the SVG and PNG exports of the [command line](cli.md) and the images that agents receive, so they all agree pixel for pixel.

Four appearance profiles are reproduced, named after what the documentation screenshots show: **Classic** (cream paper, gradient fills, Tahoma-like text), **Group style** (white paper, a fill colour per element type), **Grey line** and **Flat** (solid fills, no shadow). A project's stored diagram settings choose the profile; `open-architect export --profile VP-A|VP-B|VP-C|VP-D` overrides it.

## The types

Every diagram type below can be stored, opened, rendered and exported, and an agent can create its elements and relationships through the [MCP server](mcp.md). The table lists the element and relationship types each diagram offers (what `metamodel_describe` returns for it) and which of them have their own Toolbox pages in the desktop application. Every diagram also gets the common Toolbox pages (Note, Constraint, Text, System Boundary, Artifact, Requirement, and the common relationships such as Dependency, Realization, Trace and Note Link).

<!-- diagram types: generated, do not edit -->

| Diagram type | Elements | Relationships | Toolbox pages in the app |
|--------------|----------|---------------|--------------------------|
| Activity | Activity, Action, ActivityPartition, Decision, MergeNode, Synchronization, StateNode, ObjectNode, CentralBufferNode, DataStore, ActionPin, ActivityParameter, ExpansionRegion, InterruptibleActivityRegion, Note, Text, Boundary | ControlFlow, ObjectFlow, InterruptFlow, NoteLink | Activity, Activity Relationships |
| Analysis | Class, Activity, Action, Object, Requirement, Actor, Note, Text, Boundary | InformationFlow, Dependency, Association, ControlFlow, ObjectFlow, NoteLink | Analysis, Analysis Relationships |
| Class | Class, Interface, Enumeration, DataType, PrimitiveType, Signal, Package, Object, Constraint, Note, Text, Boundary | Association, Aggregation, Generalization, Realization, Dependency, Usage, Abstraction, Nesting, InformationFlow, Extension, NoteLink | Class, Class Relationships |
| Communication | Object, Actor, Sequence, Note, Text, Boundary | Collaboration, Association, NoteLink | Communication, Communication Relationships |
| Component | Component, Interface, Port, ProvidedInterface, RequiredInterface, Artifact, Class, Package, Note, Text, Boundary | Assembly, Delegate, Realization, Usage, Dependency, Association, InformationFlow, NoteLink | Component, Component Relationships |
| Composite Structure | Class, Part, Port, Interface, Collaboration, CollaborationOccurrence, Note, Text, Boundary | Connector, Delegate, Assembly, Dependency, Realization, NoteLink | Composite, Composite Relationships |
| Custom | Requirement, Feature (placeholder), Issue (placeholder), Change (placeholder), Defect (placeholder), Risk (placeholder), Class, Note, Text, Boundary | Realization, Dependency, Trace, Aggregation, Association, NoteLink | Custom, Custom Relationships |
| Deployment | Node, Device, ExecutionEnvironment, Artifact, DeploymentSpecification (placeholder), Component, Note, Text, Boundary | CommunicationPath, Deployment, Manifest, Dependency, Association, NoteLink | Deployment, Deployment Relationships |
| Interaction Overview | Interaction, InteractionOccurrence, Decision, MergeNode, Synchronization, StateNode, Note, Text, Boundary | ControlFlow, NoteLink | Interaction Overview, Interaction Overview Relationships |
| Object | Object, Class, Interface, Package, Note, Text, Boundary | Association, Dependency, Instantiation, NoteLink | Object, Object Relationships |
| Package | Package, Class, Interface, Note, Text, Boundary | Package, Dependency, Nesting, NoteLink | Package, Package Relationships |
| Sequence | Sequence, Actor, InteractionFragment, InteractionOccurrence, MessageEndpoint, Note, Text, Boundary | Sequence, NoteLink | Interaction, Interaction Relationships |
| State Machine | State, StateNode, StateMachine, EntryPoint, ExitPoint, Synchronization, Note, Text, Boundary | StateFlow, NoteLink | State, State Relationships |
| Timing | TimeLine, Actor, Note, Text, Boundary | Sequence, NoteLink | Timing, Timing Relationships |
| Use Case | Actor, UseCase, Package, Note, Text, Boundary | Association, Include, Extend, Generalization, Dependency, Realization, NoteLink | Use Case, Use Case Relationships |
<!-- end of diagram types -->

An element type marked *placeholder* has no notation of its own yet: it is stored and kept, and drawn as a plain rectangle with its type keyword.

## What this means today

- **Drawn with the Toolbox in the app:** class, package, object, use case, component and deployment diagrams have their own Toolbox pages; you can create, connect and arrange their elements with the mouse and keyboard.
- **Rendered faithfully, built by agents:** activity (actions, control nodes, partitions, pins, regions), state machine (states, regions, pseudostates), composite structure (parts, ports, collaborations), interaction overview and analysis diagrams. Diagrams of these types from existing projects open and render, can be edited by moving, resizing and restyling what is on them, and an agent can build them; their own Toolbox pages are not there yet.
- **Sequence and communication diagrams** (lifelines, messages, activations, combined fragments) from existing projects render faithfully. An agent can store their lifelines and messages, but a sequence diagram built that way does not draw as one yet: the lifelines show as plain boxes and the messages are missing. See [Status and roadmap](status.md).
- **Timing diagrams** are stored and opened, but their time lines have no notation yet and draw as placeholders.
- Types outside UML, such as SysML, BPMN or ArchiMate, are not drawn yet; their elements are kept in the project and shown as placeholders.

The [status page](status.md) tracks what is done and what is next.
