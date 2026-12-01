<p align="center">
  <img src="assets/brand/logo-mark.svg" width="88" height="88" alt="">
</p>

# Open Architect

An open source, native desktop modeling tool written in Rust, functionally compatible with Sparx Systems Enterprise Architect: the same modeling languages, the same repository concepts and the same diagram appearance, with a modernised user interface and a built-in Model Context Protocol (MCP) server so that AI assistants such as Claude can read and build models.

Status: early development. The [Software Requirements Specification](docs/srs/README.md) and the [architecture](docs/architecture.md) are written; implementation is under way.

Open Architect is an independent project. It is not affiliated with, endorsed by, or derived from the source code of Sparx Systems Pty Ltd. "Enterprise Architect" is a trademark of Sparx Systems Pty Ltd.

## Install

Installers for Windows (per user `-setup.exe`, per machine `.msi`), macOS (universal `.dmg`) and Linux (`.AppImage`, `.deb`, `.rpm`) are on the [Releases page](https://github.com/m33ga/open-architect/releases). [docs/install.md](docs/install.md) explains each one, how to verify a download and what the operating system says about builds that are not code signed yet. Updates install from **Help > Check for Updates**.

## Using it with an AI agent

Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI, Gemini CLI and any other MCP client can read a model and build UML diagrams in it. Open the project, switch on **Allow agents to connect** in the Agents panel and press **Connect** next to your client; or from a terminal:

```sh
open-architect connect claude-code --install     # every Claude Code session works on the project open in Open Architect
open-architect connect all                       # print the configuration of every client
open-architect mcp PROJECT.qea                   # the stdio server itself, headless or forwarded to the application
```

Agent edits appear live in the window and are ordinary undo steps; the Agents panel shows every call. Besides the modeling tools, code mode lets an agent run one sandboxed JavaScript script that makes many changes as a single undo step. See [Connect your agent](docs/agents.md) and the [MCP reference](docs/mcp.md).

## Development

Open Architect is a Cargo workspace of focused Rust crates (`crates/`), a Tauri 2 desktop application with a React and TypeScript user interface (`apps/desktop/`) and a developer task runner (`xtask/`). The design is described in [`docs/architecture.md`](docs/architecture.md).

With Rust (installed through rustup), Node.js 22.13 or later and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform:

```sh
cargo install cargo-deny --locked   # dependency audit used by the quality gate
cargo xtask setup                   # git hooks and front end dependencies
cargo xtask check                   # the complete local quality gate
cd apps/desktop && npm run tauri dev  # run the desktop application
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the quality gate, the commit rules and the crate layering rule. Releases are made as described in [docs/releasing.md](docs/releasing.md). Report security problems privately as described in [SECURITY.md](SECURITY.md).

## License

Apache-2.0. See [LICENSE](LICENSE).
