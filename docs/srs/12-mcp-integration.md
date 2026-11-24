# 12. MCP integration

Area code: `MCP`. This chapter has no counterpart in the baseline product. It specifies the built-in Model Context Protocol server through which Claude (Claude Desktop, Claude Code, claude.ai connectors) and any other MCP client can inspect and build models. Protocol baseline: Model Context Protocol specification revision 2025-06-18 or later, with backward negotiation to earlier revisions the client requests.

Design principles:

- The MCP server uses the same command layer as the user interface. Anything an AI client changes is validated, undoable and visible exactly like a manual edit.
- Tools work at the level of modeling intent (create a class with these attributes, connect these two elements, lay out this diagram), not at the level of database rows.
- An AI client never needs to compute pixel coordinates. Placement is automatic unless coordinates are given.
- Every result that can be seen can be returned as an image, so the client can check its own work.

## 12.1 Server, transports and lifecycle

Open Architect exposes one MCP server implementation in two hosting modes: inside the running desktop application (live mode, changes appear on screen) and as a headless process over a project file (headless mode, no window).

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MCP-001 | The product shall include an MCP server that implements the lifecycle (initialize, initialized, ping, shutdown), capability negotiation and JSON-RPC 2.0 framing of the MCP specification. | The MCP Inspector connects, completes initialization and lists tools, resources and prompts without protocol errors. | P1 |
| FR-MCP-002 | The server shall support the stdio transport through a command line entry point `open-architect mcp [--project <path>]` that runs headless and writes only protocol messages to standard output. | Claude Desktop configured with that command lists the server's tools; no non-protocol bytes appear on stdout. | P1 |
| FR-MCP-003 | The server shall support the Streamable HTTP transport, hosted by the running desktop application, bound to 127.0.0.1 on a user configurable port (default 7421). | With the application open, a Streamable HTTP client connects to `http://127.0.0.1:7421/mcp` and calls a tool. | P1 |
| FR-MCP-004 | When the stdio entry point starts while the desktop application has the same project open, it shall proxy to the running application instead of opening the file a second time, so that edits are live and the file is not written by two processes. | Start the app with a project, start the stdio server for the same file, create an element by tool call: it appears in the open Browser without reload. | P1 |
| FR-MCP-005 | In headless mode the server shall open, create and save project files without any window, on a machine with no display. | On a CI machine without a display, a script creates a project, adds a diagram and exports a PNG through MCP calls only. | P1 |
| FR-MCP-006 | The HTTP transport shall require a bearer token generated per installation, shall reject requests without it with HTTP 401, and shall validate the `Origin` header to prevent DNS rebinding. | A request without the token is refused; a request with a foreign Origin is refused. | P1 |
| FR-MCP-007 | The HTTP transport shall be disabled until the user enables it in settings, and shall never bind to a non-loopback address unless the user explicitly sets one and confirms a warning. | Fresh install: port closed. After enabling: port open on loopback only. | P1 |
| FR-MCP-008 | The server shall declare `tools`, `resources` (with `subscribe` and `listChanged`), `prompts` and `logging` capabilities, and shall send `notifications/resources/updated` when a subscribed resource changes. | A subscribed client receives an update notification after the user edits the subscribed diagram by hand. | P2 |
| FR-MCP-009 | The server shall support several concurrent client sessions, serialising write operations and tagging each write with its session. | Two clients create elements concurrently; both succeed and the model is consistent. | P2 |
| FR-MCP-010 | The server shall report its name `open-architect`, its version and human readable instructions that explain the model concepts and the recommended tool order. | The initialize result contains `serverInfo` and non-empty `instructions`. | P1 |
| FR-MCP-011 | Every tool shall declare a JSON Schema for its input and for its structured output, a title, and the annotations `readOnlyHint`, `destructiveHint` and `idempotentHint` with correct values. | Schema validation of all tool definitions passes; delete tools carry `destructiveHint: true`. | P1 |
| FR-MCP-012 | Tool errors caused by invalid input or model rules shall be returned as tool results with `isError: true` and a message that names the offending argument and states how to correct it; protocol errors shall be reserved for protocol faults. | Connecting two elements with a connector type the rules forbid returns an actionable error result, not a JSON-RPC error. | P1 |
| FR-MCP-013 | List results shall be paginated with an opaque cursor and a default page size of 100 items, and every list tool shall accept a `limit`. | Listing a package with 1,000 elements returns pages and a `nextCursor`. | P1 |
| FR-MCP-014 | The product shall provide a one click "Connect Claude" action that writes the server entry into the Claude Desktop configuration and shows the equivalent `claude mcp add` command for Claude Code, after showing the exact change and receiving confirmation. | After the action, Claude Desktop shows the Open Architect server; the previous configuration file is kept as a backup. | P1 |
| FR-MCP-015 | The product shall ship an MCP Bundle (`.mcpb`) manifest so the server can be installed into Claude Desktop as an extension. | The bundle installs in Claude Desktop and its tools are callable. | P2 |

