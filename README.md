<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-horizontal-reversed.svg">
    <img src="assets/brand/logo-horizontal.svg" alt="Open Architect" height="56">
  </picture>
</p>

<p align="center">
  UML modeling in the notation you know, open to your AI agent.
</p>

<p align="center">
  <a href="docs/getting-started.md"><b>Get started</b></a>
  &nbsp;·&nbsp;
  <a href="docs/status.md">Status</a>
  &nbsp;·&nbsp;
  <a href="#use-it-with-your-ai-agent">AI agents</a>
  &nbsp;·&nbsp;
  <a href="#documentation">Docs</a>
  &nbsp;·&nbsp;
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="site/src/assets/screens/window-dark.png">
  <img src="site/src/assets/screens/window-light.png" alt="The Open Architect window: the model tree, a class diagram and the Inspector">
</picture>

Open Architect is an open source desktop modeling tool. It opens and saves Enterprise Architect compatible `.qea` projects, draws diagrams in Enterprise Architect's notation and appearance, and has a built-in [Model Context Protocol](https://modelcontextprotocol.io) server, so that agents such as Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI and Gemini CLI can read your model and build diagrams in it while you watch.

It is a Rust core with a Tauri 2 shell, for Windows, macOS and Linux. It works on local files, needs no account and makes no network request you did not ask for.

> [!NOTE]
> Open Architect is in early development; 0.1.0 is its first release, and it is not code signed. [Status and roadmap](docs/status.md) says plainly what works and what does not.

## What it does

- **Enterprise Architect compatible projects.** Projects are `.qea` and `.qeax` files with Enterprise Architect's repository schema. They open without an import step; data Open Architect does not understand is kept, and a file from another tool is backed up before the first change. See [File format](docs/file-format.md).
- **Diagrams that look the way Enterprise Architect draws them.** A Rust renderer, calibrated against Enterprise Architect's public documentation screenshots, draws class, object, package, use case, component, deployment, composite structure, activity, state machine, sequence, communication, interaction overview and timing diagrams in four appearance profiles. The window, the SVG and PNG exports and the images agents see all come from it.
- **A desktop editor.** Model Browser, Toolbox, direct editing (place, connect, move, resize, align, bend points, labels, copy and paste, automatic layout), Inspector, undo and redo for every change, a command palette, a Modern and an EA keymap, light and dark themes.
- **Built for agents.** A built-in MCP server with tools to read, change, lay out and render models, and code mode, in which an agent runs one sandboxed JavaScript script as one undo step. Agents can build every UML diagram type, including sequence diagrams with messages, combined fragments and interaction uses laid out the way Enterprise Architect lays them out, and timing diagrams. Agent edits appear live in the window and are ordinary undo steps.
- **A command line.** `open-architect` inspects, checks and renders projects and runs the MCP server without a window.

<p align="center">
  <img src="site/src/assets/diagrams/class.svg" alt="A class diagram drawn by Open Architect" width="49%">
  <img src="site/src/assets/diagrams/sequence.svg" alt="A sequence diagram drawn by Open Architect" width="49%">
</p>

**Not there yet:** signed installers and in-app updates (0.1.0 is unsigned on every system); use on macOS and Linux by real users (development and the end to end tests run on Windows); a check that Enterprise Architect opens files written by Open Architect (Enterprise Architect was not available to the project); timing diagrams made by Enterprise Architect (their stored timelines are inferred, not yet checked against its files); XMI import and export; `.eap` and `.eapx` files; languages beyond UML. Details in [Status and roadmap](docs/status.md).

## Install

