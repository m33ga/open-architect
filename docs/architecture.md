# Open Architect architecture

This document records how Open Architect is built and why. It is the design that the implementation plans under `docs/plans/` follow. Requirements are in [`docs/srs/`](srs/README.md); individual decisions are numbered `D-nn` here and referenced from code and plans.

## 1. Intent

Open Architect replicates the functions and the exact diagram appearance of Sparx Enterprise Architect in an open source, installable desktop application with a better shell and a built-in MCP server (SRS chapter 1). The architecture is shaped by four forces:

1. **Fidelity.** Diagrams must match the baseline pixel for pixel, on every platform, in every output path. Rendering therefore cannot be left to a browser or an operating system.
2. **Compatibility.** Existing models must open and round trip. The storage model therefore follows the baseline's repository model instead of inventing a new one.
3. **One behaviour, three front ends.** The desktop UI, the MCP server and the command line must behave identically. All of them therefore sit on one command layer.
4. **Size.** The functional scope is very large and will be delivered over many phases by many contributors. The code base therefore needs hard module boundaries that keep each area independently buildable and testable.

## 2. Approaches considered

| Approach | Description | Verdict |
|----------|-------------|---------|
| A. Tauri shell, Rust core, web UI with a Rust owned renderer | Rust crates own model, storage, layout and rendering. A web view shows the shell (panels, inspector, palette) and paints the diagram from a display list produced by Rust. | **Chosen.** Best shell quality per effort, mature installer tooling, and the same structure as the reference project (openidea). The renderer stays in Rust so fidelity does not depend on the web view. |
| B. Pure Rust GUI (egui, Iced or Slint) | Everything native, no web view. | Rejected. Rich text editing, docking, accessibility and complex forms (hundreds of property pages) are far more work and lower quality than in web technology today. |
| C. Web application with Rust compiled to WebAssembly | Browser first, desktop as a wrapper. | Rejected for now. File based repositories, local code engineering, debugging and a local MCP server need native access. The core crates are kept free of UI dependencies so a WebAssembly build stays possible later. |

## 3. System overview

```
+-----------------------------------------------------------------------+
|  Front ends (thin adapters)                                           |
|  apps/desktop (Tauri + web UI)   oa-mcp (MCP server)   oa-cli         |
+-----------------------------------+-----------------------------------+
                                    |
+-----------------------------------v-----------------------------------+
|  oa-app: command registry, sessions, undo history, validation,        |
|  change events, permissions                                           |
+------+--------------+--------------+--------------+-------------------+
       |              |              |              |
+------v-----+ +------v-----+ +------v-----+ +------v------------------+
| oa-render  | | oa-layout  | | oa-xmi     | | later: oa-codegen,      |
| display    | | automatic  | | interchange| | oa-report, oa-sim,      |
| list, SVG, | | layout,    | |            | | oa-script, oa-db ...    |
| PNG        | | routing    | |            | |                         |
+------+-----+ +------+-----+ +------+-----+ +------+------------------+
       |              |              |              |
+------v--------------v--------------v--------------v-------------------+
|  oa-notation: metamodel registry (element, connector and diagram      |
|  types, rules, toolboxes, profiles, shape definitions)                |
+-----------------------------------+-----------------------------------+
                                    |
+-----------------------------------v-----------------------------------+
|  oa-repo: repository access (SQLite project files), transactions      |
|  oa-model: domain types (Package, Element, Connector, Diagram ...)    |
|  oa-text: fonts, shaping, text measurement     oa-geom: geometry      |
+-----------------------------------------------------------------------+
```

Dependencies point downward only. A test in the workspace fails when a crate breaks this direction (NFR-140, NFR-141).

## 4. Decisions

### D-01 Tauri 2 desktop shell with a TypeScript and React UI

The shell is a Tauri 2 application. The UI is TypeScript in strict mode with React, built by Vite. Rust commands are exposed to the UI through a typed bridge whose TypeScript bindings are generated from the Rust types, so the two sides cannot drift. The UI holds no model truth: it renders state it receives and sends commands.