## 12.2 Addressing and reading the model

Model items are addressed by GUID. Every item also has a stable, human readable path (`Model/Package/Element`) accepted wherever a GUID is.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MCP-020 | The server shall provide `project_info` returning the project path, format, name, root packages, counts of packages, elements, connectors and diagrams, enabled technologies and whether unsaved changes exist. | Result matches the open project. | P1 |
| FR-MCP-021 | The server shall provide `project_open`, `project_create` (optionally from a model pattern) and `project_save` in headless mode; in live mode `project_open` and `project_create` shall ask the user to confirm in the application. | A headless client creates, saves and reopens a project. | P1 |
| FR-MCP-022 | The server shall provide `package_list` returning the child packages, elements and diagrams of a package with id, name, type, stereotype and child counts, to a requested depth (default 1). | The tree returned equals the Browser tree. | P1 |
| FR-MCP-023 | The server shall provide `element_get` returning all properties of an element: type, name, alias, stereotypes, notes, status, version, author, scope, abstract flag, attributes, operations with parameters, tagged values, constraints, scenarios, owner package, parent element, child elements, the connectors attached with their other ends, and the diagrams it appears on. | Output equals what the Properties, Features and Relationships panels show. | P1 |
| FR-MCP-024 | The server shall provide `connector_get` returning type, name, stereotypes, direction, both end elements, both roles (name, multiplicity, aggregation, navigability, scope), guard, notes, constraints and tagged values. | Output equals the connector properties shown in the application. | P1 |
| FR-MCP-025 | The server shall provide `diagram_list` (by package or whole model, filter by type) and `diagram_get` returning the diagram's properties, its diagram objects (element id, name, type, x, y, width, height, z-order, parent) and its diagram links (connector id, type, source, target, line style, waypoints, hidden flag). | Geometry values equal the application's. | P1 |
| FR-MCP-026 | The server shall provide `model_search` with a text query and optional filters for item kind, element type, stereotype, package scope, tagged value, status and modified date, searching name, alias and notes. | A known element is found by a fragment of its notes. | P1 |
| FR-MCP-027 | The server shall provide `model_query` executing a read only SQL SELECT against the repository tables, rejecting any statement that is not a single SELECT, with a row limit (default 500). | A SELECT on `t_object` returns rows; an UPDATE is refused. | P2 |
| FR-MCP-028 | The server shall provide `element_relationships` returning, for an element, the related elements reachable within N hops (default 1, maximum 5) filtered by connector type and direction. | Result equals the Traceability view to the same depth. | P2 |
| FR-MCP-029 | The server shall provide `metamodel_describe` returning, for a given technology or diagram type, the element types and connector types available, their properties, permitted stereotypes and the connection rules between them. | For a Class diagram the result lists Class, Interface, Enumeration and so on, and states that Generalization may join two Classes. | P1 |
| FR-MCP-030 | The server shall expose resources with the URI scheme `oa://`: `oa://project`, `oa://package/{guid}`, `oa://element/{guid}`, `oa://connector/{guid}`, `oa://diagram/{guid}` (JSON), `oa://diagram/{guid}/image.png` and `oa://diagram/{guid}/image.svg`, plus resource templates for these. | A client lists the templates and reads a diagram image resource. | P1 |
| FR-MCP-031 | The server shall provide `selection_get` in live mode, returning the diagram currently open and the elements and connectors currently selected by the user. | With two elements selected in the application, the tool returns those two ids. | P1 |

