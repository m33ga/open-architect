# Command line

`open-architect` is the command line of Open Architect. It inspects and checks project files, renders diagrams to SVG and PNG, starts the desktop application, runs the MCP server and connects AI clients to it. Every command works without a window, so it fits scripts and continuous integration.

Where it comes from:

- **Windows** installers put it in `<install folder>\bin\open-architect.exe` and add that folder to `PATH`.
- **macOS** keeps it inside the app; link it once as shown in [Installing Open Architect](install.md#macos).
- **Linux** packages install `/usr/bin/open-architect`. The AppImage has no separate command line: it runs the application, and the MCP server as `./open-architect_<version>_linux-x86_64.AppImage mcp ...`; install a package for the other commands.
- **From source**: `cargo run -p oa-cli -- <command>`, or `target/debug/open-architect` after `cargo build -p oa-cli`.

## Examples

```sh
open-architect new shop.qea                          # an empty project
open-architect info shop.qea                         # name, roots and counts
open-architect tree shop.qea --depth 2               # the package tree
open-architect show shop.qea "Model/Shop/Order" --json
open-architect diagrams shop.qea                     # every diagram with its type
open-architect export shop.qea --all --out-dir out   # every diagram as SVG
open-architect export shop.qea --diagram "Model/Shop/Domain model" --format png --scale 2 -o domain.png
open-architect check shop.qea                        # the integrity check
open-architect mcp shop.qea                          # the MCP server over stdio
open-architect connect claude-code --install         # connect Claude Code
```

Items are named by GUID (`{...}`) or by path (`Model/Package/Element`). Commands that print accept `--json` for machine readable output. A command that fails prints the reason to standard error and exits with a non-zero status.

## Reference

The sections below are the help texts of the commands, as `open-architect help <command>` prints them.

<!-- command reference: generated, do not edit -->

```text
Open Architect: an open source modeling tool with a built-in MCP server.

Usage: open-architect <COMMAND>

Commands:
  new       Create a new, empty project file (FR-REPO-001)
  info      Print project information and counts (FR-MCP-020)
  tree      Print the package tree (FR-MCP-022)
  show      Print a package, element, connector or diagram (FR-MCP-023 to 025)
  check     Run the project integrity check (FR-REPO-105 to FR-REPO-109)
  diagrams  List the diagrams of a project with their paths and types
  mcp       Run the MCP server over stdio for a project file (Claude Desktop and Claude Code start this). Standard output carries only MCP messages
  connect   Print how to connect an MCP client (Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI, Gemini CLI) to Open Architect, or write the entry into its configuration with `--install` (FR-MCP-014)
  export    Export diagrams as SVG, PNG or display list: one diagram of a project (`PROJECT --diagram X -o FILE`), all of them (`PROJECT --all --out-dir DIR`) or a scene file (`--scene FILE -o FILE`)
  open      Start the desktop application, with FILE open when given. The application must be installed beside this executable
  help      Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

### `open-architect new`

```text
Create a new, empty project file (FR-REPO-001)

Usage: open-architect new [OPTIONS] <FILE>

Arguments:
  <FILE>
          The file to create (`.qea` or `.qeax`)

Options:
      --json
          Print machine readable JSON instead of text

  -h, --help
          Print help
```

### `open-architect info`

```text
Print project information and counts (FR-MCP-020)

Usage: open-architect info [OPTIONS] <FILE>

Arguments:
  <FILE>
          The project file

Options:
      --json
          Print machine readable JSON instead of text

  -h, --help
          Print help
```

### `open-architect tree`

```text
Print the package tree (FR-MCP-022)

Usage: open-architect tree [OPTIONS] <FILE>

Arguments:
  <FILE>
          The project file

Options:
      --from <FROM>
          Start at this package or element (GUID or path) instead of the roots

      --depth <DEPTH>
          Number of levels to print

          [default: 3]

      --json
          Print machine readable JSON instead of text

  -h, --help
          Print help
```

### `open-architect show`

```text
Print a package, element, connector or diagram (FR-MCP-023 to 025)

Usage: open-architect show [OPTIONS] <FILE> <ITEM>

Arguments:
  <FILE>
          The project file

  <ITEM>
          GUID (`{...}`) or path (`Model/Package/Element`)

Options:
      --json
          Print machine readable JSON instead of text

  -h, --help
          Print help
```

### `open-architect check`

```text
Run the project integrity check (FR-REPO-105 to FR-REPO-109)

Usage: open-architect check [OPTIONS] <FILE>

Arguments:
  <FILE>
          The project file

Options:
      --recover
          Fix what can be fixed (Recover/Clean mode); writes to the file

      --json
          Print machine readable JSON instead of text

  -h, --help
          Print help
```

### `open-architect diagrams`

```text
List the diagrams of a project with their paths and types

Usage: open-architect diagrams [OPTIONS] <FILE>

Arguments:
  <FILE>
          The project file

Options:
      --json
          Print machine readable JSON instead of text

  -h, --help
          Print help
```

### `open-architect mcp`

```text
Run the MCP server over stdio for a project file (Claude Desktop and Claude Code start this). Standard output carries only MCP messages

Usage: open-architect mcp [OPTIONS] [PROJECT]

Arguments:
  [PROJECT]
          Project file to serve (`.qea` or `.qeax`). The server is bound to it and opens no other project. When the desktop application has it open, calls are forwarded there

Options:
      --project <PROJECT>
          The project file, as an option (same as the positional argument)

      --app
          Work on the project open in the desktop application, whichever it is

      --create
          Create the project file when it does not exist

      --read-only
          Refuse every change; the same as `--access read-only`

      --access <ACCESS>
          What clients may do (headless; the application has its own per-project setting)

          Possible values:
          - read-only:           Every write tool returns an error
          - read-write:          Reads and writes, deletions without confirmation
          - confirm-destructive: Reads and writes; deletions need the user's confirmation (default)

      --allow-dir <DIR>
          A directory, besides the project's own, that tools may write files to (diagram exports) and, without a project, open projects in. Repeatable

      --fonts <FONTS>
          Fonts for rendering

          Possible values:
          - installed: Installed fonts first, then the bundled substitutes
          - bundled:   Only the bundled fonts: identical images on every machine

          [default: installed]

  -h, --help
          Print help (see a summary with '-h')
```

### `open-architect connect`

```text
Print how to connect an MCP client (Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI, Gemini CLI) to Open Architect, or write the entry into its configuration with `--install` (FR-MCP-014)

Usage: open-architect connect [OPTIONS] <CLIENT> [PROJECT]

Arguments:
  <CLIENT>
          The client to configure

          Possible values:
          - claude-code:    Claude Code (`claude mcp add`, `.mcp.json`)
          - claude-desktop: Claude Desktop (`claude_desktop_config.json`)
          - cursor:         Cursor (`~/.cursor/mcp.json`, `.cursor/mcp.json`)
          - vscode:         VS Code (`mcp.json` in the user profile, `.vscode/mcp.json`)
          - codex:          Codex CLI (`~/.codex/config.toml`, `.codex/config.toml`)
          - gemini:         Google Gemini CLI (`~/.gemini/settings.json`, `.gemini/settings.json`)
          - all:            Every client (print only)

  [PROJECT]
          The project file the agent works on. Without it, the agent works on whichever project the desktop application has open (`mcp --app`)

Options:
      --scope <SCOPE>
          Where the configuration applies

          Possible values:
          - user:    You, in every project (the client's user configuration)
          - project: Everyone working in the project directory (a file in it, such as `.mcp.json`, that can be checked in)

          [default: user]

      --install
          Write the entry into the client's configuration after backing the file up (Claude Code's user scope runs `claude mcp add-json`). Without this flag nothing is written

      --config <FILE>
          The configuration file to merge into instead of the client's own

      --dir <DIR>
          The project directory of `--scope project`; the current directory by default

      --name <NAME>
          Server name in the configuration

          [default: open-architect]

      --read-only
          Configure the server read only

      --executable <FILE>
          The executable to start; this executable by default

  -h, --help
          Print help (see a summary with '-h')
```

### `open-architect export`

```text
Export diagrams as SVG, PNG or display list: one diagram of a project (`PROJECT --diagram X -o FILE`), all of them (`PROJECT --all --out-dir DIR`) or a scene file (`--scene FILE -o FILE`)

Usage: open-architect export [OPTIONS] [PROJECT]

Arguments:
  [PROJECT]
          Project file to export diagrams from; it is opened read only

Options:
      --diagram <GUID|PATH>
          Diagram to export from the project: GUID (`{...}`) or path (`Model/Package/Diagram`)

      --all
          Export every diagram of the project into `--out-dir`

      --out-dir <DIR>
          Directory for `--all`; file names follow the diagram paths

      --scene <SCENE.json>
          Diagram scene file (JSON) to render instead of a project diagram

      --format <FORMAT>
          Output format; inferred from the output file extension when absent, SVG for `--all`

          Possible values:
          - svg:          Scalable vector graphics
          - png:          24-bit PNG
          - display-list: The display list as JSON, as the canvas painter receives it

      --scale <SCALE>
          Bitmap scale; 1 is 100 percent. Defaults to 1.37, the baseline's "Scale Saved Bitmaps" default (FR-VIS-304); the image, its margins and frame are the baseline's at that scale. Ignored for SVG

      --profile <VP-x>
          Visual profile overriding the scene's: EA (Enterprise Architect's own look, the default), VP-A, VP-B, VP-C or VP-D

      --frame
          Draw the diagram frame with its title tab (FR-VIS-295). Project diagrams have it by default, as the baseline's "Frame saved images" option; a scene file says itself

      --no-frame
          Leave the diagram frame out

      --background <#RRGGBB>
          Paper colour as `#RRGGBB`, instead of the visual profile's

  -o, --output <FILE>
          Output file

      --fonts <FONTS>
          Font source

          Possible values:
          - installed: Installed fonts first, then the bundled substitutes (D-06)
          - bundled:   Only the bundled fonts: identical output on every machine

          [default: installed]

      --svg-text <SVG_TEXT>
          SVG text mode

          Possible values:
          - text:     `<text>` elements
          - outlines: Glyph outlines

          [default: text]

      --text-smoothing <TEXT_SMOOTHING>
          PNG text smoothing

          Possible values:
          - cleartype: Sub-pixel ClearType smoothing with hinted glyphs, as in Enterprise Architect's images
          - grayscale: Grey-scale anti-aliasing, as the desktop canvas draws

          [default: cleartype]

      --text-layout <TEXT_LAYOUT>
          How PNG text follows the scale

          Possible values:
          - device: Laid out again at the scaled font size, as the baseline's saved images are
          - scaled: The 100 percent layout scaled with the image, as the desktop canvas draws at a display scale

          [default: device]

  -h, --help
          Print help (see a summary with '-h')
```

### `open-architect open`

```text
Start the desktop application, with FILE open when given. The application must be installed beside this executable

Usage: open-architect open [FILE]

Arguments:
  [FILE]
          A project file (`.qea` or `.qeax`) to open

Options:
  -h, --help
          Print help
```

<!-- end of command reference -->