Download the installer for your system from the [Releases page](https://github.com/m33ga/open-architect/releases):

| System | Files |
|--------|-------|
| Windows 10 and 11, x64 | `..._windows-x86_64-setup.exe` (per user, recommended) or `.msi` (all users) |
| macOS 11 or later, Apple silicon and Intel | `..._macos-universal.dmg` |
| Linux x64 and arm64 | `.deb`, `.rpm` or `.AppImage` (`..._linux-x86_64` or `..._linux-aarch64`) |

Version 0.1.0 is not code signed, so Windows SmartScreen and macOS Gatekeeper ask before the first start, and it cannot update itself. [Installing Open Architect](docs/install.md) shows what each system says and how to continue, how to verify a download with `SHA256SUMS.txt`, and what has been tested on which system.

## Quick start

1. Start Open Architect and choose **New Project**. Every change is saved to the file at once.
2. In the Browser, right-click `Model`, choose **New Package**, then **New Diagram...** on it, and pick **Class**.
3. Open the Toolbox (`Ctrl+Alt+T`), click **Class** and click on the diagram; connect two classes with **Associate**.
4. Edit names, attributes and operations in the Inspector. `Ctrl+Z` undoes any step, `Ctrl+Shift+P` finds any command.

The [user guide](docs/guide/window.md) covers the rest.

## Use it with your AI agent

In the application, open the **Agents** panel, switch on **Allow agents to connect** and press **Connect** next to your client. Or, from a terminal:

| Client | Command |
|--------|---------|
| Claude Code | `open-architect connect claude-code --install` |
| Claude Desktop | `open-architect connect claude-desktop --install` |
| Cursor | `open-architect connect cursor --install` |
| VS Code | `open-architect connect vscode --install` |
| Codex CLI | `open-architect connect codex --install` |
| Gemini CLI | `open-architect connect gemini --install` |

Restart the client and ask it, for example, *"In Open Architect, draw a class diagram of an online shop."* Without `--install` the command only prints the configuration; `open-architect connect all` prints every client's. Any other MCP client can start `open-architect mcp --app` (the project open in the application) or `open-architect mcp model.qea` (one project file, headless when the application does not have it open).

Every agent change is checked against the UML rules and is one undo step; by default deletions wait for your answer. Open Architect never contacts an AI service itself. See [Connect your agent](docs/agents.md) and [the MCP server](docs/mcp.md).

## Documentation

| | |
|-|-|
| [Getting started](docs/getting-started.md) | What it is and a first model |
| [User guide](docs/guide/window.md) | The window, [projects](docs/guide/projects.md), [Browser](docs/guide/browser.md), [drawing and editing](docs/guide/diagrams.md), [Inspector](docs/guide/inspector.md), [commands and shortcuts](docs/guide/shortcuts.md) |
| [Diagram types](docs/diagrams.md) | Every diagram type and what it offers today |
| [Connect your agent](docs/agents.md) | Each MCP client, security, troubleshooting |
| [The MCP server](docs/mcp.md) | Running the server, code mode, worked examples, tool reference |
| [Command line](docs/cli.md) | `open-architect` commands |
| [File format](docs/file-format.md) | `.qea` compatibility |
| [Installing](docs/install.md) and [releasing](docs/releasing.md) | Installers, updates, the release procedure |
| [Architecture](docs/architecture.md) and [decisions](docs/decisions/) | How it is built and why |
| [FAQ](docs/faq.md) | Common questions |

The same documentation is published as a website from [`site/`](site/).

## Building from source

With Rust (through rustup; the toolchain is pinned in `rust-toolchain.toml`), Node.js 24 or later (or 22.13 or a later 22.x) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system:

```sh
git clone https://github.com/m33ga/open-architect.git
cd open-architect
cargo xtask setup                       # git hooks and front end dependencies
cd apps/desktop && npm run tauri dev    # the desktop application
cargo run -p oa-cli -- --help           # the command line
```

`cargo xtask check` runs the complete quality gate (formatting, lints, tests, the canvas agreement test, the end to end test and the dependency audit; it needs `cargo install cargo-deny --locked`). `cargo xtask dist` builds the installers of your platform. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Contributing

Contributions are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) describes the setup, the quality gate, the commit rules (Conventional Commits) and the crate layering rule. Report security problems privately as described in [SECURITY.md](SECURITY.md); everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

[Apache-2.0](LICENSE). Third party components and their licences are listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

<sub>Open Architect is an independent project. It is not affiliated with, endorsed by, or derived from the source code of Sparx Systems Pty Ltd. "Enterprise Architect" is a trademark of Sparx Systems Pty Ltd, used here only to describe compatibility.</sub>