## 12.3 Changing the model

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MCP-040 | The server shall provide `package_create`, `package_update`, `package_move` and `package_delete`. | Each change is visible in the Browser. | P1 |
| FR-MCP-041 | The server shall provide `element_create` accepting type, name, owner (package or parent element), and optionally stereotypes, alias, notes, status, scope, abstract flag, attributes, operations and tagged values in one call. | A class with three attributes and two operations is created by one call. | P1 |
| FR-MCP-042 | The server shall provide `element_update` (partial update of any property), `element_move` (to another package or parent), `element_delete`, and `element_change_type`. | Updating only `notes` leaves all other properties unchanged. | P1 |
| FR-MCP-043 | The server shall provide `feature_add`, `feature_update`, `feature_remove` and `feature_reorder` for attributes, operations and operation parameters, covering type, scope, static, multiplicity, initial value, return type, parameter direction, stereotype and notes. | An operation is added with two typed parameters and appears in the class compartment. | P1 |
| FR-MCP-044 | The server shall provide `connector_create` accepting type, source, target and optional name, stereotypes, direction, both roles with multiplicity, aggregation and navigability, guard and notes; `connector_update`; `connector_reverse`; and `connector_delete`. | A composition with multiplicities `1` and `0..*` is created by one call and renders with a filled diamond. | P1 |
| FR-MCP-045 | The server shall validate every change against the same rules as the user interface (permitted connector ends, owner rules, name uniqueness options, locks, strict syntax option) and refuse violations with an explanatory error. | A Generalization between a Use Case and a Class is refused when strict UML syntax is on. | P1 |
| FR-MCP-046 | The server shall provide `tagged_value_set` and `tagged_value_remove` for elements, connectors, attributes, operations, packages and diagrams. | A tagged value set by tool appears in the Tagged Values panel. | P1 |
| FR-MCP-047 | The server shall provide `stereotype_apply` and `stereotype_remove`, resolving stereotypes by qualified name `Profile::Stereotype`, and applying the profile's default tagged values and appearance. | Applying `BPMN2.0::Activity` yields the BPMN task appearance and tagged values. | P2 |
| FR-MCP-048 | The server shall provide `model_apply` executing an ordered batch of create, update and delete operations atomically, with local aliases so later operations can refer to items created earlier in the same batch. | A batch creating 20 classes and 25 connectors either fully applies or leaves the model unchanged. | P1 |
| FR-MCP-049 | Every MCP write shall be recorded in the undo history as one named step per tool call (one step for a whole batch), attributed to the MCP session. | After a batch call, a single Undo in the application reverts the whole batch. | P1 |
| FR-MCP-050 | The server shall provide `undo` and `redo` restricted to steps made by the calling session, and `changes_list` returning the steps made by the session. | A client undoes its own last step; steps made by the user are not affected. | P2 |
| FR-MCP-051 | The server shall provide `model_validate` running model validation on a package, diagram or element and returning the findings with severity, rule id, item id and message. | Findings equal those of the application's validation command. | P2 |
| FR-MCP-052 | The server shall provide `model_import` and `model_export` for XMI and the native exchange format, limited to file paths inside directories the user allowed. | A package is exported to XMI and imported into another project through tool calls. | P2 |