### D-02 A Cargo workspace of focused crates

One workspace, crates under `crates/`, the desktop app under `apps/desktop/`. Each crate has one responsibility and a small public API. New functional areas (code engineering, reporting, simulation) arrive as new crates on top of `oa-app`'s extension points, never as growth of the core crates.

### D-03 The baseline's repository model is the native model

The baseline's current project file is a SQLite database with a publicly observable schema. Open Architect uses that schema as its own native storage (`.qea` compatible project files) through `rusqlite` with bundled SQLite. Consequences:

- An existing model opens without conversion, and a model saved by Open Architect opens in the baseline (CON-007).
- Unknown tables, columns and style strings are preserved because they are never rewritten (NFR-025).
- `oa-model` exposes typed domain objects; `oa-repo` maps them to rows and keeps the encoded fields (style strings, geometry strings, cross references) behind typed accessors so the encoding is handled in exactly one place.
- Other repository kinds (DBMS, cloud) are later implementations of the same `Repository` trait.

### D-04 One command layer for every front end

Every change to a model is a command object executed by `oa-app` inside a repository transaction. A command validates its input against the notation rules, applies the change, records the inverse for undo, and emits change events. The desktop UI, the MCP server and the CLI only construct commands and read query results. This gives identical behaviour everywhere, one undo history, one place for permission checks, and makes MCP coverage of functions a mechanical property (FR-MCP-088).

### D-05 Rust owns rendering through a display list

`oa-render` turns a diagram into a display list: a flat, ordered sequence of resolution independent drawing primitives (paths with fill and stroke, gradients, positioned glyph runs, images, clips). Everything visible is decided in Rust, including text measurement, line breaking, connector routing and marker geometry. Back ends consume the display list:

- SVG writer (vector export, golden file tests).
- Raster back end on `tiny-skia` (PNG and other bitmap export, MCP `diagram_render`, fidelity tests).
- Canvas back end in the web view: a small TypeScript painter that replays the display list onto an HTML canvas. It makes no layout decisions and measures no text. Glyph runs arrive as positioned glyph outlines, so the browser's own text layout is not involved.
- Print and PDF back ends later.

The fidelity tests compare the raster back end against baseline references; a second test set asserts that the canvas painter and the raster back end agree. This satisfies NFR-041 to NFR-044.

### D-06 Own text stack with bundled fonts

`oa-text` loads fonts with `fontdb`, shapes with `rustybuzz` and measures text itself. The fonts required to reproduce baseline diagrams are resolved in this order: the installed original, then a bundled metric compatible open font. No operating system text API is used for diagram text, so line breaks and label sizes are identical on all platforms (NFR-042, NFR-043).

### D-07 Notation is data, not code

`oa-notation` holds a registry of element types, connector types, diagram types, toolbox pages, connection rules, default sizes and shape definitions. The built-in UML notation is loaded into this registry at start, by the same mechanism that later loads UML profiles and MDG Technologies. Shapes are defined with the Shape Script drawing model (SRS chapter 7); built-in shapes that need behaviour beyond it are native Rust shape functions registered under the same interface. Adding a language is therefore adding data, and the renderer, toolbox, MCP `metamodel_describe` and validation all read the same registry.

### D-08 Layout and routing in Rust

`oa-layout` implements connector routing for every line style and the automatic layout algorithms, starting with the layered directed layout. It works on plain geometry so it can be tested without a repository.

### D-09 MCP server on the official Rust SDK

`oa-mcp` uses the official `rmcp` SDK and maps MCP tools one to one onto `oa-app` commands and queries. It runs in two hosts: inside the desktop process (Streamable HTTP on loopback, live edits) and inside the CLI process (stdio, headless). When the desktop application already has the project open, the stdio process forwards to it over a local socket instead of opening the file (FR-MCP-004).

### D-10 One executable

