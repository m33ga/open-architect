# Getting started

Open Architect is an open source desktop modeling tool for UML. It opens and saves Enterprise Architect compatible project files (`.qea`, `.qeax`), draws diagrams the way Enterprise Architect draws them, and has a built-in [Model Context Protocol](https://modelcontextprotocol.io) server so that AI agents such as Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI and Gemini CLI can read your model and build diagrams in it while you watch.

It runs on your machine, works on local files, needs no account and makes no network request you did not ask for.

> Open Architect is in early development. Read [Status and roadmap](status.md) for what works today and what does not yet.

## Install

Download the installer for your system from the [Releases page](https://github.com/m33ga/open-architect/releases). Version 0.1.0 is not code signed, so Windows and macOS ask before the first start; [Installing Open Architect](install.md) explains the installer for each system and how to continue safely. You can also [build from source](../CONTRIBUTING.md#setup).

## Your first model

1. Start Open Architect. The start page offers **New Project** and **Open Project**, your recent projects, and read-only sample diagrams.
2. Choose **New Project** (`Ctrl+N`), pick a folder and a name such as `shop.qea`. The project opens with one root package, `Model`. There is no Save command: every change is written to the file at once.
3. In the **Browser** on the left, right-click `Model` and choose **New Package**, then **New Diagram...** on the new package. Pick **Class** and press **Create Diagram**. The diagram opens in a tab.
4. Open the **Toolbox** from the activity bar on the far left (`Ctrl+Alt+T`). Click **Class**, then click on the diagram to place it. The new class is named `Class1` and selected; press `F2`, type a name and press `Enter`.
5. Place a second class, then pick **Associate** in the Toolbox and drag from one class to the other.
6. Select a class and use the **Inspector** on the right to rename it, add attributes and operations, or write notes.
7. `Ctrl+Z` undoes any step, `Ctrl+Y` redoes it. `Ctrl+Shift+P` finds any command by name.

The [user guide](guide/window.md) explains each part of the window.

## Let an agent draw

1. Open the **Agents** panel from the activity bar and switch on **Allow agents to connect**.
2. Under **Connect an agent**, press **Connect** next to your client. Open Architect shows the change to the client's settings file before writing it.
3. Restart the client and ask it, for example: *"In Open Architect, draw a class diagram of an online shop with customers, orders, order lines and payments."*

The agent's changes appear in the window as it makes them, and each one is an undo step. [Connect your agent](agents.md) has the details for every client, and [code mode](mcp.md#code-mode) shows how an agent makes many changes in one script.

## From the command line

The `open-architect` command inspects projects and renders diagrams without opening a window:

```sh
open-architect info shop.qea
open-architect export shop.qea --all --out-dir diagrams
```

See the [command line reference](cli.md).
