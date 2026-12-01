# Status and roadmap

Open Architect is in early development. This page says plainly what works today, what does not yet, and what comes next. It describes version 0.1.0, the first release, and the `main` branch it was made from.

## What works

- **Projects.** Create, open (also read only), and change `.qea` and `.qeax` files with Enterprise Architect's repository schema; every change is saved at once and can be undone. See [File format](file-format.md).
- **Diagram rendering.** Class, object, package, use case, component, deployment, composite structure, activity, state machine, sequence, communication, interaction overview and timing diagrams, and analysis and custom diagrams, render with Enterprise Architect's appearance, calibrated against its public documentation screenshots, in four appearance profiles. See [Diagram types](diagrams.md).
- **Desktop application.** The Browser, editor tabs, the Toolbox with pages for every UML diagram type, direct editing (place, connect, move, resize, align, bend points, labels, copy and paste, automatic layout), the Inspector, undo and redo, the command palette, two keymaps, light and dark themes. See the [user guide](guide/window.md).
- **Automatic layout.** A layered layout with generalizations pointing up; use case diagrams laid out left to right; several connectors between the same two elements spread apart instead of drawn on top of each other; sequence diagrams laid out the way Enterprise Architect lays them out.
- **AI agents.** A built-in MCP server with tools to read, change, lay out and render models, with resources and prompts, code mode for scripted changes, live editing in the open window with every agent change an undo step, and one-click connection for Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI and Gemini CLI. Agents can build every UML diagram type, in one `diagram_build` call or step by step: sequence diagrams with messages, activations, combined fragments with their operands and interaction uses (refs) spanning the lifelines they cover, and timing diagrams with state and value lifelines. See [Connect your agent](agents.md).
- **Command line.** Inspect, check and render projects, and run the MCP server, without a window. See [Command line](cli.md).
- **Installers.** Version 0.1.0 has installers for Windows (per user and per machine), macOS (universal disk image) and Linux x64 and arm64 (deb, rpm and AppImage), with checksums and build provenance. See [Installing Open Architect](install.md).
- **Quality gate.** Every change passes formatting, lints, unit and integration tests, golden image tests, a pixel agreement test between the window's painter and the export renderer, an end to end test that drives the real application, and a dependency audit.

## What does not work yet

- **Not code signed, no in-app updates.** 0.1.0 is unsigned on every system: Windows SmartScreen and macOS Gatekeeper ask before the first start, and without an update signature it cannot update itself, so newer versions are installed by hand. See [Unsigned builds](install.md#unsigned-builds).
- **macOS and Linux are unproven.** Development and the end to end tests run on Windows, and the Windows installer has been installed, upgraded and uninstalled on a real machine. The macOS and Linux packages are built and checked automatically by the release workflow, but nobody has installed them on a real machine yet.
- **Enterprise Architect has never opened a file written by Open Architect.** Open Architect reads files written by Enterprise Architect and writes the same schema, but Enterprise Architect was not available to the project, so the other direction is untested.
- **Timing diagrams from Enterprise Architect.** Timing diagrams made in Open Architect draw fully, but how Enterprise Architect stores a lifeline's states and transitions is inferred, not observed, so timing diagrams made by Enterprise Architect may open without their timelines.
- **No XMI import or export,** and no `.eap` or `.eapx` files.
- **Languages beyond UML** (SysML, BPMN, ArchiMate and others) are not drawn; their elements are kept and shown as placeholders.
- **No code engineering, document generation, simulation or team features** yet.
- **Slow first start.** The first start of the application takes 3 to 4 seconds before its window is ready.

## Next

The plan follows the [architecture](architecture.md#6-delivery): finishing UML coverage (editing rules for the behavioural diagrams, checking the stored form of timing diagrams against Enterprise Architect files) and signed installers with in-app updates for all three systems. Later phases follow the requirements in the [Software Requirements Specification](https://github.com/m33ga/open-architect/blob/main/docs/srs/README.md): XMI interchange, more modeling languages, code engineering, documentation and reports.
