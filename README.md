<p align="center">
  <img src="assets/brand/logo-mark.svg" width="88" height="88" alt="">
</p>

# Open Architect

An open source, native desktop modeling tool written in Rust, functionally compatible with Sparx Systems Enterprise Architect: the same modeling languages, the same repository concepts and the same diagram appearance, with a modernised user interface and a built-in Model Context Protocol (MCP) server so that AI assistants such as Claude can read and build models.

Status: early development. The [Software Requirements Specification](docs/srs/README.md) and the [architecture](docs/architecture.md) are written; implementation is under way.

Open Architect is an independent project. It is not affiliated with, endorsed by, or derived from the source code of Sparx Systems Pty Ltd. "Enterprise Architect" is a trademark of Sparx Systems Pty Ltd.

## Using it with Claude

`open-architect mcp PROJECT.qea` runs the built-in MCP server for a project file, and `open-architect connect-claude PROJECT.qea` prints (or, with `--install`, writes) the configuration for Claude Desktop and Claude Code. Claude can then inspect the model and build UML diagrams in it. See [docs/mcp.md](docs/mcp.md).

## Development

Open Architect is a Cargo workspace of focused Rust crates (`crates/`), a Tauri 2 desktop application with a React and TypeScript user interface (`apps/desktop/`) and a developer task runner (`xtask/`). The design is described in [`docs/architecture.md`](docs/architecture.md).

With Rust (installed through rustup), Node.js 22.13 or later and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform:

```sh
cargo install cargo-deny --locked   # dependency audit used by the quality gate
cargo xtask setup                   # git hooks and front end dependencies
cargo xtask check                   # the complete local quality gate
cd apps/desktop && npm run tauri dev  # run the desktop application
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the quality gate, the commit rules and the crate layering rule.

## License

Apache-2.0. See [LICENSE](LICENSE).
