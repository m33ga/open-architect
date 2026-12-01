# 0010 Agents in the application: hosting, forwarding and connecting clients

Status: accepted. Extends D-09, D-10 and decision 0004; completes its "Forwarding is designed, not built". Background in [`docs/research/mcp-standards.md`](../research/mcp-standards.md), sections 1 and 7. The user guide is [`docs/agents.md`](../agents.md).

## One server, three backends

`OaServer` (in `oa-mcp`) runs every call through a backend:

- a headless project host (`open-architect mcp PROJECT` with nobody else holding the file),
- the desktop application's session thread (the application hosts the server), or
- the running application reached over loopback (`open-architect mcp` forwarding).

The first two share one abstraction: a job (`FnOnce(&mut Host)`) runs on the thread that owns the `oa-app` session, through an `Executor`. A `Host` is a view over a `Workspace` (the owner of the session), the server configuration and the renderer. The headless workspace opens and creates project files; the desktop workspace borrows the window's `Workspace` on its session thread and refuses to open files for agents. Tool code does not know which one it runs in. The protocol layer (`rmcp` 3.12, dual-era: 2026-07-28 stateless plus `initialize` for 2025-11-25 and earlier clients) is the same in every case.

## The application hosts the server

- Off until the user switches **Allow agents to connect** on in the Agents panel (FR-MCP-007); the setting, the port (default 7421) and the per-project access levels persist in `settings.json` in the per-user agents directory.
- `http://127.0.0.1:<port>/mcp`, Streamable HTTP, bound to loopback only, bearer token required (401 otherwise, constant time comparison), browser `Origin` other than loopback refused with 403, `Host` checked against loopback (FR-MCP-006).
- Calls run on the session thread of the window the user focused last that has a project open, as `MCP: ...` steps of its undo history; the window refreshes from the same change notifications as for the user's own edits. Access is read at every call from the project's setting (off, read only, read and write, confirm deletions; FR-MCP-100), so changing it applies at once.
- Deletions under the confirming level are asked in the application, not through the client: the window shows a dialog naming the client and the call; no answer within two minutes declines (FR-MCP-101).
- Live tools: `selection_get` reads the selection each window reports whenever it changes; `diagram_open` asks the window to open a diagram and select items (FR-MCP-031, FR-MCP-075). Both are listed in headless mode too and explain there that they need the application, so `tools/list` never depends on the host (a 2026-07-28 rule).
- The activity log (FR-MCP-103) records every call with the items it created or changed, collected from the session's change events during the call; the Agents panel shows it live and selects the items on the canvas. "Undo agent changes" undoes the `MCP: ` steps at the top of the history and stops at the user's own last edit, so it never takes back the user's work (FR-MCP-104).

## Token and endpoint record

The token is per installation: 256 random bits in `<agents dir>/token`, created on first use, replaceable from the panel. The agents directory is `%LOCALAPPDATA%\org.openarchitect.desktop\agents` (moved there by decision 0011, out of the default installation directory), `~/Library/Application Support/Open Architect/agents` or `$XDG_STATE_HOME/open-architect/agents`; files are written to a temporary name and renamed, mode 600 on Unix; on Windows the per-user profile directory restricts them to the user. Decision 0004 expected the operating system credential store. A file was chosen because the stdio process, started by an agent's client, must read the token without a user prompt on every platform, and the credential store on Linux needs a running secret service; a user-only file is what other local developer tools (Jupyter runtime files, language servers) use for the same purpose. While serving, the application writes `endpoint.json` (port, process id, version) next to it and removes it when it stops.

## Forwarding

`open-architect mcp PROJECT` asks the application (via the endpoint record, with a three second limit) whether it has PROJECT open. If it has, the process does not open the file, which the application holds locked, and forwards every tool call and resource read over a private JSON protocol on the same port and token (`POST /oa/v1/status`, `/oa/v1/call`, `/oa/v1/resources/list`, `/oa/v1/resources/read`; no browser `Origin`, loopback `Host`, 16 MB body limit). The stdio side still runs the full MCP protocol itself, so clients see exactly the same server. `open-architect mcp --app` always forwards, to the active project; calls made while the application is closed return a tool error saying what to start, so a client never fails to start the server.

Alternatives considered: relaying raw JSON-RPC lines to `/mcp` (rejected: the stdio side would have to reconstruct the 2026-07-28 HTTP headers and legacy sessions, and could not add the client name), and an MCP client inside the stdio process (rejected: needs `rmcp`'s HTTP client stack and duplicates protocol negotiation for no gain). The private protocol is versioned in its path.

## One executable for every client

`open-architect-desktop mcp ...` accepts the same arguments as `open-architect mcp` (the argument definitions live in `oa_mcp::launch`), so the configurations the Agents panel writes need only the application's own executable (D-10). Release builds of the desktop executable are GUI subsystem programs on Windows; their standard handles still work when a client starts them with pipes.

## Connecting clients

`oa_mcp::connect` knows each client's documented configuration: Claude Code (`claude mcp add` for the user scope, whose file `~/.claude.json` belongs to Claude Code; `.mcp.json` for a project), Claude Desktop (`claude_desktop_config.json`), Cursor (`~/.cursor/mcp.json`, `.cursor/mcp.json`), VS Code (the profile's `mcp.json` and `.vscode/mcp.json`, key `servers`), Codex CLI (`~/.codex/config.toml`, TOML) and Gemini CLI (`~/.gemini/settings.json`). Every entry is a stdio entry without secrets. The merge keeps every other entry and key (TOML comments and formatting too, with `toml_edit`), refuses a file it cannot parse, backs the previous file up as `.bak` (`.bak.1`, ...) and writes through a temporary file. The panel shows the file before and after the change and the client's own command for copying; `open-architect connect` does the same from a terminal. Tests point the home and application data directories at temporary directories, so they never touch a real configuration.

The user scope entry is `mcp --app` (follow whatever is open); the project scope entry is bound to the project file and also works while the application is closed. An MCP Bundle manifest (`apps/desktop/mcpb/manifest.json`, `server.type: binary`, `mcp --app`) and a registry `server.json` are in the repository; building and publishing the bundle belongs to the release work, and their namespace and download URL must be set to the real repository then.
