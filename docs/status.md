# Status and roadmap

Open Architect is in early development. This page says plainly what works today, what does not yet, and what comes next. It describes the `main` branch; no release has been published yet.

## What works

- **Projects.** Create, open (also read only), and change `.qea` and `.qeax` files with Enterprise Architect's repository schema; every change is saved at once and can be undone. See [File format](file-format.md).
- **Diagram rendering.** Class, object, package, use case, component, deployment, composite structure, activity, state machine, sequence, communication, interaction overview and analysis diagrams render with Enterprise Architect's appearance, calibrated against its public documentation screenshots, in four appearance profiles. See [Diagram types](diagrams.md).
- **Desktop application.** The Browser, editor tabs, the Toolbox with the pages of six diagram types, direct editing (place, connect, move, resize, align, bend points, labels, copy and paste, automatic layout), the Inspector, undo and redo, the command palette, two keymaps, light and dark themes. See the [user guide](guide/window.md).
- **AI agents.** A built-in MCP server with tools to read, change, lay out and render models, with resources and prompts, code mode for scripted changes, live editing in the open window with every agent change an undo step, and one-click connection for Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI and Gemini CLI. See [Connect your agent](agents.md).
- **Command line.** Inspect, check and render projects, and run the MCP server, without a window. See [Command line](cli.md).
- **Quality gate.** Every change passes formatting, lints, unit and integration tests, golden image tests, a pixel agreement test between the window's painter and the export renderer, an end to end test that drives the real application, and a dependency audit.

## What does not work yet

- **No release.** The installers, the updater and the release workflow exist, but no version has been published, so there is nothing to download yet. Build from source in the meantime.
- **macOS and Linux are unproven.** Development and the end to end tests run on Windows. The quality gate and the installer builds are set up for macOS and Linux in continuous integration, but the application has not been tried by people on those systems.
- **Toolbox pages for six diagram types only.** Class, package, object, use case, component and deployment diagrams can be drawn with the Toolbox. Activity, state machine, sequence and the other behavioural diagrams render and can be rearranged, but their elements cannot be created from the Toolbox yet.
- **Sequence diagrams built by agents do not draw yet.** The MCP server stores lifelines and messages, but they are not shown as a sequence diagram (the lifelines appear as plain boxes and the messages are missing). Sequence diagrams from existing projects render correctly. A declarative `sequence_build` tool is planned.
- **Timing diagrams** are stored and opened, but their time lines draw as placeholders.
- **No XMI import or export,** and no `.eap` or `.eapx` files.
- **Languages beyond UML** (SysML, BPMN, ArchiMate and others) are not drawn; their elements are kept and shown as placeholders.
- **No code engineering, document generation, simulation or team features** yet.
- **Not code signed.** Builds will be unsigned until the project has signing certificates, so Windows and macOS warn when you install them. See [Unsigned builds](install.md#unsigned-builds).

## Next

The plan follows the [architecture](architecture.md#6-delivery): finishing UML coverage (Toolbox pages and editing rules for the behavioural diagrams, sequence diagrams built by agents, timing diagrams), then the first public release with signed installers for all three systems. Later phases follow the requirements in the [Software Requirements Specification](https://github.com/m33ga/open-architect/blob/main/docs/srs/README.md): XMI interchange, more modeling languages, code engineering, documentation and reports.
