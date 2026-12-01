# Product

<!-- impeccable:product-schema 1 -->

Inferred from the repository and the owner's written brief; no interview took place. Facts marked (inferred) were not confirmed in person.

## Platform

web

The interface is a React web view inside a Tauri 2 desktop shell on Windows, macOS and Linux. It behaves as a desktop application (menu bar, docked panels, keyboard shortcuts), not as a website.

## Users

Software and enterprise architects, developers and students who model systems in UML, many of them coming from Sparx Enterprise Architect (inferred from the compatibility goal). They work in long, focused sessions on a laptop or desktop screen, alternating between the keyboard and the mouse. A second audience is AI agents that build models through the MCP server while a person watches the window and keeps or undoes the changes.

## Product Purpose

An open source, installable desktop modeling tool that opens and saves Enterprise Architect compatible project files, draws diagrams that match EA pixel for pixel, and lets AI assistants read and build models through a built-in MCP server. Success is a modeler who can do their daily work here without missing EA, and trust what the agent did.

## Positioning

The diagram looks exactly like EA's while the shell around it is modern: one command registry behind menus, palette and shortcuts, two keymaps (Modern and EA), live agent edits as ordinary undo steps. Open source, local files, no account.

## Operating Context

- Projects are `.qea` SQLite files on the user's disk; the window holds one project.
- Main regions: title and menu bar, activity bar, Browser (model tree), editor tabs with the diagram canvas, Toolbox, Inspector, Agents panel, status bar; dialogs for new diagram, find, about, updates, shortcuts and confirmations; command palette.
- Display scales 100 to 200 percent; window sizes down to small laptop screens (1280 by 720 must not overflow).

## Capabilities and Constraints

- The diagram canvas content (shapes, connectors, labels, paper) is drawn by Rust and calibrated to match EA; the shell may change, the canvas may not.
- Content security policy forbids remote content and inline styles or scripts: fonts and icons must ship with the application.
- Every function is a command with a stable identifier; menus, palette and shortcuts are generated from the registry.

## Brand Commitments

- Name: Open Architect. Logo and colours in `docs/brand.md`: the open frame and handle mark, graphite and teal.
- Owner's direction for the interface (verbatim): "do a pass with the /impeccable skill over the interface of openarchitect, you can redesign it so it looks cleaner (simplistic and minimalist vibe, robust tool)". The accent comes from the logo.
- Original artwork only: nothing copied from Sparx Systems or Enterprise Architect.

## Evidence on Hand

Sample diagrams under `tests/fidelity/scenes/` and `tests/fidelity/uml/`; no reference models are in the repository yet. No testimonials, customers or benchmarks exist; none may be invented.

## Product Principles

1. The diagram is the work; the shell serves it and stays out of its way.
2. Every action is reachable from the keyboard and named the same everywhere.
3. Nothing the agent does is hidden or irreversible.
4. Familiar to EA users where it matters, calmer and clearer where EA is not.

## Accessibility & Inclusion

WCAG 2.1 AA contrast for text and controls in both themes, full keyboard reachability with visible focus, respect for reduced motion, and no layout overflow at 1280 by 720 or smaller windows.
