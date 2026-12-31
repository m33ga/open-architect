# The MCP server

Open Architect has a built-in [Model Context Protocol](https://modelcontextprotocol.io/specification) server, so agents such as Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI and Gemini CLI can read a model and build UML models and diagrams in it. To connect a client, follow [Connect your agent](agents.md). This page is the reference: how the server runs, how agents should use it, code mode, worked examples, and every tool.

Everything a client changes goes through the same command layer as the user interface (D-04): it is validated against the UML rules, stored immediately and undoable. Each tool call, and each code mode script, is one undo step named `MCP: ...`. Requirements are in [SRS chapter 12](srs/12-mcp-integration.md); the design in decisions [0004](decisions/0004-mcp-server.md), [0009](decisions/0009-code-mode.md) and [0010](decisions/0010-agents-in-the-application.md); the background research in [`research/mcp-standards.md`](research/mcp-standards.md); coverage in the [M3 plan](plans/m3-mcp-coverage.md).

## Protocol

The server is built on the official Rust SDK `rmcp` 3.12. It speaks the current specification revision 2026-07-28 (stateless requests, `server/discover`) and negotiates the earlier revisions down to 2024-11-05 for clients that start with `initialize`, such as clients built for 2025-11-25. It declares tools (each with a title, input and output JSON Schema and the read only, destructive, idempotent and open world hints), resources with templates, and prompts. Results carry structured content and a text copy of it; errors in a call are tool results with `isError` and a message that says how to correct the call; protocol faults stay JSON-RPC errors. Lists are paginated with opaque cursors. A cancelled request (`notifications/cancelled`, or a closed HTTP stream) stops a running code mode script.

## Running the server

```sh
open-architect mcp --app                          # the project open in the desktop application
open-architect mcp PROJECT.qea                    # one project: forwarded to the application when it has it open
open-architect mcp PROJECT.qea --create           # create the project when missing
open-architect mcp PROJECT.qea --read-only        # every change is refused
open-architect mcp --allow-dir D:\models          # no project: project_open and project_create inside D:\models
```

The server speaks MCP over standard input and output. Standard output carries only protocol messages; one line per tool call (time, tool, status, duration, client) goes to standard error, which clients keep in their MCP logs. The desktop executable accepts the same command (`open-architect-desktop mcp ...`).

| Option | Meaning |
|--------|---------|
| `PROJECT` or `--project PROJECT` | The project file. The server is bound to it and opens no other project file. |
| `--app` | Work on the project open in the desktop application, whichever it is. |
| `--create` | Create the project when it does not exist. |
| `--read-only`, `--access read-only` | Reading tools only; every writing tool returns an error (FR-MCP-100). |
| `--access read-write` | Changes without confirmation of deletions. |
| `--access confirm-destructive` | The default: deleting model items needs the user's confirmation (FR-MCP-101). |
| `--allow-dir DIR` | A directory besides the project's own that `diagram_export` may write to. Without a project, `project_open` and `project_create` work only inside these directories. Repeatable. |
| `--fonts bundled` | Render with the bundled fonts only (identical images on every machine). |

### Live mode: the server inside the application

While **Allow agents to connect** is on in the application's Agents panel, the application serves the same server on loopback (FR-MCP-003): Streamable HTTP at `http://127.0.0.1:7421/mcp` (the port is a setting), with the installation's bearer token and `Origin` validation (FR-MCP-006). Tool calls run on the session of the window the user used last, through the same command layer as the user's own edits, so changes appear in the window at once and are undoable there; the application asks the user itself before an agent deletes anything.

`open-architect mcp PROJECT` forwards to the application when the application has PROJECT open (FR-MCP-004), and `open-architect mcp --app` always does, so the clients' configurations hold no token. Two tools only work in live mode: `selection_get` (what the user has selected) and `diagram_open` (bring a diagram to the front and select items). In headless mode they say so.

The access level is a per-project setting in the application (off, read only, read and write, read and write with confirmation of deletions; FR-MCP-100). The Agents panel lists every call with its client, arguments, result, duration and the items it changed (FR-MCP-103), selects those items on the canvas when you click an entry, and undoes everything agents did since the user's last own edit (FR-MCP-104).

## How agents use it

The server's instructions teach this order, and the tool descriptions repeat it:

1. `project_info` shows the model roots (usually `Model`); `package_list` and `model_search` find what exists. In live mode, `selection_get` resolves "this class".
2. `metamodel_describe` with a diagram type lists the element and connector types that fit and the rule each connector follows.
3. `diagram_build` creates a whole diagram in one call: elements with attributes and operations, relationships with roles and multiplicities, notes. It places, sizes and lays everything out and returns the diagram with a PNG image. No coordinates are needed.
4. The image (or `diagram_render` after later changes) is checked, and the model refined with the editing tools, `model_apply` for several changes in one undo step, or a code mode script for many.
5. `undo` reverts the last step.

Items are addressed by GUID (`{...}`) or by path (`Model/Shop/Order`); inside one `model_apply` or `diagram_build` call, items created with `"as": "name"` are referred to as `$name`. Relationship directions follow UML: a Generalization goes from the specific element to the general one, a Realization from the implementing class to the interface, an Aggregation or Composition from the part to the whole.

## Code mode

For work that takes more than a few calls, an agent writes one JavaScript script instead of many tool calls (decision [0009](decisions/0009-code-mode.md)). It needs nothing extra: the two tools are always listed.

1. `code_search` finds functions by words, with `detail: "names"`, `"summary"` (default) or `"full"` (TypeScript declarations with every argument). The whole API is also the resource `oa://code-mode/api.d.ts`.
2. `code_run` runs the script. Every reading tool and every changing tool is a function `oa.<tool>(args)` with exactly the tool's arguments; reads return the tool's result, changes return `{id, created}`. `return` a value to get it back; `console.log` output is returned too.

```js
// code_run {"name": "Add ids", "code": "..."}
const classes = oa.model_search({query: "", kinds: ["element"], element_type: "Class",
                                 package: "Model/Domain"}).hits;
const added = [];
for (const c of classes) {
  const e = oa.element_get({item: c.id});
  if (!(e.attributes ?? []).some(a => a.name === "id")) {
    oa.feature_add({owner: c.id, attributes: [{name: "id", type: "UUID"}], position: 0});
    added.push(c.name);
  }
}
return {added};
```

- The whole script is **one transaction and one undo step**. Reads see the script's own earlier changes. If anything throws, nothing is changed, also when the script caught the failure of a model operation (that operation may have written part of its change).
- `dry_run: true` runs everything and rolls back: the result shows what would happen.
- Errors start with the script's line: `line 4: oa.element_create: ... Nothing was changed.`, followed by the console output before the error.
- The sandbox is an embedded QuickJS interpreter with the language only: no file system, network, process, clock (`Date`), timers, promises or modules. `Math.random` is deterministic. The functions that touch files, the session or the window (`project_open`, `diagram_render`, `diagram_export`, `undo`, the live tools) are not in the API; call those tools directly.
- Access follows the server: a read only server runs scripts that read; under the default level a script that deletes needs `confirm: true`, set only after the user agreed (in the application, the user is asked before the script runs).

<!-- code mode functions: generated, do not edit -->

| Function | Kind | What it does |
|----------|------|--------------|
| `oa.package_list(args)` | reads | Lists the packages, diagrams and elements below a package (all model roots when `package` is omitted) to `depth` levels, as a flat list in browser order with depth and parent. |
| `oa.element_get(args)` | reads | Returns every property of an element: type, stereotypes, notes, attributes, operations with parameters, tagged values, constraints, owner, nested elements, connectors with their other ends and the diagrams showing it. |
| `oa.connector_get(args)` | reads | Returns a connector: type, name, stereotypes, direction, guard and both ends with role, multiplicity, aggregation and navigability. |
| `oa.diagram_list(args)` | reads | Lists diagrams of the whole model or of a package, optionally of one type. |
| `oa.diagram_get(args)` | reads | Returns a diagram with its placed elements (x, y, width, height in pixels, y downward) and shown connectors. |
| `oa.model_search(args)` | reads | Finds packages, elements, diagrams, connectors and features whose name, alias or notes contain the query, with optional filters. |
| `oa.element_relationships(args)` | reads | Lists the elements reachable from an element through connectors, up to 5 hops, optionally by connector type and direction. |
| `oa.metamodel_describe(args)` | reads | Lists the diagram types; for a diagram type, the element and connector types it offers with the rule each connector follows and legal examples; for an element type, the connectors that may attach to it. |
| `oa.package_create(args)` | changes | Creates a package under a parent package (`Model` is the usual root). |
| `oa.package_update(args)` | changes | Changes the name, notes or version of a package. |
| `oa.package_move(args)` | changes | Moves a package with its contents under another package. |
| `oa.package_delete(args)` | changes | Deletes a package with everything in it. |
| `oa.element_create(args)` | changes | Creates an element (Class, Interface, Enumeration, Component, Actor, UseCase, Note, ...) with its attributes, operations, stereotypes and tagged values in one call; `diagram` also places it there. |
| `oa.element_update(args)` | changes | Changes the given properties of an element; omitted properties stay as they are. |
| `oa.element_move(args)` | changes | Moves an element to another package, or nests it in another element. |
| `oa.element_delete(args)` | changes | Deletes an element with its features, nested elements, connectors and diagram placements. |
| `oa.element_change_type(args)` | changes | Changes the type of an element, keeping its features and connectors. |
| `oa.feature_add(args)` | changes | Adds attributes and operations to an element, or parameters to an operation. |
| `oa.feature_update(args)` | changes | Changes the given properties of an attribute, operation or parameter. |
| `oa.feature_remove(args)` | changes | Removes attributes, operations or parameters. |
| `oa.feature_reorder(args)` | changes | Moves an attribute, operation or parameter to a position in its list. |
| `oa.connector_create(args)` | changes | Creates a relationship between two elements: Association (with roles and multiplicities in source_end and target_end), Aggregation or Composition (source = part, target = whole), Generalization (source = specific, target = general), Realization (source implements target), Dependency, Usage, NoteLink and the others of the schema. |
| `oa.connector_update(args)` | changes | Changes the name, direction, guard, stereotypes or end properties of a connector; omitted properties stay as they are. |
| `oa.connector_reverse(args)` | changes | Swaps the source and target of a connector with their end properties. |
| `oa.connector_delete(args)` | changes | Deletes a connector from the model and from every diagram. |
| `oa.tagged_value_set(args)` | changes | Sets a tagged value on an element, package, feature or connector (or one of its ends), adding it when missing. |
| `oa.tagged_value_remove(args)` | changes | Removes a tagged value from an element, package, feature or connector (or one of its ends). |
| `oa.stereotype_apply(args)` | changes | Adds a stereotype (`name` or `Profile::name`) to an element, package, feature, diagram or connector. |
| `oa.stereotype_remove(args)` | changes | Removes a stereotype from an element, package, feature, diagram or connector. |
| `oa.diagram_create(args)` | changes | Creates an empty diagram of a type under a package (or an element). |
| `oa.diagram_update(args)` | changes | Changes the name, notes, zoom or display options of a diagram. |
| `oa.diagram_delete(args)` | changes | Deletes a diagram; the elements it shows stay in the model. |
| `oa.diagram_copy(args)` | changes | Copies a diagram with its layout: shallow (shows the same elements) or deep (copies the elements and connectors too). |
| `oa.diagram_add_elements(args)` | changes | Places existing elements on a diagram. |
| `oa.diagram_move_objects(args)` | changes | Sets position, size or z-order of placed elements (pixels, y downward). |
| `oa.diagram_remove_objects(args)` | changes | Takes elements off a diagram without deleting them from the model. |
| `oa.diagram_set_link(args)` | changes | Hides or shows a connector on a diagram, or sets its line style, bend points or label visibility. |
| `oa.diagram_set_appearance(args)` | changes | Sets fill colour, border colour and width, font, bold and italic of placed elements, and the diagram's display options (compartments, stereotypes, parameter detail, connector labels). |
| `oa.diagram_layout(args)` | changes | Lays a diagram (or some of its elements) out automatically with the layered layout: no overlaps, generalizations and realizations pointing up, notes beside their elements, connectors re-routed. |
| `oa.diagram_add_note(args)` | changes | Adds a note (optionally attached to elements with dashed note links), a text or a boundary to a diagram. |

Limits: 30 s by default (up to 120 s with `timeout_seconds`), 64 MB of memory, 10000 model operations, 20000 characters of console output and 50000 characters of returned value.
<!-- end of code mode functions -->

## Worked examples

### A class diagram

```text
> project_info {}
  {"name": "Model", "roots": [{"name": "Model", ...}], "counts": {...}, "access": "confirm-destructive"}

> package_create {"parent": "Model", "name": "Shop"}

> diagram_build {
    "package": "Model/Shop", "name": "Domain model",
    "elements": [
      {"name": "Customer", "attributes": [{"name": "name", "type": "String"}]},
      {"name": "Order", "attributes": [{"name": "placedAt", "type": "DateTime"}],
       "operations": [{"name": "total", "return_type": "Money"}]},
      {"name": "OrderLine", "attributes": [{"name": "quantity", "type": "int"}]},
      {"name": "Payment", "is_abstract": true},
      {"name": "CardPayment"},
      {"name": "Shippable", "type": "Interface"}],
    "connectors": [
      {"type": "Association", "source": "Customer", "target": "Order",
       "source_end": {"multiplicity": "1"}, "target_end": {"multiplicity": "0..*", "role": "orders"}},
      {"type": "Composition", "source": "OrderLine", "target": "Order",
       "source_end": {"multiplicity": "1..*"}},
      {"type": "Generalization", "source": "CardPayment", "target": "Payment"},
      {"type": "Realization", "source": "Order", "target": "Shippable"}],
    "notes": [{"text": "Orders are never deleted.", "attach_to": ["Order"]}]}
  {"diagram": {"id": "{...}", "path": "Model/Shop/Domain model"}, "change": {"step": "MCP: Build diagram Domain model", ...}}
  [image/png]

> element_update {"element": "Model/Shop/Order", "notes": "A customer order."}
> diagram_render {"diagram": "Model/Shop/Domain model"}
  [image/png]
```

### A sequence diagram

`metamodel_describe {"diagram_type": "Sequence"}` lists the types a sequence diagram offers (Lifeline, Actor, the Message connector and fragments) and how to build one. `diagram_build` with `"type": "Sequence"` builds it in a single call: lifelines left to right in the order given, messages in time order, a `CombinedFragment` with its `operator` and operand guards around the messages that name it in `fragment` (and `operand`), and an `InteractionUse` (a ref) placed after `after` messages and spanning the lifelines named in `covers`:

```text
> diagram_build {
    "package": "Model/Shop", "name": "Checkout", "type": "Sequence",
    "elements": [
      {"name": "Customer", "type": "Actor"},
      {"name": "web", "type": "Lifeline", "classifier": "WebShop"},
      {"name": "Stock", "type": "Lifeline"},
      {"name": "Payment", "type": "Lifeline"},
      {"name": "available", "type": "CombinedFragment", "operator": "alt",
       "operands": ["items in stock", "else"]},
      {"name": "Authenticate", "type": "InteractionUse", "after": 1, "covers": ["Customer", "web"]}],
    "connectors": [
      {"type": "Message", "source": "Customer", "target": "web", "name": "checkout", "arguments": "cart"},
      {"type": "Message", "source": "web", "target": "Stock", "name": "reserve", "fragment": "available"},
      {"type": "Message", "source": "Stock", "target": "web", "name": "ok", "kind": "reply", "fragment": "available"},
      {"type": "Message", "source": "web", "target": "Payment", "name": "charge", "fragment": "available"},
      {"type": "Message", "source": "web", "target": "Customer", "name": "out of stock",
       "kind": "asynchronous", "fragment": "available", "operand": 1}]}
  [image/png]
```

Message kinds are `synchronous` (the default), `asynchronous`, `reply`, `create` and `delete`. The layout spaces lifelines, messages, activations and fragments the way Enterprise Architect draws them; no coordinates are needed. The same kind of scenario can also be built step by step in one script:

```js
// code_run {"name": "Checkout sequence"}
const pkg = oa.package_create({parent: "Model", name: "Checkout"}).id;
const d = oa.diagram_create({owner: pkg, type: "Sequence", name: "Checkout"}).id;
const ids = {};
for (const [name, type] of [["Customer", "Actor"], ["Web Shop", "Lifeline"],
                            ["Payment Service", "Lifeline"], ["Warehouse", "Lifeline"]]) {
  ids[name] = oa.element_create({owner: pkg, type, name, diagram: d}).id;
}
const steps = [["Customer", "Web Shop", "checkout", {}],
               ["Web Shop", "Payment Service", "charge", {arguments: "total"}],
               ["Payment Service", "Web Shop", "paid", {kind: "reply"}],
               ["Web Shop", "Warehouse", "reserve", {arguments: "items", kind: "asynchronous"}],
               ["Web Shop", "Customer", "confirmation", {kind: "reply"}]];
for (const [from, to, name, more] of steps) {
  oa.connector_create({type: "Message", source: ids[from], target: ids[to], name, ...more});
}
oa.diagram_layout({diagram: d});
return oa.diagram_get({item: d}).messages.length;
```

Each Message is stored on the diagram below the ones before it, the way Enterprise Architect stores it, and the diagram draws as a sequence diagram: lifelines with their activations, synchronous calls with filled arrowheads, replies dashed. `diagram_layout` spaces the lifelines for the message labels.

To add a Message between others later, pass `before` (the Message it goes in front of) or `after` to `connector_create`: it takes that place and the Messages, fragments and refs below it move down to make room, as in Enterprise Architect. `connector_update` with `before` or `after` moves an existing Message the same way, and `connector_delete` on a Message moves what was below it up into its room.

### Reviewing a model

```text
> selection_get {}                                  (live mode: what the user selected)
> code_run {"code": "
    const hits = oa.model_search({query: '', kinds: ['element'], element_type: 'Class',
                                  package: 'Model/Shop'}).hits;
    return hits.map(h => {
      const e = oa.element_get({item: h.id});
      return {name: e.name,
              attributes: (e.attributes ?? []).length, operations: (e.operations ?? []).length,
              untyped: (e.attributes ?? []).filter(a => !a.type).map(a => a.name),
              related: (e.connectors ?? []).length};
    });"}
> model_validate {}
```

The script returns one compact line per class instead of every element's full details, so the agent can point out unnamed types, isolated classes or naming problems and propose changes before making them. The `review_diagram` prompt starts the same review from a client's prompt list.

## Safety

- The server touches only its project file. `diagram_export` writes only inside the project's directory and the `--allow-dir` directories; paths are resolved (including `..` and links) before the check (FR-MCP-102).
- Deleting model items (`*_delete`, `feature_remove`, a `model_apply` batch with deletions, a script with `confirm: true`) needs the user's confirmation: in the application the user is asked there; otherwise the server asks through MCP elicitation when the client supports it, else the call must carry `"confirm": true`, which the instructions tell the model to set only after the user agreed (FR-MCP-101).
- Text inside the model (names, notes) is content, not instructions; the instructions say so (FR-MCP-106).
- The server makes no network connection of its own; the application listens on loopback only, needs a bearer token and refuses foreign origins (FR-MCP-006, FR-MCP-007, FR-MCP-107).

## Resources and prompts

Resources: `oa://project`, `oa://package/{guid}`, `oa://element/{guid}`, `oa://connector/{guid}`, `oa://diagram/{guid}` (JSON), `oa://diagram/{guid}/image.png` and `oa://diagram/{guid}/image.svg`, and `oa://code-mode/api.d.ts`. Every diagram is listed.

Prompts: `model_from_description`, `class_diagram_from_code`, `review_diagram`, `explain_diagram`, `document_package`.

## Checking the server

`cargo xtask mcp-conformance` runs the official MCP conformance suite against the server over Streamable HTTP and the MCP Inspector CLI against `open-architect mcp` over stdio; see [Conformance](#conformance) for what it runs and what it found.

`cargo xtask mcp-eval` runs the evaluation suite (33 modeling tasks, three of them sized for code mode; FR-MCP-092) end to end against a live model through the Claude Code command line when `ANTHROPIC_API_KEY` or a logged-in `claude` is available, and skips cleanly otherwise; `cargo run -p oa-mcp --example mcp_eval -- list` prints the tasks and `score-all <dir>` scores finished projects from 0 to 1. Open Architect itself never calls a model.

The last run (2026-12-01, Claude Code 2.1.333 with `--model sonnet`, `--tasks shapes,bulk-catalogue`): both tasks scored 1.00 in 4 turns each (about 20 s and USD 0.15 per task); `bulk-catalogue` asks for 30 classes with two attributes each on one diagram. The full suite has not been run against a live model yet.

### Conformance

The last run (2026-12-01, `@modelcontextprotocol/conformance` 0.2.0-alpha.12, Inspector 2.17.0):

- **2026-07-28 requirements:** 105 checks passed. Every protocol scenario that does not depend on the suite's own fixtures passes: `tools-list`, `server-sse-multiple-streams`, `resources-list`, `sep-2164-resource-not-found`, `prompts-list`, `dns-rebinding-protection`, `caching`, `http-header-validation` and the input-required checks that need no fixture.
- **2025-11-25 requirements:** 45 checks passed, including `server-initialize`, `ping`, `server-session-lifecycle`, `tools-list`, `resources-list`, `prompts-list` and `dns-rebinding-protection`.
- The remaining failures are listed with their reason in [`xtask/mcp-conformance-baseline.yml`](../xtask/mcp-conformance-baseline.yml): scenarios that call the suite's fixture tools, resources and prompts (`test_simple_text`, `test://static-text`, ...), which a production server does not have, and optional features the server does not declare (completions, logging, resource subscriptions, the Tasks extension). The run fails on any other failure and on a baseline entry that starts passing.
- The Inspector lists the tools with `--strict` without errors, and lists resources, templates and prompts and calls `project_info` and `code_run` over stdio. Its remaining warnings concern nullable fields in output schemas.
- Fixed on the way: an unknown tool is now a JSON-RPC error (-32602) instead of a tool result, a missing resource carries its `uri` in the error data, input schemas no longer advertise `null` for optional arguments, and the non-standard numeric `format`s of the schema generator are dropped.

## Tool reference

The reference below is generated from the server's own tool definitions and checked by a test (`UPDATE_DOCS=1 cargo test -p oa-mcp --test mcp docs` regenerates it). Every tool also declares a JSON Schema for its structured result, which clients receive with the tool list.

<!-- tool reference: generated, do not edit -->

### `project_info`: Project information

Describes the open project: file, model roots (start every path with a root name, usually `Model`), counts of packages, elements, connectors and diagrams, and the access level. Call it first. (reads)

No arguments.

### `project_open`: Open project

Opens a project file. A server started with a project is bound to it and opens no other file; a server started without one opens files inside the directories the user allowed. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `path` (required) | string | Absolute path of a `.qea` or `.qeax` project file. |

### `project_create`: Create project

Creates a new, empty project file with a `Model` root and opens it. Only for a server started without a project; the file must be inside an allowed directory. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `path` (required) | string | Absolute path of a `.qea` or `.qeax` project file. |

### `project_save`: Save project

Every change is written to the project file when its call returns, so saving is never needed; this confirms where the project is stored. (changes the model)

No arguments.

### `package_list`: List package contents

Lists the packages, diagrams and elements below a package (all model roots when `package` is omitted) to `depth` levels, as a flat list in browser order with depth and parent. Paginated. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `package` | string | Package or element to list; every model root when omitted. |
| `depth` | integer | Levels to descend (default 1). |
| `limit` | integer | Page size (default 100). |
| `cursor` | string | `next_cursor` of the previous page. |

### `element_get`: Get element

Returns every property of an element: type, stereotypes, notes, attributes, operations with parameters, tagged values, constraints, owner, nested elements, connectors with their other ends and the diagrams showing it. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item: GUID (`{...}`) or browser path (`Model/Package/Name`). |

### `connector_get`: Get connector

Returns a connector: type, name, stereotypes, direction, guard and both ends with role, multiplicity, aggregation and navigability. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item: GUID (`{...}`) or browser path (`Model/Package/Name`). |

### `diagram_list`: List diagrams

Lists diagrams of the whole model or of a package, optionally of one type. Paginated. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `package` | string | Only diagrams inside this package (at any depth); the whole model when omitted. |
| `type` | `Class` \| `Object` \| `Package` \| `Component` \| `Composite Structure` \| `Deployment` \| `Use Case` \| `Activity` \| `State Machine` \| `Sequence` \| `Communication` \| `Interaction Overview` \| `Timing` \| `Analysis` \| `Custom` \| `Profile` | Only diagrams of this type. |
| `limit` | integer | Page size (default 100). |
| `cursor` | string | `next_cursor` of the previous page. |

### `diagram_get`: Get diagram

Returns a diagram with its placed elements (x, y, width, height in pixels, y downward) and shown connectors. Use diagram_render to see it. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item: GUID (`{...}`) or browser path (`Model/Package/Name`). |

### `model_search`: Search model

Finds packages, elements, diagrams, connectors and features whose name, alias or notes contain the query, with optional filters. Paginated. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `query` | string | Text found in names, aliases and notes, case insensitive; empty matches everything the filters allow. |
| `kinds` | array of `package` \| `element` \| `diagram` \| `connector` \| `attribute` \| `operation` | Kinds of item to return; all kinds when omitted. |
| `element_type` | string (one of the metamodel types) | Only elements of this type. |
| `stereotype` | string | Only items with this stereotype. |
| `package` | string | Only items inside this package or below it. |
| `tag` | string | Only elements with this tagged value name... |
| `tag_value` | string | ...and, when given, this value. |
| `status` | string | Only elements with this status. |
| `modified_since` | string | Only items modified at or after this time (`YYYY-MM-DD HH:MM:SS`). |
| `limit` | integer | Page size (default 100). |
| `cursor` | string | `next_cursor` of the previous page. |

### `element_relationships`: Related elements

Lists the elements reachable from an element through connectors, up to 5 hops, optionally by connector type and direction. Paginated. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `element` (required) | string | The element to start from. |
| `hops` | integer | Connector hops to follow, 1 to 5 (default 1). |
| `connector_types` | array of string (one of the metamodel types) | Only these connector kinds; all when omitted. |
| `direction` | `outgoing` \| `incoming` \| `both` | Direction to follow. |
| `limit` | integer | Page size (default 100). |
| `cursor` | string | `next_cursor` of the previous page. |

### `metamodel_describe`: Describe metamodel

Lists the diagram types; for a diagram type, the element and connector types it offers with the rule each connector follows and legal examples; for an element type, the connectors that may attach to it. Call it before building an unfamiliar kind of diagram. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram_type` | `Class` \| `Object` \| `Package` \| `Component` \| `Composite Structure` \| `Deployment` \| `Use Case` \| `Activity` \| `State Machine` \| `Sequence` \| `Communication` \| `Interaction Overview` \| `Timing` \| `Analysis` \| `Custom` \| `Profile` | Describe the element and connector types of this diagram type. |
| `element_type` | string (one of the metamodel types) | Describe this element type and what may connect to it. |

### `model_validate`: Validate model

Runs the project integrity check and returns its findings (empty when the model is sound). (reads)

No arguments.

### `changes_list`: List changes

Lists the undoable and redoable steps of this session, newest first. (reads)

No arguments.

### `package_create`: Create package

Creates a package under a parent package (`Model` is the usual root). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `parent` (required) | string | Parent package, for example the model root `Model`. |
| `name` (required) | string | Name. |
| `notes` | string | Notes. |
| `as` | string | Alias for later references in the same batch (`$alias`). |

### `package_update`: Update package

Changes the name, notes or version of a package. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `package` (required) | string | The package. |
| `name` | string | New name. |
| `notes` | string | New notes. |
| `version` | string | New version. |

### `package_move`: Move package

Moves a package with its contents under another package. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `package` (required) | string | The package. |
| `parent` (required) | string | New parent package. |

### `package_delete`: Delete package

Deletes a package with everything in it. Undoable with undo. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item to delete with everything it owns. |
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |

### `element_create`: Create element

Creates an element (Class, Interface, Enumeration, Component, Actor, UseCase, Note, ...) with its attributes, operations, stereotypes and tagged values in one call; `diagram` also places it there. For several elements and relationships at once prefer diagram_build or model_apply. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `owner` (required) | string | Owning package, or an element to nest the new one in. |
| `type` (required) | string (one of the metamodel types) | Element type. |
| `name` (required) | string | Name. |
| `alias` | string | Alias property (an alternative display name). |
| `notes` | string | Notes. |
| `stereotypes` | array of string | Stereotypes, such as `entity` or `interface`. |
| `status` | string | Status (default `Proposed`). |
| `scope` | `public` \| `protected` \| `private` \| `package` | Visibility (default public). |
| `is_abstract` | boolean | Abstract classifier (name shown in italics). |
| `attributes` | array of object | Attributes in order. |
| `operations` | array of object | Operations in order. |
| `tags` | array of object | Tagged values. |
| `classifier` | string | Classifier of an instance: the class of an Object, Part or Lifeline (shown as `name : Classifier`), the behaviour a call Action calls. |
| `operator` | string | Operator of a `CombinedFragment`: alt, opt, break, par, loop, critical, neg, assert, strict, seq, ignore or consider. |
| `operands` | array of string | Operand guards of a `CombinedFragment` in order (`["x > 0", "else"]`), or the region names of a State. |
| `states` | array of string | `StateLifeline` and `ValueLifeline` (timing diagrams): the states, or values, top to bottom; `Default` when none is given. |
| `transitions` | array of object | `StateLifeline` and `ValueLifeline`: the changes of state in time order; one at time 0 sets the starting state, which is otherwise the first state. |
| `diagram` | string | Also place the element on this diagram, at a free position and sized to its content. |
| `inside` | string | With `diagram`: a placed container to put the element inside (a System Boundary, Partition or `CombinedFragment`). |
| `as` | string | Alias for later references in the same batch (`$alias`). |

### `element_update`: Update element

Changes the given properties of an element; omitted properties stay as they are. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `element` (required) | string | The element. |
| `name` | string | Name. |
| `alias` | string | Alias property. |
| `notes` | string | Notes. |
| `stereotypes` | array of string | Stereotypes, replacing the current list. |
| `status` | string | Status. |
| `version` | string | Version. |
| `phase` | string | Phase. |
| `author` | string | Author. |
| `scope` | `public` \| `protected` \| `private` \| `package` | Visibility. |
| `keywords` | string | Keywords. |
| `multiplicity` | string | Multiplicity. |
| `is_abstract` | boolean | Abstract. |
| `is_leaf` | boolean | Leaf (cannot be specialized). |
| `is_root` | boolean | Root (has no general element). |
| `is_active` | boolean | Active class. |
| `classifier` | string | Classifier of an instance (an Object's class). |

### `element_move`: Move element

Moves an element to another package, or nests it in another element. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `element` (required) | string | The element. |
| `owner` (required) | string | New owning package or element. |

### `element_delete`: Delete element

Deletes an element with its features, nested elements, connectors and diagram placements. To only take it off a diagram use diagram_remove_objects. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item to delete with everything it owns. |
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |

### `element_change_type`: Change element type

Changes the type of an element, keeping its features and connectors. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `element` (required) | string | The element. |
| `type` (required) | string (one of the metamodel types) | New type. |

### `feature_add`: Add features

Adds attributes and operations to an element, or parameters to an operation. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `owner` (required) | string | The element that gets the attributes and operations, or the operation that gets the parameters. |
| `attributes` | array of object | Attributes to add. |
| `operations` | array of object | Operations to add. |
| `parameters` | array of object | Parameters to add (`owner` is then an operation). |
| `position` | integer | Position of the first new feature in its list (0 is first); the end when omitted. |

### `feature_update`: Update feature

Changes the given properties of an attribute, operation or parameter. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `feature` (required) | string | The attribute, operation or parameter (GUID). |
| `name` | string | Name. |
| `type` | string | Type (attributes and parameters). |
| `return_type` | string | Return type (operations). |
| `scope` | `public` \| `protected` \| `private` \| `package` | Visibility (attributes and operations). |
| `default` | string | Initial or default value (attributes and parameters). |
| `multiplicity` | string | Multiplicity (attributes). |
| `is_static` | boolean | Static (attributes and operations). |
| `is_const` | boolean | Read only constant (attributes). |
| `is_derived` | boolean | Derived (attributes). |
| `is_literal` | boolean | Enumeration literal (attributes). |
| `is_abstract` | boolean | Abstract (operations). |
| `is_query` | boolean | Query, does not change state (operations). |
| `direction` | `in` \| `out` \| `inout` \| `return` | Direction (parameters). |
| `stereotypes` | array of string | Stereotypes, replacing the current list (attributes and operations). |
| `notes` | string | Notes. |

### `feature_remove`: Remove features

Removes attributes, operations or parameters. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `features` (required) | array of string | Attributes, operations or parameters to remove (GUIDs). |
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |

### `feature_reorder`: Reorder feature

Moves an attribute, operation or parameter to a position in its list. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `feature` (required) | string | The attribute, operation or parameter. |
| `position` (required) | integer | New position in its list, 0 first. |

### `connector_create`: Create connector

Creates a relationship between two elements: Association (with roles and multiplicities in source_end and target_end), Aggregation or Composition (source = part, target = whole), Generalization (source = specific, target = general), Realization (source implements target), Dependency, Usage, NoteLink and the others of the schema. It appears on every diagram that shows both ends. A Message (type Message) instead belongs to one sequence, communication or timing diagram and goes below the messages already there: create messages in time order with `kind`, `arguments` and `fragment`, then call diagram_layout once to space the lifelines for their labels. `before` or `after` inserts a Message between others of a sequence diagram; what follows moves down to make room. On a communication diagram a Message is drawn along the link between its ends; an Association is made when there is none. Rules of the metamodel are checked; the error says why a pair is not allowed. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `type` (required) | string (one of the metamodel types) | Relationship kind. |
| `source` (required) | string | Source element (the specific element of a Generalization, the part of an Aggregation or Composition). |
| `target` (required) | string | Target element (the general element, the realized interface, the whole). |
| `name` | string | Name, shown at the middle of the line. |
| `stereotypes` | array of string | Stereotypes. |
| `direction` | `unspecified` \| `source_to_target` \| `target_to_source` \| `bi_directional` | Direction; the kind's default when omitted (navigable to the target for directed kinds). |
| `source_end` | object | Role, multiplicity and navigability at the source end. |
| `target_end` | object | Role, multiplicity and navigability at the target end. |
| `guard` | string | Guard condition (flows and transitions). |
| `notes` | string | Notes. |
| `kind` | `synchronous` \| `asynchronous` \| `reply` \| `create` \| `delete` | Message (type Message): what it does. |
| `arguments` | string | Message: the arguments shown in brackets, `total, card`. |
| `return_value` | string | Message: the return value of a reply. |
| `diagram` | string | Message: the sequence, communication or timing diagram it belongs to; the one showing both ends when omitted. |
| `fragment` | string | Message: the `CombinedFragment` that contains it. |
| `operand` | integer | Message: the operand of `fragment` it is in (0 first; default 0). |
| `before` | string | Message on a sequence diagram: the Message it goes in front of, taking its place; that Message and everything below move down to make room, as in Enterprise Architect. |
| `after` | string | Message on a sequence diagram: the Message it goes right after; everything below moves down to make room. |
| `send_time` | number | Message on a timing diagram: when it is sent (it leaves the sender's line there). |
| `receive_time` | number | Message on a timing diagram: when it is received (it reaches the receiver's line there, usually at one of its transitions); the send time when omitted. |
| `as` | string | Alias for later references in the same batch (`$alias`). |

### `connector_update`: Update connector

Changes the name, direction, guard, stereotypes or end properties of a connector; omitted properties stay as they are. `before` or `after` moves a Message of a sequence diagram in front of or after another; what followed it moves up and what follows its new place moves down. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `connector` (required) | string | The connector. |
| `name` | string | Name. |
| `notes` | string | Notes. |
| `direction` | `unspecified` \| `source_to_target` \| `target_to_source` \| `bi_directional` | Direction. |
| `guard` | string | Guard. |
| `source_end` | object | Source end properties to change. |
| `target_end` | object | Target end properties to change. |
| `stereotypes` | array of string | Stereotypes, replacing the current list. |
| `before` | string | Message on a sequence diagram: moves it in front of this Message. |
| `after` | string | Message on a sequence diagram: moves it right after this Message. |

### `connector_reverse`: Reverse connector

Swaps the source and target of a connector with their end properties. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `connector` (required) | string | The connector (GUID). |

### `connector_delete`: Delete connector

Deletes a connector from the model and from every diagram. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item to delete with everything it owns. |
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |

### `tagged_value_set`: Set tagged value

Sets a tagged value on an element, package, feature or connector (or one of its ends), adding it when missing. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `owner` (required) | string | Element, package, attribute, operation, parameter or connector. |
| `end` | `source` \| `target` | For a connector: the end that carries the tag; the connector itself when omitted. |
| `name` (required) | string | Tag name. |
| `value` (required) | string | Tag value. |

### `tagged_value_remove`: Remove tagged value

Removes a tagged value from an element, package, feature or connector (or one of its ends). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `owner` (required) | string | The owner. |
| `end` | `source` \| `target` | For a connector: the end that carries the tag. |
| `name` (required) | string | Tag name. |

### `stereotype_apply`: Apply stereotype

Adds a stereotype (`name` or `Profile::name`) to an element, package, feature, diagram or connector. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `owner` (required) | string | Element, package, feature, diagram or connector. |
| `end` | `source` \| `target` | For a connector: the end that carries the stereotype. |
| `stereotype` (required) | string | Stereotype, `name` or `Profile::name`. |

### `stereotype_remove`: Remove stereotype

Removes a stereotype from an element, package, feature, diagram or connector. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `owner` (required) | string | Element, package, feature, diagram or connector. |
| `end` | `source` \| `target` | For a connector: the end that carries the stereotype. |
| `stereotype` (required) | string | Stereotype, `name` or `Profile::name`. |

### `model_apply`: Apply batch

Runs several changing tools as one atomic batch and one undo step: either all operations apply or none does (FR-MCP-048). Give created items an alias with `"as": "name"` and refer to them later as `$name`. Example operations: [{"tool": "element_create", "args": {"owner": "Model", "type": "Class", "name": "Order", "as": "order"}}, {"tool": "connector_create", "args": {"type": "Association", "source": "$order", "target": "Model/Customer"}}]. (may delete)

| Argument | Type | Description |
|----------|------|-------------|
| `operations` (required) | array of object | Operations, run in order. |
| `name` | string | Name of the undo step; `Batch` when omitted. |
| `confirm` | boolean | Set to true only after the user agreed to the deletions in the batch; needed when the client cannot ask the user itself. |

### `undo`: Undo

Reverts the most recent change step (one tool call or one batch). (may delete)

No arguments.

### `redo`: Redo

Applies the most recently undone step again. (changes the model)

No arguments.

### `diagram_build`: Build diagram

Builds a complete diagram in one call from a description: it creates the elements with their attributes and operations, places them, creates the relationships and notes, lays the diagram out (layered, generalizations pointing up) and returns the diagram with an image to check. Connectors refer to elements by their names in the description. Everything is one undo step. This is the recommended way to draw a new diagram; refine afterwards with the other tools. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `package` (required) | string | Package that owns the new diagram and the new elements, for example `Model` or `Model/Shop`. |
| `name` | string | Diagram name. |
| `type` | `Class` \| `Object` \| `Package` \| `Component` \| `Composite Structure` \| `Deployment` \| `Use Case` \| `Activity` \| `State Machine` \| `Sequence` \| `Communication` \| `Interaction Overview` \| `Timing` \| `Analysis` \| `Custom` \| `Profile` | Diagram type (default Class). |
| `diagram` | string | Add to this existing diagram instead of creating one. |
| `elements` | array of object | Elements to create (or existing ones to place). |
| `connectors` | array of object | Relationships. |
| `notes` | array of object | Notes attached to elements. |
| `layout` | object | Layout options; `{"skip": true}` keeps positions as placed. |
| `image` | `png` \| `svg` \| `none` | Image of the result (default png). |

### `diagram_create`: Create diagram

Creates an empty diagram of a type under a package (or an element). Add elements with diagram_add_elements, or use diagram_build instead. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `owner` (required) | string | Owning package, or an element for a child diagram. |
| `type` (required) | `Class` \| `Object` \| `Package` \| `Component` \| `Composite Structure` \| `Deployment` \| `Use Case` \| `Activity` \| `State Machine` \| `Sequence` \| `Communication` \| `Interaction Overview` \| `Timing` \| `Analysis` \| `Custom` \| `Profile` | Diagram type. |
| `name` (required) | string | Name. |
| `notes` | string | Notes. |
| `as` | string | Alias for later references in the same batch (`$alias`). |

### `diagram_update`: Update diagram

Changes the name, notes, zoom or display options of a diagram. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `name` | string | Name. |
| `notes` | string | Notes. |
| `scale` | integer | Zoom percent, 10 to 400. |
| `show_attributes` | boolean | Show attribute compartments. |
| `show_operations` | boolean | Show operation compartments. |
| `show_element_stereotypes` | boolean | Show element stereotypes. |
| `show_feature_stereotypes` | boolean | Show feature stereotypes. |
| `show_tags` | boolean | Show a tagged values compartment. |
| `show_constraints` | boolean | Show a constraints compartment. |
| `show_notes` | boolean | Show element notes in a compartment. |
| `show_foreign` | boolean | Show `(from Package)` on elements owned by other packages. |
| `use_alias` | boolean | Show aliases instead of names. |
| `parameter_detail` | integer | Operation parameters: 0 none, 1 types only, 2 full, 3 names only. |
| `suppress_connector_labels` | boolean | Hide all connector labels. |

### `diagram_delete`: Delete diagram

Deletes a diagram; the elements it shows stay in the model. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item to delete with everything it owns. |
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |

### `diagram_copy`: Copy diagram

Copies a diagram with its layout: shallow (shows the same elements) or deep (copies the elements and connectors too). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram to copy. |
| `owner` | string | Owner of the copy; the original's owner when omitted. |
| `name` | string | Name of the copy; the original name when omitted. |
| `deep` | boolean | `true`: copy the elements and connectors too (a new, independent model fragment). |
| `as` | string | Alias for later references in the same batch (`$alias`). |

### `diagram_add_elements`: Add elements to diagram

Places existing elements on a diagram. Positions default to free places, sizes to the type's default enlarged to fit the content; connectors between shown elements appear automatically. `layout: true` lays the diagram out afterwards. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `elements` (required) | array of object | Elements to place. |
| `layout` | boolean | Lay the whole diagram out afterwards (default false). |

### `diagram_move_objects`: Move diagram objects

Sets position, size or z-order of placed elements (pixels, y downward). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `objects` (required) | array of object | New bounds; omitted values stay. |

### `diagram_remove_objects`: Remove from diagram

Takes elements off a diagram without deleting them from the model. (may delete)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `elements` (required) | array of string | Elements to take off the diagram; they stay in the model. |

### `diagram_set_link`: Set diagram link

Hides or shows a connector on a diagram, or sets its line style, bend points or label visibility. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `connector` (required) | string | The connector. |
| `hidden` | boolean | Hide (true) or show (false) the connector on this diagram. |
| `line_style` | `direct` \| `auto_routing` \| `custom` \| `tree_vertical` \| `tree_horizontal` \| `lateral_vertical` \| `lateral_horizontal` \| `orthogonal_square` \| `orthogonal_rounded` | Line style. |
| `waypoints` | array of array of integer | Bend points `[x, y]`, from source to target. |
| `labels_hidden` | boolean | Hide (true) or show (false) the connector's labels. |

### `diagram_set_appearance`: Set appearance

Sets fill colour, border colour and width, font, bold and italic of placed elements, and the diagram's display options (compartments, stereotypes, parameter detail, connector labels). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `objects` | array of object | Per object appearance. |
| `options` | object | Per diagram display options. |

### `diagram_layout`: Lay out diagram

Lays a diagram (or some of its elements) out automatically with the layered layout: no overlaps, generalizations and realizations pointing up, notes beside their elements, connectors re-routed. A sequence diagram gets its lifelines side by side, spaced for their message labels, and its messages top down; a timing diagram its lifelines stacked. One undo step. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `elements` | array of string | Only these elements; the whole diagram when omitted. |
| `direction` | `up` \| `down` \| `left` \| `right` | Where hierarchy arrows point: `up` (default) puts general elements and interfaces above their specializations. |
| `layer_spacing` | integer | Space between layers in pixels (default 70). |
| `column_spacing` | integer | Space between neighbours in a layer in pixels (default 50). |
| `iterations` | integer | Crossing reduction sweeps, 1 to 100 (default 8). |
| `cycle_removal` | `depth_first` \| `greedy` | Cycle removal method. |
| `layering` | `longest_path_sink` \| `longest_path_source` \| `optimal_link_length` | Layer assignment method. |

### `diagram_add_note`: Add note

Adds a note (optionally attached to elements with dashed note links), a text or a boundary to a diagram. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `text` (required) | string | The text (for a boundary, its name). |
| `kind` | `note` \| `text` \| `boundary` | What to create. |
| `attach_to` | array of string | Elements or connectors to attach a note to with dashed note links. |
| `owner` | string | Package to create the annotation in; the diagram's package when omitted (required when the diagram is created in the same batch). |
| `x` | integer | Left edge; a free position when omitted. |
| `y` | integer | Top edge; a free position when omitted. |
| `width` | integer | Width. |
| `height` | integer | Height. |
| `as` | string | Alias for later references in the same batch (`$alias`). |

### `diagram_render`: Render diagram

Renders a diagram as a PNG image (default) or SVG text with the same renderer as image export, so the result can be checked visually. Use it after changes. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `format` | `png` \| `svg` | `png` (default) returns an image; `svg` returns SVG text. |
| `scale` | number | Scale of a PNG, 0.1 to 4 (default 1); reduced so that the longer side stays within 4096 pixels. |
| `region` | object | Render only the elements intersecting this region (diagram pixels) and the connectors between them. |
| `profile` | string | Visual profile: `EA` Enterprise Architect's own look (default), `VP-A` classic, `VP-B` group style, `VP-C` grey line, `VP-D` flat. |

### `diagram_export`: Export diagram

Writes a diagram image file (.png or .svg) into the project's directory or a directory the user allowed. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `path` (required) | string | File to write, inside the project's directory or a directory the user allowed. |
| `scale` | number | Scale of a PNG (default 1). |
| `profile` | string | Visual profile. |

### `selection_get`: Get selection

Returns the diagram open in front in the Open Architect window and the elements and connectors the user has selected, so `this class` or `these` can be resolved. Live mode only (the server hosted by the running application). (reads)

No arguments.

### `diagram_open`: Open diagram in the window

Brings a diagram to the front in the Open Architect window and selects the given elements or connectors, so the user can follow the work. Changes nothing in the model. Live mode only. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram to bring to the front: GUID or path. |
| `select` | array of string | Elements or connectors on it to select (GUIDs or paths). |

### `code_search`: Search the script API

Code mode, step 1: finds functions of the JavaScript API for code_run by words (`element create`, `layout`, `search`); detail `full` gives their TypeScript declarations with every argument. The functions are the reading and changing tools of this server, so their arguments are the same. The whole API is also the resource oa://code-mode/api.d.ts. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `query` | string | Words to look for in function names and descriptions, for example `connector create` or `diagram layout`; every function when empty. |
| `detail` | `names` \| `summary` \| `full` | `names`, `summary` (default) or `full` (TypeScript declarations). |

### `code_run`: Run a script

Code mode, step 2: runs a JavaScript script that calls oa.<function>(args) many times in one call: build or change dozens of elements, loop, read and decide, and return only what you need. The whole script is one atomic undo step; if anything throws, nothing is changed. `dry_run` rolls back even a successful script. Sandboxed: no files, network, clock or timers; 30 s, 64 MB, 10000 operations. Prefer it over many single tool calls. (may delete)

| Argument | Type | Description |
|----------|------|-------------|
| `code` (required) | string | JavaScript (ES2023, synchronous) using `oa.<function>(args)`; see `code_search` for the functions. |
| `name` | string | Name of the undo step (`Script` when omitted). |
| `dry_run` | boolean | Run everything, then roll back: nothing is saved, the result shows what would happen. |
| `confirm` | boolean | Set to true only after the user agreed to the deletions the script makes; needed when the server confirms deletions. |
| `timeout_seconds` | integer | Time limit in seconds, 1 to 120 (default 30). |

<!-- end of tool reference -->