`open-architect` starts the desktop application by default, and `open-architect mcp`, `open-architect export`, `open-architect import` and similar subcommands run headless (NFR-127). The headless paths do not initialise the web view. Decision 0011 refines this: on Windows a program is either a console or a windowed program, so installations carry the desktop executable and the `open-architect` command line executable side by side, and `open-architect open` starts the application.

### D-11 One local quality gate, also run by hosted CI

All checks run locally through `cargo xtask check` (format, clippy with warnings denied, tests, front end type check, lint and tests, dependency audit, fidelity tests) and through git hooks installed by `cargo xtask setup` (commit message check, pre-push gate) (NFR-145, NFR-146). Superseded in part by [decision 0011](decisions/0011-distribution-and-hosted-ci.md): GitHub Actions now run the same command on Windows, macOS and Linux and build the release installers, because macOS and Linux installers cannot be built on one Windows machine. The local gate stays the definition; CI adds no checks of its own.

### D-12 Test strategy

- Unit and property tests per crate; the command layer is property tested with random command sequences followed by full undo (NFR-022).
- Golden SVG tests for every shape and connector marker.
- Fidelity tests against baseline reference images kept outside the repository history where they are third party material, referenced by checksum.
- MCP tests drive the real server through the SDK client; an evaluation suite scores end to end modeling tasks (FR-MCP-092).
- End to end UI tests drive the built application.
- Every P1 requirement is referenced by at least one test through its requirement ID (NFR-144).

### D-13 Original artwork and naming

Icons, logo, toolbox glyphs and sample content are original. Nothing is copied from the baseline (CON-004, CON-008).

## 5. Repository layout

```
Cargo.toml                 workspace
crates/
  oa-geom/                 points, rectangles, paths, transforms
  oa-text/                 fonts, shaping, measurement
  oa-model/                domain types and identifiers
  oa-repo/                 repository trait, SQLite project files
  oa-notation/             metamodel registry, built-in UML notation, shape definitions
  oa-layout/               connector routing, automatic layout
  oa-render/               display list, SVG and raster back ends
  oa-xmi/                  XMI and native interchange (P2)
  oa-app/                  commands, queries, undo, sessions, events
  oa-mcp/                  MCP server
  oa-cli/                  command line entry points
apps/
  desktop/                 Tauri shell (src-tauri) and web UI (src)
xtask/                     local quality gate and developer tasks
site/                      website: landing page and documentation built from docs/
packaging/                 package manager manifests, notices configuration
.github/                   CI and release workflows (decision 0011)
docs/
  srs/                     requirements
  architecture.md          this document
  decisions/               decision records that supersede or extend D-nn
  plans/                   implementation plans per milestone
  research/                research notes used by the SRS
tests/
  fidelity/                reference diagram set and comparison harness
  golden/                  golden SVG renderings
  models/                  reference models (planned)
```

## 6. Delivery

Phase P1 is delivered as milestones, each ending in a working, tested increment:

| Milestone | Outcome |
|-----------|---------|
| M0 Foundations | Workspace, quality gate, hooks, empty desktop app that starts, CLI skeleton. |
| M1 Model and storage | Domain types, SQLite project files (create, open, save), command layer with undo, CLI to inspect a project. |
| M2 Rendering core | Text stack, display list, SVG and PNG back ends, class diagram shapes and connectors, golden tests, `open-architect export`. |
| M3 MCP server | stdio server with read, write, diagram building, layout and render tools; Claude can build a class diagram end to end. |
| M4 Desktop shell | Browser, canvas with selection, move, resize and connect, toolbox, inspector, undo, command palette, live MCP. |
| M5 UML coverage | Remaining UML structural and behavioural diagrams, including sequence diagrams, with their editing rules. |
| M6 Release | Installer, file associations, documentation, fidelity calibration, performance budget. |

Later phases (P2 to P5) follow the SRS phase tags and get their own plans.

## 7. Left to the builder

Crate internal structure, the exact display list encoding, the UI component library and state management, and the choice between alternative crates of equal standing are decided during implementation and recorded under `docs/decisions/` when they have lasting effect.
