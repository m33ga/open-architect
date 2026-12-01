# Status and roadmap

Open Architect is in early development. This page says plainly what works today, what does not yet, and what comes next. It describes the `main` branch; no release has been published yet.

## What works

- **Projects.** Create, open (also read only), and change `.qea` and `.qeax` files with Enterprise Architect's repository schema; every change is saved at once and can be undone. See [File format](file-format.md).
- **Diagram rendering.** Class, object, package, use case, component, deployment, composite structure, activity, state machine, sequence, communication, interaction overview, timing and analysis diagrams render with Enterprise Architect's appearance, calibrated against its public documentation screenshots, in four appearance profiles. See [Diagram types](diagrams.md).
- **Desktop application.** The Browser, editor tabs, the Toolbox with pages for every UML diagram type, direct editing (place, connect, move, resize, align, bend points, labels, copy and paste, automatic layout), the Inspector, undo and redo, the command palette, two keymaps, light and dark themes. See the [user guide](guide/window.md).
- **AI agents.** A built-in MCP server with tools to read, change, lay out and render models, which builds every UML diagram type (sequence diagrams with Enterprise Architect's default layout), with resources and prompts, code mode for scripted changes, live editing in the open window with every agent change an undo step, and one-click connection for Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI and Gemini CLI. See [Connect your agent](agents.md).
- **Command line.** Inspect, check and render projects, and run the MCP server, without a window. See [Command line](cli.md).
- **Quality gate.** Every change passes formatting, lints, unit and integration tests, golden image tests, a pixel agreement test between the window's painter and the export renderer, an end to end test that drives the real application, and a dependency audit.

## What does not work yet

- **No release.** The installers, the updater and the release workflow exist, but no version has been published, so there is nothing to download yet. Build from source in the meantime.
- **macOS and Linux are unproven.** Development and the end to end tests run on Windows. The quality gate and the installer builds are set up for macOS and Linux in continuous integration, but the application has not been tried by people on those systems.
- **Timing diagrams from Enterprise Architect.** Timing diagrams made in Open Architect draw fully, but how Enterprise Architect stores a lifeline's states and transitions is inferred, not observed, so timing diagrams made by Enterprise Architect may open without their timelines.
- **No XMI import or export,** and no `.eap` or `.eapx` files.
- **Languages beyond UML** (SysML, BPMN, ArchiMate and others) are not drawn; their elements are kept and shown as placeholders.
- **No code engineering, document generation, simulation or team features** yet.
- **Not code signed.** Builds will be unsigned until the project has signing certificates, so Windows and macOS warn when you install them. See [Unsigned builds](install.md#unsigned-builds).

## Next

The plan follows the [architecture](architecture.md#6-delivery): finishing UML coverage (editing rules for the behavioural diagrams, checking the stored form of timing diagrams against Enterprise Architect files), then the first public release with signed installers for all three systems. Later phases follow the requirements in the [Software Requirements Specification](https://github.com/m33ga/open-architect/blob/main/docs/srs/README.md): XMI interchange, more modeling languages, code engineering, documentation and reports.
