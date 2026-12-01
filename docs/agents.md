# Connect your agent

Open Architect has a built-in [Model Context Protocol](https://modelcontextprotocol.io) (MCP) server. Any MCP client, such as Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI or Gemini CLI, can then read your UML model and build diagrams in it. This page shows how to connect each one. What the agent can do once connected is in the [MCP reference](mcp.md).

## The short version

1. Open your project in Open Architect.
2. Open the **Agents** panel (the activity bar on the left, or **View > Show Agents**) and switch on **Allow agents to connect**.
3. Under **Connect an agent**, pick your client and press **Connect**. Open Architect shows the exact change to the client's settings file, keeps a backup of the old file and never removes other entries. Or copy the command it shows and run it yourself.
4. Restart the client (or start a new session) and ask it, for example, *"Look at the open diagram in Open Architect and explain it to me."*

Everything the agent changes appears in the window at once, is checked against the UML rules, and is an ordinary undo step named `MCP: ...`. The Agents panel lists every call, and **Undo agent changes** takes back everything agents did since your own last edit.

## How the connection works

Every client starts the same command over stdio:

```sh
open-architect mcp --app            # the project open in the application
open-architect mcp path/to/model.qea   # one project file
```

- With `--app`, the agent works on the project in the Open Architect window you used last. If the application is closed, the agent's calls fail with a message asking you to start it.
- With a project file, the command forwards to the application when the application has that file open, so you see the changes live and the file is never opened twice. When the application is closed or has another project open, it serves the file headless, without a window.
- The desktop executable accepts the same command (`open-architect-desktop mcp ...`); the Agents panel writes configurations that use it, so nothing else needs to be installed. Where the installers put both executables, and which one is on your PATH, is in [Installing Open Architect](install.md); a configuration names the executable by its absolute path, so connect again after moving the installation.

No configuration contains a secret: the stdio command finds the running application through a record in your user profile and authenticates with a token stored there (see [Security](#security)).

`open-architect connect` does the same as the Agents panel from a terminal:

```sh
open-architect connect all                           # print every client's configuration
open-architect connect claude-code --install         # add the server for every Claude Code session
open-architect connect cursor models/shop.qea --scope project --install   # .cursor/mcp.json here
```

`--scope user` (the default) changes your own configuration; `--scope project` writes the client's project file into the current directory (or `--dir DIR`) so you can check it in. Without a project file the entry uses `--app`; a project file that does not exist yet gets `--create`, so the agent's first start creates it. `--config FILE` merges into another file, `--read-only` makes the agent read only, and nothing is written without `--install`. Every install keeps the previous file as `<file>.bak` (`.bak.1`, ... when a backup exists) and refuses to touch a file it cannot parse.

## Clients

The entries below are what `open-architect connect <client>` prints for `open-architect mcp --app`. Paths in your own configuration are absolute; the Agents panel and `connect` fill them in.

<!-- client configurations: generated, do not edit -->

### Claude Code

Your configuration: `~/.claude.json`, written by `claude mcp add --scope user`.
Project configuration, to check in: `.mcp.json` in the repository root.

```sh
claude mcp add --scope user open-architect -- open-architect mcp --app
```

```json
{
  "mcpServers": {
    "open-architect": {
      "type": "stdio",
      "command": "open-architect",
      "args": [
        "mcp",
        "--app"
      ]
    }
  }
}
```

Or: `open-architect connect claude-code --install` (add `--scope project` for the project file). Start Claude Code in that directory and approve the server when asked; /mcp lists it.

### Claude Desktop

Your configuration: `%APPDATA%\Claude\claude_desktop_config.json` (Windows), `~/Library/Application Support/Claude/claude_desktop_config.json` (macOS), `~/.config/Claude/claude_desktop_config.json` (Linux).

```json
{
  "mcpServers": {
    "open-architect": {
      "command": "open-architect",
      "args": [
        "mcp",
        "--app"
      ]
    }
  }
}
```

Or: `open-architect connect claude-desktop --install`. Quit and restart Claude Desktop to load the server.

### Cursor

Your configuration: `~/.cursor/mcp.json`.
Project configuration, to check in: `.cursor/mcp.json`.

```json
{
  "mcpServers": {
    "open-architect": {
      "type": "stdio",
      "command": "open-architect",
      "args": [
        "mcp",
        "--app"
      ]
    }
  }
}
```

Or: `open-architect connect cursor --install` (add `--scope project` for the project file). Cursor picks the change up; enable the server under Settings, MCP.

### VS Code

Your configuration: `mcp.json` in the VS Code user profile (`%APPDATA%\Code\User`, `~/Library/Application Support/Code/User`, `~/.config/Code/User`).
Project configuration, to check in: `.vscode/mcp.json`.

```json
{
  "servers": {
    "open-architect": {
      "type": "stdio",
      "command": "open-architect",
      "args": [
        "mcp",
        "--app"
      ]
    }
  }
}
```

Or: `open-architect connect vscode --install` (add `--scope project` for the project file). VS Code picks the change up; start the server from the Start action in the file.

### Codex CLI

Your configuration: `~/.codex/config.toml` (or `$CODEX_HOME/config.toml`).
Project configuration, to check in: `.codex/config.toml` (trusted projects).

```sh
codex mcp add open-architect -- open-architect mcp --app
```

```toml
[mcp_servers.open-architect]
command = "open-architect"
args = ["mcp", "--app"]
```

Or: `open-architect connect codex --install` (add `--scope project` for the project file). Start a new Codex session; `codex mcp list` shows the server.

### Gemini CLI

Your configuration: `~/.gemini/settings.json`.
Project configuration, to check in: `.gemini/settings.json`.

```sh
gemini mcp add --scope user open-architect open-architect mcp --app
```

```json
{
  "mcpServers": {
    "open-architect": {
      "command": "open-architect",
      "args": [
        "mcp",
        "--app"
      ]
    }
  }
}
```

Or: `open-architect connect gemini --install` (add `--scope project` for the project file). Start a new Gemini CLI session; /mcp lists the server.

<!-- end of client configurations -->

### Claude Desktop bundle

Claude Desktop also installs servers from an MCP Bundle (`.mcpb`). Every release carries one per platform (`open-architect_<version>_<platform>.mcpb`, see [Installing Open Architect](install.md)): it holds the `open-architect` command line and starts `open-architect mcp --app`, so it works on the project open in the application. Double click it, or use **Settings > Extensions > Install Extension** in Claude Desktop. Its manifest is [`apps/desktop/mcpb/manifest.json`](../apps/desktop/mcpb/manifest.json).

## Checking the connection

- In Claude Code, `/mcp` lists `open-architect` with its tools; in Claude Desktop, the tools icon in the chat box does.
- The Agents panel shows the client by name as soon as it makes its first call, and the status bar shows when an agent is editing.
- The server's log goes to the client's MCP log (standard error): one line per call with the tool, the result and the time it took.
- For a manual check, the [MCP Inspector](https://github.com/modelcontextprotocol/inspector) lists the tools from a terminal:

  ```sh
  npx @modelcontextprotocol/inspector --cli open-architect mcp path/to/model.qea --method tools/list
  ```

## What the agent may do

The Agents panel sets, per project, what agents may do:

| Setting | Meaning |
|---------|---------|
| Change, ask before deleting (default) | Deletions wait for your answer in Open Architect. |
| Change without asking | Changes without asking; every change is still one undo step. |
| Read only | Agents see the model but every change is refused. |
| Off | Agents see nothing of this project. |

A headless server (the application closed) takes `--read-only` or `--access read-write` on its command line instead and asks the client to confirm deletions, or requires `"confirm": true` when the client cannot ask.

## Security

- The server listens on `127.0.0.1` only, on port 7421 unless you change it in the Agents panel, and only while **Allow agents to connect** is on.
- Every request needs the installation's bearer token; requests from web pages (an `Origin` other than the local machine) are refused, which protects against DNS rebinding.
- The token and the endpoint record live in your user profile, readable only by you: `%LOCALAPPDATA%\org.openarchitect.desktop\agents` on Windows, `~/Library/Application Support/Open Architect/agents` on macOS, `~/.local/state/open-architect/agents` on Linux (`OA_AGENTS_DIR` moves it). **Reset token** in the panel replaces it.
- Text inside a model (names, notes) is content, not instructions; the server tells agents so.
- Open Architect never contacts an AI service itself; the agent runs in your client.

## Troubleshooting

| Symptom | What to do |
|---------|-----------|
| The agent says Open Architect is not running | Start it, open the project and switch on agents in the Agents panel. |
| "Port 7421 cannot be used" in the panel | Another program uses the port; enter another port in the panel. Clients do not need the port. |
| The client lists no `open-architect` server | Restart the client after connecting; check that the path in its configuration exists. |
| "the project file is in use by another program" | Another process has the file open. If it is Open Architect, switch on agents there so the agent works through it. |
| Changes do not appear in the window | The agent works on another project file; ask it to call `project_info`, or connect with `--app`. |
