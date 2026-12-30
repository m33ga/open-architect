# M6 Enterprise Architect parity

Open Architect was built without access to Enterprise Architect: the stored forms it writes were taken from sample files and the documentation, and the renderer was calibrated against the documentation's public screenshots. Enterprise Architect 17.2 is now available on the development machine. This milestone uses it as the reference for everything Open Architect already does, so that:

1. **Compatibility.** Every project Open Architect writes opens in Enterprise Architect with the same model, the same diagrams and nothing reported as broken, and every construct Open Architect writes is stored in the same tables, columns and values Enterprise Architect writes for it. Projects written by Enterprise Architect open in Open Architect with nothing lost.
2. **Visual identity.** A diagram drawn by Open Architect looks exactly like the same diagram drawn by Enterprise Architect: the same element sizes and positions, the same shapes (outlines, corner radii, icons, arrowheads, dash patterns), the same colours (fills, gradients, borders, text and shadows, measured from Enterprise Architect's output and used as exact values), the same fonts and text positions, line routes and labels. Enterprise Architect's default theme is Open Architect's default appearance.

The scope is the functionality Open Architect has today: the diagram types, element and connector types, appearance options and editing operations it already offers (see [Diagram types](../diagrams.md)), in the desktop application, the command line exports and the MCP server. New modelling features are out of scope.

## Ground truth

- Enterprise Architect 17.2 (build 1722) on Windows, driven through its automation interface (`EA.Repository` over COM). It opens a project, reports its contents and exports any diagram as a PNG. No part of Enterprise Architect is copied or linked; it is used only as an external program to compare against (D-12).
- The trial edition draws an "Unregistered Trial Version" watermark under every exported diagram. The watermark is drawn first and the diagram over it, so the comparison takes it from an empty diagram and paints it under Open Architect's background before comparing.
- Enterprise Architect's image export scales by 137 percent ("Scale Saved Bitmaps") and frames the diagram by default; the comparison uses the same settings on both sides and records them.
- Reference material: the example model and the base project shipped with Enterprise Architect, Enterprise Architect's model patterns imported into a project, projects that Enterprise Architect builds through its automation interface (one of every construct Open Architect offers), and projects that Open Architect builds through its MCP server. Files and images that come from Enterprise Architect are third party material and stay out of the repository, like the screenshots before them (D-12); measurements and findings go into the research notes.

## Acceptance criteria

- **Opens in Enterprise Architect.** Every project in the corpus that Open Architect wrote opens in Enterprise Architect without an error, and Enterprise Architect's view of it (packages, elements with their properties, features, tagged values and stereotypes, connectors with both ends, diagrams with their objects, links and styles) equals Open Architect's.
- **Stored like Enterprise Architect.** For every construct, Open Architect writes the same rows as Enterprise Architect does for the same construct, column by column, apart from identifiers, GUIDs, timestamps and the author. Every remaining difference is listed with its reason.
- **Round trip.** A project written by Open Architect, then changed and saved by Enterprise Architect, opens in Open Architect with everything Enterprise Architect wrote; the reverse holds as well.
- **Looks the same.** For every diagram of the corpus, Open Architect's export at Enterprise Architect's export settings has the same size as Enterprise Architect's, and the comparison finds no structural difference (no misplaced or missing line, shape or label) and no colour difference outside glyph edges. Remaining pixel differences are limited to glyph rasterization, with the measured numbers recorded per diagram. The desktop canvas keeps agreeing with the export (the canvas agreement test).
- **Documented.** Every document that described an inferred stored form, an unverified value or the missing Enterprise Architect check describes what was observed instead.

## Phase 1: the reference harness

A Windows only developer tool, `cargo xtask ea`, that needs a local Enterprise Architect and is not part of CI ([decision 0013](../decisions/0013-enterprise-architect-reference.md), [CONTRIBUTING.md](../../CONTRIBUTING.md#the-enterprise-architect-reference-harness)):

- `render`: export every diagram of a project with Enterprise Architect, with an index of diagrams.
- `compare`: export the same diagrams with Open Architect, composite the watermark, compare, and write side by side, overlay and difference images and a report with per diagram numbers.
- `corpus`: build the standard corpus (Enterprise Architect's example model and base project, the showcase model and the MCP golden diagrams) and compare all of it, with a summary per diagram type.
- `dump`: Enterprise Architect's view of a project as normalized JSON, compared with Open Architect's.
- `reference`: build the reference construct projects with Enterprise Architect's automation interface and with Open Architect's MCP server, and compare their rows table by table.
- `roundtrip`: open a project written by Open Architect in Enterprise Architect, change and save every kind of item, and read it back.

Enterprise Architect runs, desktop end to end tests and the canvas agreement test take a machine wide lock, so that parallel work never runs two of them at once.

## Phase 2: work packages

Each package is one or more pull requests with tests, golden updates and documentation. The harness reports decide the order inside a package.

| Package | Area |
|---------|------|
| Timing diagrams | Read and write a timing lifeline's states and transitions the way Enterprise Architect stores them (observed in the example model). |
| Sequence storage | Messages, activations, fragments, operands and interaction uses stored as Enterprise Architect stores them; message labels Enterprise Architect shows as written. |
| Project baseline | A new project equals Enterprise Architect 17.2's base project; `.qeax`; options and seed rows. |
| Elements and features | Every element type, attributes, operations, parameters, tagged values, stereotypes and feature order. |
| Connectors | Every connector type, ends, roles, multiplicities, line styles and label positions. |
| Diagrams | Diagram rows, styles, diagram objects and links, notes, frames, hyperlinks and diagram references. |
| Behavioural storage | State regions, activity partitions, combined fragment operands and other `t_xref` payloads. |
| Text and theme | Enterprise Architect's default theme, fonts, glyph rasterization, export scale, frame and margins; the four appearance profiles recalibrated against Enterprise Architect's themes. Precedes the other visual packages. |
| Structural shapes | Class, interface, enumeration, data type, object, package, component, composite structure, port and deployment notation. |
| Use case and common shapes | Use cases, actors, analysis and custom elements, notes, text, boundaries, hyperlinks, navigation cells, diagram frames. |
| Connector drawing | Line styles, routes, arrowheads and labels. |
| Activity and state | Activity, state machine and interaction overview notation. |
| Interactions | Sequence, communication and timing notation and layout. |
| Desktop canvas | The window draws what the export draws; editing in the window stays smooth. |

## Phase 3: final verification

The whole corpus through every harness command, the complete quality gate, the desktop application checked by hand against Enterprise Architect side by side, and the documentation reviewed as a whole: every page, the website and its images (regenerated from the application) describe the result. The milestone ends with a new release made by the procedure in [releasing](../releasing.md).

## Way of working

- Work packages run in parallel in separate git worktrees, at most three at a time, each building with a limited number of jobs. Enterprise Architect runs, end to end tests, the canvas agreement test and full quality gates are serialized by the machine wide lock.
- Every change arrives as a pull request that passes `cargo xtask check`, follows Conventional Commits and the crate layering rule, and updates the documentation it affects. Pull requests are reviewed, verified against Enterprise Architect and merged one at a time onto `main`.