## 12.4 Building diagrams

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MCP-060 | The server shall provide `diagram_create` accepting a diagram type (any type listed by `metamodel_describe`), name, owner package or element, and optional diagram properties. | A Sequence diagram is created under a named package. | P1 |
| FR-MCP-061 | The server shall provide `diagram_update`, `diagram_delete` and `diagram_copy` (shallow or deep). | A deep copy contains new elements; a shallow copy shows the same elements. | P1 |
| FR-MCP-062 | The server shall provide `diagram_add_elements` placing existing elements on a diagram, each with optional x, y, width and height; when a position is omitted the server shall choose a free position that does not overlap existing objects, and when a size is omitted it shall use the element type's default size enlarged to fit its visible content. | Ten elements added without coordinates do not overlap and are fully legible. | P1 |
| FR-MCP-063 | Connectors between elements shown on the same diagram shall appear automatically when both ends are present, as in the application; the server shall provide `diagram_set_link` to hide or show a connector on a diagram and to set its line style, waypoints and label visibility. | Adding the second end of an association to a diagram shows the association line. | P1 |
| FR-MCP-064 | The server shall provide `diagram_move_objects` to set position, size, z-order and nesting of diagram objects, and `diagram_remove_objects` to remove objects from a diagram without deleting them from the model. | A removed object is still in the Browser. | P1 |
| FR-MCP-065 | The server shall provide `diagram_layout` applying any automatic layout algorithm of chapter 6 with its options, defaulting to the layered directed layout, to the whole diagram or to a selection. | After the call a 30 class diagram has no overlapping elements and few crossing lines; the result equals the application's layout command. | P1 |
| FR-MCP-066 | The server shall provide `diagram_render` returning the diagram, or a region of it, as PNG image content (default scale 1.0, maximum longer side 4,096 pixels, scale reduced automatically to fit) or as SVG text, rendered by the same renderer as the application. | The image returned is pixel identical to the application's image export at the same scale. | P1 |
| FR-MCP-067 | The server shall provide `diagram_set_appearance` setting per object fill colour, line colour, line width, font and the visibility of compartments and features, and per diagram display options. | A fill colour set by tool is shown and persists after reload. | P1 |
| FR-MCP-068 | The server shall provide `diagram_build` creating a complete diagram in one call from a declarative description: diagram type, name, elements (new or existing, with features), connectors and an optional layout choice; it shall create missing model items, place them, lay the diagram out and return the diagram id with a rendered image. | One call with a 12 class description produces a correct, laid out class diagram and its image. | P1 |
| FR-MCP-069 | The server shall provide `sequence_build` accepting lifelines and an ordered list of messages (kind, name, arguments, return, activation), fragments (alt, opt, loop, par and the other interaction operators, with guards and nesting), and shall compute lifeline spacing, message ordering, activations and fragment bounds automatically. | A 6 lifeline, 20 message description with a nested alt in a loop renders with correct ordering and fragment boxes. | P1 |
| FR-MCP-070 | The server shall provide `sequence_insert_message` and `sequence_remove_message` that insert or remove a message at a position and shift later messages. | A message inserted at position 3 becomes message 3 and later messages renumber. | P2 |
| FR-MCP-071 | The server shall provide builders for flow style diagrams (`flow_build` for Activity, State Machine and BPMN process diagrams) accepting nodes, edges with guards, and containers (partitions, regions, pools, lanes), with automatic layout that respects containment. | A BPMN description with two pools and five lanes renders with every task inside its lane. | P2 |
| FR-MCP-072 | The server shall provide `diagram_add_note` creating notes, text elements, boundaries and legends on a diagram, optionally attached to an element or connector. | A note attached to a class shows the dashed note link. | P1 |
| FR-MCP-073 | The server shall provide `diagram_from_text` importing PlantUML and Mermaid class, sequence, state, activity, use case and component descriptions into model items and a laid out diagram. | A PlantUML class description becomes real classes, features and connectors, not an image. | P2 |
| FR-MCP-074 | The server shall provide `diagram_export` writing a diagram to a file in any image format of chapter 6 inside a directory the user allowed. | The file exists and equals the application's export. | P1 |
| FR-MCP-075 | In live mode the server shall provide `diagram_open` that brings a diagram to the front in the application and optionally selects given objects, so the user can follow the work. | The application shows the requested diagram with the objects selected. | P1 |

## 12.5 Access to the other functional areas

