# Diagram types

Open Architect draws the UML diagram types of Enterprise Architect and stores them the way Enterprise Architect does, so a diagram keeps its type, its layout and its look when it moves between the two tools.

## How diagrams are drawn

The diagram canvas is drawn by Open Architect's own Rust renderer, not by the web view or the operating system. The renderer is calibrated against Enterprise Architect 17.2 itself: its exported images are measured pixel by pixel (colours, gradients, shadows, line widths, dashes, the frame and the image size) and compared with Open Architect's by `cargo xtask ea compare`. Earlier calibration against the public documentation screenshots covers text metrics, line pitch, label placement, arrowheads and compartments. The values are recorded in the requirements (SRS chapter 5) and in decisions [0001](decisions/0001-rendering-core.md) and [0007](decisions/0007-fidelity-calibration.md). The same renderer paints the window, the SVG and PNG exports of the [command line](cli.md) and the images that agents receive, so they all agree pixel for pixel.

Diagrams look the way Enterprise Architect draws them out of the box: cream fills shading darker to the right, black borders and names, grey shadows, Calibri 8 pt text and lilac notes with italic text. This is the **Enterprise Architect** profile (`EA`), the default. Four more profiles reproduce what the documentation screenshots show: **Classic** (cream paper, gradient fills, Tahoma-like text), **Group style** (white paper, a fill colour per element type), **Grey line** and **Flat** (solid fills, no shadow). The desktop application's Inspector picks one per diagram; `open-architect export --profile EA|VP-A|VP-B|VP-C|VP-D` picks one for an export. In every profile, attributes and operations are listed by name, as Enterprise Architect lists them by default (its "Sort Features Alphabetically" option). Enumeration literals keep their order, and the model keeps the order the features were created in.

A diagram that shows its own frame (Enterprise Architect's "Show diagram frame" in the diagram's properties, stored as `SF=1`) is drawn the same way too: the element that owns the diagram, placed on it, becomes the frame, titled with the diagram's kind and name ("stm Order lifecycle") and showing the owner's regions, and the saved image has no frame of its own. The frame grows over elements that stick out of it, as in Enterprise Architect. A framed sequence diagram leaves its own Interaction out and keeps the image's frame.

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
| Deployment | Node, Device, ExecutionEnvironment, Artifact, DeploymentSpecification, Component, Note, Text, Boundary | CommunicationPath, Deployment, Manifest, Dependency, Association, NoteLink | Deployment, Deployment Relationships |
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

- **Drawn with the Toolbox in the app:** every UML diagram type, and analysis and custom diagrams, has its own Toolbox pages; you can create, connect and arrange their elements with the mouse and keyboard. On a sequence, communication or timing diagram the Message tool adds a message below the ones already there.
- **Built by agents:** an agent connected over the [MCP server](mcp.md) can build every diagram type, in one `diagram_build` call or step by step. Sequence diagrams get Enterprise Architect's default layout (lifelines side by side, messages 35 px apart, activations, self messages, created and deleted lifelines, replies, combined fragments around their messages, refs over the lifelines they cover), stored so that Enterprise Architect opens them without moving anything; timing diagrams get their lifelines stacked over a shared time axis.
- **Messages** are stored the way Enterprise Architect 17.2 stores them, so they show the same labels in both programs: `name(arguments)` with `: return value` when there is one, and a reply drawn as `ok()`. A message on a communication diagram is drawn along the link between its ends, numbered `1:`, `2:`, ...; when the ends are not linked yet, Open Architect links them with an association, as Enterprise Architect needs ([how they are stored](research/sequence-storage.md)).
- **Lifelines and notes** look as they do in Enterprise Architect: rectangle heads read `name: Classifier`, a lifeline of an Actor is drawn as an Actor, boundary, control and entity lifelines get their icons (unless the stereotype comes from another profile, such as ICONIX), every stem runs down to the lowest lifeline, and notes keep their style (folded corner, pin, band or paper clip) ([the rules](research/sequence-storage.md#5-lifeline-heads-and-participant-names)).
- **Timing diagrams** draw State Lifelines stepping between their states and Value Lifelines with their values, with events, time and duration constraints, messages between lifelines and the time ruler. They are stored and drawn the way Enterprise Architect 17.2 stores and draws them: timing diagrams made in Enterprise Architect open with their timelines, and the ones Open Architect makes open in Enterprise Architect ([how they are stored](research/timing-diagrams.md)).
- Types outside UML, such as SysML, BPMN or ArchiMate, are not drawn yet; their elements are kept in the project and shown as placeholders.

The [status page](status.md) tracks what is done and what is next.
