# 0012 Brand mark and shell design system

Status: accepted. Extends D-13 (original artwork) and decision 0002 (shell: themes as token sets). Supersedes the brand mark of decision 0002 and its "title and menu area on the brand blueprint" and "drafting grid start page". The brand is described in [`docs/brand.md`](../brand.md), the design system in [`DESIGN.md`](../../DESIGN.md).

## Why

The owner asked for a new logo and a cleaner interface: "simplistic and minimalist vibe, robust tool". The previous shell put the title bar on a saturated blue field, drew a drafting grid behind the start page, used soft focus halos, brightness filters and teal for decoration (diagram icons, relationship icons, two primary buttons on one screen). Next to a diagram that must look exactly like Enterprise Architect's, the chrome competed with the work.

## The mark

A model element's frame, open at one corner, where its resize handle sits. It is drawn on a 256 unit grid with every edge on a multiple of 16, so the 16 px rendering lands on whole pixels; the reversed files thin the frame by 2 units. Graphite (#151B23) and Handle teal (#0E9C8A, Bright teal #2BC4B0 on dark). The name is IBM Plex Sans SemiBold (SIL OFL), outlined. Alternatives considered: a block A with a generalization arrowhead counter (sturdy, but its counter closes at 16 px and its silhouette reads as a bookmark), a hollow inheritance arrow (reads as "upload"), two classes joined by an orthogonal connector (reads as the generic hierarchy icon), and the handle at the top-right corner (reads as the "open in new window" icon). Concept boards and test sheets are kept outside the repository; no trademark search has been made.

The Windows icon carries a full-bleed small-size cut for its 16, 24 and 32 px entries, and the MCP Bundle now ships `icon.png` (the bundle had none).

## The shell

- **Tokens.** Two grounds (chrome grey and paper) and a raised ground for what floats, two rule strengths plus a control outline that reaches 3:1, graphite ink and one muted ink, and the teal accent with a pressed shade, an on-accent colour and two tints. The dark theme redefines the same names. Old token names that components still use (`--color-bg`, `--color-surface`, `--color-raised`, `--color-activity-bar`) keep their meaning.
- **Teal means current.** Selection, focus, primary actions and live state only. Diagram and relationship icons became ink; the Browser's empty-state actions became secondary because the start page carries the primary one.
- **Shapes and depth.** Radii of 3, 4 and 6 px; hairline rules and tonal layering for structure, two shadows only for menus, dialogs and floating tools.
- **Type.** The platform UI font in two weights, a 11/12/13/15/22 px scale, tabular figures; monospace only for code, URLs and licence texts.
- **Signature.** The handle: a 5 px teal square marks the view on show in the activity bar, and agent states are small squares.
- **Small windows.** The search button drops its label below 1100 px, the brand name and its key caps below 900 px.

## What does not change

The diagram canvas: shapes, connectors, labels, paper colours, the editing overlay (`--overlay-*`) and the in-place name editor keep their values; no file under `crates/`, `tests/golden` or `apps/desktop/src/canvas/` changes, and the canvas agreement and pixel tests run unchanged. Every command, menu, shortcut, label and accessible name stays as it was.

## Verification

`apps/desktop/e2e/screens.e2e.mjs`, run by `cargo xtask e2e` after the other scripts, creates a project through the stdio MCP server, then visits the start page, a class diagram, the Toolbox and Inspector, a menu, a context menu, the command palette, the New Diagram, About, shortcuts, update and Find dialogs and the Agents panel in both themes at 1280 by 720, and the diagram at 1024 by 640 and 800 by 560. It saves every screenshot to `target/e2e/screens/` and fails when the document scrolls, when an element lies outside the window without a clipping ancestor, or when a panel scrolls sideways.
