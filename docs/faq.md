# Frequently asked questions

## Is Open Architect made by Sparx Systems?

No. Open Architect is an independent open source project. It is not affiliated with, endorsed by, or derived from the source code of Sparx Systems Pty Ltd. "Enterprise Architect" is a trademark of Sparx Systems Pty Ltd, named here only to describe compatibility. No Sparx Systems code, images, icons or text are part of Open Architect.

## How can it draw like Enterprise Architect without its code?

By measuring. The renderer was written from scratch and calibrated against Enterprise Architect's public documentation screenshots: the text metrics, line pitch, label placement, arrowheads, gradients and shadows were measured from those images and turned into requirements and tests. The file format follows the repository schema that Enterprise Architect's own published scripts and existing `.qea` files show. Decisions [0001](decisions/0001-rendering-core.md), [0003](decisions/0003-metamodel-and-diagram-projection.md) and [0007](decisions/0007-fidelity-calibration.md) describe how.

## Can I open my existing Enterprise Architect models?

Yes, if they are `.qea` or `.qeax` files. Older `.eap` and `.eapx` files must be converted to `.qea` in Enterprise Architect first. What does not render yet (for example SysML or BPMN elements) is kept untouched and shown as a placeholder. The other direction works too: Enterprise Architect 17.2 opens, changes and saves files written by Open Architect without errors. Some details are still stored differently from Enterprise Architect's own forms, and work on them is under way. See [File format](file-format.md).

## Does it cost anything? Is there an account?

No and no. Open Architect is free and open source under the Apache License 2.0. It works on files on your disk and has no account, no cloud service and no telemetry.

## Does Open Architect send my model to an AI service?

No. Open Architect never contacts an AI service itself. When you connect an agent, the agent runs in its own client (Claude Code, Cursor, ...), which talks to Open Architect on your machine; what that client sends to its model provider is up to the client. Agents can only reach Open Architect while **Allow agents to connect** is on, and only with the installation's token. See [Connect your agent](agents.md#security).

## Does it make any network requests?

Only the update check, and only when you ask for it (**Help > Check for Updates**) or switch on **Check for Updates at Start**. Version 0.1.0 cannot update itself, so it makes no update request at all. The agent server listens on the loopback interface only.

## Can an agent break my model?

Every change an agent makes is checked against the UML rules, appears in the window at once and is an ordinary undo step; **Undo agent changes** in the Agents panel takes back everything agents did since your own last edit. By default deletions wait for your answer, and you can make agents read only or switch them off per project.

## Which agents work with it?

Any client that speaks the Model Context Protocol. Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI and Gemini CLI can be connected with one click; for others, point them at `open-architect mcp --app`. See [Connect your agent](agents.md).

## Which systems does it run on?

It is built for Windows 10 and 11 (x64), macOS 11 or later (Apple silicon and Intel) and Linux (x64 and arm64, glibc 2.35 or later). Today it is developed and tested end to end on Windows; the macOS and Linux packages are built and checked automatically but have not yet been installed by people on real machines. See [Status and roadmap](status.md).

## Where do I download it?

From the [Releases page](https://github.com/m33ga/open-architect/releases). [Installing Open Architect](install.md) explains each installer; you can also [build it from source](../CONTRIBUTING.md#setup).

## Why do Windows and macOS warn me when I install it?

Version 0.1.0 is not code signed, so Windows SmartScreen says "Windows protected your PC" and macOS refuses the app until you allow it. [Installing Open Architect](install.md) shows the safe way past each warning and how to check the download against the published checksums and build provenance first.

## How do I report a bug or a security problem?

Bugs and ideas go to the [issue tracker](https://github.com/m33ga/open-architect/issues). Report security problems privately, as described in the [security policy](../SECURITY.md).
