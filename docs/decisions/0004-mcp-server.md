# 0004 MCP server (milestone M3)

Status: accepted. Extends D-04, D-08, D-09, D-10 and D-12.

## SDK and protocol

- The server uses the official Rust SDK `rmcp` 3.11 with the `server`, `elicitation`, `transport-io` and `transport-streamable-http-server` features; tests use its `client` feature. All protocol revisions the SDK knows are negotiated, from 2024-11-05 to 2026-07-28 (SRS 12 asks for 2025-06-18 or later with backward negotiation).
- Tools are registered from a table (`oa_mcp::tools`), not with the SDK's `#[tool]` macros, so that every tool's annotations, its input schema and its output schema come from one definition, model_apply can reuse the tools' translations, and the documentation is generated from the same table.
- Schemas are generated with `schemars` 1.x (the SDK's version) from the argument and result types, as JSON Schema 2020-12 with sub-schemas inlined, because some clients do not resolve `$ref`. Enumerations of element, connector and diagram types come from the `oa-model` vocabularies and the `oa-notation` metamodel.
- The MCP logging capability is deprecated by the SDK (SEP-2577) and is not declared; diagnostics go to standard error.
- Resource subscriptions (FR-MCP-008, P2) are not implemented: the SDK moved them to `subscriptions/listen` in 2026-07-28 and the desktop side that would produce change events does not host the server yet.
- `cargo deny` accepts the new dependency tree (rmcp, tokio, hyper, hyper-util, http, schemars and their dependencies) without exceptions.

## One command layer, two kinds of tools

- A *call* tool runs a query or a session operation (undo, render, export, project open) on the host.
- A *write* tool only translates its arguments into `oa-app` commands; the registry executes the list as one batch and one undo step named `MCP: <step>` (FR-MCP-049). `model_apply` concatenates the translations of several write tools into one atomic batch (FR-MCP-048), using the command layer's `$alias` mechanism. `diagram_build` does the same for a declarative description and adds a layout command.
- There is no model logic in `oa-mcp`. What the tools needed and the command layer lacked was added to `oa-app` as commands: `LayoutDiagram` (FR-MCP-065), `CopyDiagram` (FR-MCP-061), the display options of `UpdateDiagram` (FR-MCP-067), link label visibility, and content sized placement (FR-MCP-062). The diagram toolboxes and diagram type lookup by label were added to the `oa-notation` metamodel, and `Renderer::auto_sizes` to `oa-render`.
- Tool vocabulary is friendlier than the stored one where the baseline's toolbox is: `Composition` (an Aggregation with a composite target end), `Realization` (stored `Realisation`), `Include`, `Extend`, `Trace`, and the diagram types by the names users see (`Class` for `Logical`). The stored names are accepted too.

## Hosting

- An `oa-app` session holds a SQLite connection that cannot move between threads, and writes must be serialised anyway (FR-MCP-009). The project therefore lives on one host thread (`oa_mcp::host`); every tool call, resource read and render is a job sent to it. Transports and clients only hold a handle, so the same server can be served over stdio, over Streamable HTTP, and later inside the desktop process.
- `open-architect mcp PROJECT` runs the stdio transport on a multi-threaded tokio runtime. The command line no longer holds the standard output lock for the whole run, which would otherwise block the server's writer.
- `oa_mcp::http::serve` is the Streamable HTTP host as a library: it refuses non-loopback addresses unless explicitly allowed (FR-MCP-007), answers only `/mcp`, requires `Authorization: Bearer <token>` with a constant time comparison (401 otherwise) and validates `Host` and `Origin` against loopback (403 for a foreign origin, FR-MCP-006). The token is 256 random bits from two version 4 UUIDs. The desktop application is expected to keep the token in the operating system credential store (NFR-084) and call `serve` when the user enables the server.
- Forwarding (FR-MCP-004) is designed, not built: the desktop application, when it hosts the server, writes an endpoint record next to its lock (port and a reference to the token in the credential store); `open-architect mcp PROJECT` finds that record when the project file is locked by the application and then relays standard input and output to `http://127.0.0.1:<port>/mcp` instead of opening the file. Until then the stdio server reports that the file is locked.

## Placement and layout

- New objects without a size take the type's default size enlarged to fit their content (FR-MCP-062, FR-VIS-149), measured by the renderer the session is given (`Session::set_renderer`). Without a renderer, placement keeps the old behaviour (the type's default size), so existing callers and golden files are unchanged.
- `LayoutDiagram` uses the layered layout of `oa-layout` (Sugiyama: cycle removal, three layering methods, dummy nodes, barycentre and adjacent swap crossing reduction, isotonic regression for positions, four directions; FR-DGM-638). Edges are oriented for class diagrams: the general element of a Generalization or Realization and the whole of an aggregation go toward layer 0, other connectors from source to target, and Note Links do not constrain layers so a note sits beside its element. With the default direction `up`, inheritance trees grow downward from their roots and the arrows point up.
- After a layout the routes of the laid out connectors are reset: attach points and moved labels are cleared (hidden labels stay hidden), a general element with several specializations in the next layer gets them in the tree style (EA's `TREE=V` with `Mode=3`), and long edges keep only the bend points they need to pass around other elements (line of sight simplification of the dummy chain).
- Nested elements move with their owner; a layout of a selection keeps the selection's top left corner. The result is one undo step.
- The positions are not yet calibrated against EA's own Digraph layout (FR-DGM-634, P2).

## Safety

- A server started with a project is bound to it: `project_open` reopens only that file and `project_create` is refused. A server started without one opens and creates projects only inside `--allow-dir` directories. File writes (`diagram_export`) are confined to the project's directory and `--allow-dir` directories after resolving `..` and links (FR-MCP-102).
- Access levels: read only, read and write, read and write with confirmation of deletions (the default) (FR-MCP-100). Deletions are tools marked as confirming, and `model_apply` batches that contain one. The server asks through MCP elicitation when the client supports it (protocol revisions before 2026-07-28, where server to client requests still exist); a decline changes nothing even when the model passed `confirm: true`. Without elicitation the call must carry `confirm: true` (FR-MCP-101).
- Tool errors are tool results with `isError` and a message that names the problem and the fix; unknown tools and malformed requests are left to the SDK as protocol errors (FR-MCP-012).

## Evaluation

The evaluation suite (FR-MCP-092) is data plus a scorer: 30 tasks in `crates/oa-mcp/eval/tasks.json` with checks on the resulting project, `oa_mcp::eval::score`, and the `mcp_eval` example. Running the prompts against a model needs a model provider and is left to the operator; Open Architect itself never calls an AI service (FR-MCP-107).