The MCP surface grows with the product. Each functional area exposes its main operations when that area is delivered.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MCP-080 | The server shall provide tools to generate source code for a package or element and to reverse engineer source files or directories into the model. | A class is generated to a Java file and read back through tool calls. | P3 |
| FR-MCP-081 | The server shall provide tools to generate DDL for a data model and to import a database schema. | DDL text is returned for a table package. | P3 |
| FR-MCP-082 | The server shall provide tools to run a model transformation and a document or HTML report with a named template. | A DOCX report is produced for a package. | P3 |
| FR-MCP-083 | The server shall provide tools to read and update requirements, their status and their trace links, and to return a relationship matrix between two packages. | A matrix between requirements and use cases is returned as a table. | P4 |
| FR-MCP-084 | The server shall provide tools to read and add tests, maintenance items, resource allocations and discussions on elements. | A test case added by tool appears in the Testing panel. | P4 |
| FR-MCP-085 | The server shall provide tools to start, step and stop a model simulation and to read its state. | A state machine simulation is stepped and the active state is returned. | P4 |
| FR-MCP-086 | The server shall provide a tool to run a model script by name with arguments, subject to user approval per script. | An approved script runs and its output is returned. | P4 |
| FR-MCP-087 | The server shall provide tools to create a baseline, compare a package with a baseline and return the differences. | The differences list an element added since the baseline. | P5 |
| FR-MCP-088 | Every command registered in the application's command registry shall be either exposed through an MCP tool or listed in a maintained exclusion list with a reason, and a test shall fail when a command is in neither. | The coverage test passes. | P2 |

## 12.6 Prompts and guidance

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MCP-090 | The server shall offer MCP prompts for common tasks: model a system from a text description, draw a class diagram from source code, draw a sequence diagram for a scenario, review a diagram against UML rules, document a package, and explain a diagram. | The prompts are listed by a client and produce a working conversation in Claude Desktop. | P2 |
| FR-MCP-091 | The server instructions and tool descriptions shall teach the recommended workflow: inspect with `metamodel_describe`, build with the declarative builders, verify with `diagram_render`, then refine. | Given only the server's own descriptions, Claude produces a valid class diagram from a one paragraph description in an evaluation run. | P1 |
| FR-MCP-092 | The product shall include an evaluation suite of at least 30 modeling tasks that drives the MCP server through a real MCP client and scores the resulting models and renders, and the suite shall run in headless mode. | The suite runs from one command and reports a score per task. | P2 |
| FR-MCP-093 | The product shall ship a Claude skill (a `SKILL.md` with examples) that documents modeling with Open Architect through MCP, installable into Claude Code. | The skill is discovered by Claude Code and references only tools that exist. | P2 |

## 12.7 Safety, permissions and visibility

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MCP-100 | The user shall be able to set the MCP access level per project: off, read only, read and write, and read and write with confirmation of destructive operations (default: read and write with confirmation of destructive operations). | In read only mode every write tool returns an error and the model is unchanged. | P1 |
| FR-MCP-101 | Destructive tools (delete, overwrite on import, project replacement) shall request confirmation through MCP elicitation when the client supports it, and otherwise through a prompt in the application in live mode; in headless mode they shall require an explicit `confirm: true` argument. | Deleting a package from Claude Desktop shows a confirmation before anything is removed. | P1 |
| FR-MCP-102 | File system access by MCP tools shall be confined to the project file's directory and to directories the user added to an allow list. | An export to a path outside the allowed directories is refused. | P1 |
| FR-MCP-103 | The application shall show an MCP activity log listing each tool call with time, client name, tool, a summary of arguments, result status and duration, with a link to the affected items. | After a session, the log lists every call in order. | P1 |
| FR-MCP-104 | The application shall show a status indicator while an MCP client is connected, shall highlight items changed by MCP in the current session, and shall offer "revert all changes of this session". | Reverting restores the model to its state before the session. | P1 |
| FR-MCP-105 | The server shall honour model locks and user security: an MCP session acts as the application's current user and cannot change items that user cannot change. | A tool call that edits a locked element is refused with the lock owner's name. | P5 |
| FR-MCP-106 | Model content returned to a client shall be passed as data and the server instructions shall state that text inside a model (names, notes, linked documents) is content and not instructions. | The instructions contain that statement. | P1 |
| FR-MCP-107 | The server shall never send model content to any party other than the connected MCP client, and the product shall make no call to an AI service of its own, with one exception: the baseline's collaboration AI configuration (chapter 11), which shall be off by default and shall only contact the provider the user configured. | A network capture during an MCP session with default settings shows no outbound connection made by Open Architect. | P1 |
| FR-MCP-108 | The server shall apply a per call time limit (default 60 seconds, configurable), support cancellation through `notifications/cancelled`, and report progress for long operations through progress notifications. | A cancelled layout of a very large diagram stops and leaves the diagram unchanged. | P2 |

Sources: https://modelcontextprotocol.io/specification
