# 0013 Enterprise Architect as the reference

Status: accepted. Extends D-12 and [0007](0007-fidelity-calibration.md). Milestone M6 (Enterprise Architect parity).

## Context

Open Architect was built without access to Enterprise Architect: its stored forms come from sample files and the documentation, and its renderer was calibrated against the documentation's public screenshots ([0007](0007-fidelity-calibration.md)). Enterprise Architect 17.2 (build 1722) is now available on the development machine. Milestone M6 makes it the reference for everything Open Architect already does: every project Open Architect writes must open in Enterprise Architect with nothing lost, and every diagram Open Architect draws must look exactly like the same diagram drawn by Enterprise Architect, colours and shapes included. That needs a tool that measures both, by numbers, on any machine that has Enterprise Architect.

## Decision

### A developer tool, not a gate

`cargo xtask ea` drives a locally installed Enterprise Architect through its automation interface (`EA.Repository` over COM). It runs on Windows only, needs Enterprise Architect (the trial edition is enough), and is never part of CI or of `cargo xtask check`; elsewhere it says that it is unavailable. Its numbers guide the work and are recorded in pull requests and research notes; the gate keeps checking Open Architect against its own golden files.

COM cannot be called from Rust without `unsafe`, which the workspace forbids (NFR-142). The Enterprise Architect side is therefore a set of PowerShell scripts tracked in `xtask/ea/`, run by xtask with a time limit and read back as JSON; everything else (orchestration, image comparison, reports) is Rust in xtask. Every script works on a copy of the project, because Enterprise Architect may write to a project it opens. Whatever happens, the automation server a run started (`EA.exe -Embedding`) is closed and, if it lingers, killed; Enterprise Architect windows the user opened are never touched. Runs that drive Enterprise Architect, a window or a browser take a machine wide lock (CONTRIBUTING.md, "The heavy work lock"), so parallel work never runs two at once.

### Enterprise Architect's image export

The comparison uses Enterprise Architect's own image export (`Project.PutDiagramImageToFile`, the same as File > Save Image). Two options, which Enterprise Architect keeps in the registry under `HKCU\Software\Sparx Systems\EA64\EA\OPTIONS` and reads when it starts, shape the images:

| Option | Value name | Out of the box | Meaning |
|--------|------------|---------|---------|
| Scale Saved Bitmaps | `IMG_SCALE_FACTOR3` (DWORD, percent) | 137 | Bitmap scale of saved images. |
| Frame saved images | `SAVE_IMAGE_FRAME` (DWORD) | 1 | Draw the diagram frame with its title tab. |

The harness never depends on the user's values: every script that exports images sets both for its run (the out of the box values unless asked otherwise) while it holds the heavy work lock, and puts the user's values back when Enterprise Architect has exited, whatever happens; the values are recorded in every index and report. Open Architect's images are exported with the same scale and frame setting (`open-architect export --scale 1.37 --frame`), or at a scale given with `--scale`. Observed geometry of Enterprise Architect 17.2's export at 137 percent with the frame (single classes and pairs of classes at known positions in a copy of the base project):

- The image covers the diagram's content, not its page: moving every element by the same amount moves nothing in the image.
- The frame is a 1 pixel black rectangle 8 pixels inside each image edge, with the title tab (`class <name>`) in its top left corner.
- The content's left edge lands 47 to 48 pixels and its top edge 58 to 59 pixels from the image's corner; the image is 95 to 96 pixels wider and 99 pixels taller than the content's extent at 137 percent. The content extent includes labels drawn outside a shape (an actor's name, for example).
- An empty diagram exports as 355 by 223 pixels (the frame and its title alone).
- The scale Enterprise Architect draws at is not exactly the "Scale Saved Bitmaps" factor: it varies with the diagram's extent, about 1.32 to 1.36 at the default 137 percent. The harness measures it per diagram rather than assuming it: the extent of the content in the image (neither paper nor watermark, inside the frame and below its title tab) over the extent of the diagram's objects in the project (`t_diagramobjects`), across and down. Labels outside shapes widen the content, so the estimate is a little high; Open Architect's image is measured the same way, and both are reported with the margins around the content.

Matching this geometry (extent rules, margins and rounding) is rendering work for Open Architect, measured by `ea compare` (size mismatches and offsets are reported per diagram).

### The trial watermark

The trial edition paints "EA 17.2 Unregistered Trial Version" over the whole image before it draws the diagram. It pastes one bitmap of the text (424 by 27 pixels at 137 percent, light grey with sub-pixel smoothed edges) on a grid whose steps are not whole pixels (about 453.7 by 76.5 pixels), so consecutive copies are 453 or 454 pixels apart across and 76 or 77 down; every copy is the same bitmap. Where the grid starts depends on the diagram's extent; copies start inside the image (none is cut at its left or top edge). The harness:

1. Captures the text once per run: Enterprise Architect exports a large scratch diagram, in a copy of its base project, that holds nothing but two tiny empty text elements in opposite corners. The copy of the text and the grid steps are measured away from the image's edges.
2. Finds the grid in each of Enterprise Architect's images: the rows and columns whose profile of light grey pixels best matches the text's, each refined by a pixel either way by exact matches of the text's pixels, keeping only the rows and columns the image shows. A copy may start outside the image: small images often show only the end of the first copy at their left edge ("7.2 Unregistered") or the bottom of a row at their top edge, so rows and columns are searched from a stamp's height or width before the image's top and left edges. The share of the text's pixels the image shows exactly, where it shows paper or light grey, is reported as the watermark agreement (below 1 where the diagram covers the text with white or grey).
3. Exports each diagram from Open Architect twice, on white and on black paper (`--background #000000`), and paints the watermark under Open Architect's content: per channel, `on_black + watermark * (on_white - on_black) / 255`. Paper shows the watermark, opaque content hides it, and partly covered pixels (anti-aliased edges, sub-pixel text) blend with it exactly as they would have blended with the paper.

A licensed edition paints no watermark; then the capture is plain paper and nothing is painted under Open Architect's images.

### The comparison

For each diagram, over the larger extent of both images and without shifting either:

- **Size** of both images; a mismatch counts every pixel outside the smaller image as a shape mismatch.
- **Geometry**: for both images, the content's bounds, the margins around it and the scale it was drawn at (above), next to the extent of the diagram's objects and the scale Open Architect was asked for.
- **Alignment**: the offset (within 64 pixels) at which Open Architect's image matches best. A shifted image is reported as shifted, with its offset; the numbers are still taken unshifted.
- **Exact**, **within tolerance** (every channel within 8) and **neighbourhood** (some pixel of the other image within one pixel is within 32, in both directions) ratios.
- **Colour**: over the pixels that are flat in both images (the 3 by 3 block around the pixel spans at most 2 per channel: fills, paper, the inside of thick lines, but no glyph or edge), the mean and largest per-channel difference, and the flat pixels that differ by more than 2 (colour mismatches), with their largest connected region. Colour differences are never absorbed by a tolerance: a fill that is off by 3 in one channel is a colour mismatch.
- **Shape**: pixels that fail the neighbourhood test and are not colour mismatches, the number of connected regions of at least 24 pixels, and the largest region with its bounding box. Glyph rasterization differences leave scattered specks; a missing, moved or resized line, shape or label leaves a region.

Per diagram the harness writes Enterprise Architect's image, Open Architect's image with the watermark, both side by side, a difference image (shape mismatches red, colour mismatches blue, over a faded copy of Enterprise Architect's image) and an overlay (only in Enterprise Architect red, only in Open Architect cyan); `report.json` with every number and `report.html` with the worst diagrams first.

### The corpus

`cargo xtask ea corpus` builds the standard corpus into `target/ea/projects/` and compares all of it: Enterprise Architect's example model (`EAExample.qea`, every diagram type) and base project (`EABase.qea`) copied from its installation folder, the website's showcase model built through Open Architect's MCP server (`site/scripts/showcase.mjs --model`), and every diagram type the MCP golden tests build (`xtask/ea/mcp-diagrams.mjs` from `crates/oa-mcp/tests/mcp/diagrams.json`). `target/ea/compare/summary.html` sums the numbers up per diagram type.

### The compatibility commands

`ea dump`, `ea reference` and `ea roundtrip` compare what the two programs store and how they read it.

- **Three views of a file.**
  - The rows, which `xtask/src/ea/rows.rs` reads with SQLite.
  - Enterprise Architect's reading, through its automation interface: this is how the program itself interprets the rows.
  - Open Architect's reading, through `oa-repo`, which every front end uses. It is preferred to `show --json` because it carries styles, geometry and the cross references.
  - A row difference shows what is stored differently. A reading difference shows whether it matters. For example, the automation interface lists combined fragment operands in the opposite order to the rows, which shows that the rows store them bottom first.
- **Masking.**
  - Integer keys are replaced by the natural key of the row they point at: the package path, the element type and name, the owner and name of a feature, the type, ends and name of a connector, and the diagram and item of a diagram object or link.
  - GUIDs inside text are replaced by the key of the item they name.
  - Values that are new on every write are left out: `ea_guid`, creation and modification dates, the author, package owners, save tags and diagram object unique ids (`DUID`).
  - What remains is a difference that a user or Enterprise Architect could notice.
- **What the automation interface builds differently.**
  - A construct built through COM is not always what the program's own editor writes. COM leaves the connector label caches and most message details empty, writes the short connector end styles, and lays out sequence messages itself.
  - So every difference in `reference.md` is checked against `EAExample.qea`, which Enterprise Architect's editor wrote, before it counts as an Open Architect error.
  - `reference.ps1` logs the constructs it cannot create through COM (timing lifeline states and transitions, message arguments, asynchronous and reply message kinds, link line styles, and diagram objects embedded on a border, such as entry and exit points and activity parameters). Those are compared against the example model instead.
- **Integrity check.**
  - The automation interface has no call for the Project Integrity Check: `Repository` and `Project` have no member for it.
  - The nearest calls are the model validator (`Project.ValidatePackage`, `ValidateElement`, `ValidateDiagram`). `roundtrip.ps1` runs it on the root package and reports its result. It returned false on both projects tried, and its messages go to the program's output window, which automation cannot read.
  - Running the integrity check stays a manual step in Enterprise Architect.
- **Settings outside the file.** Besides the export options above, Enterprise Architect lists attributes and operations alphabetically by default, which no row of the project records; Open Architect must draw them in that order to match.
- **Reports are measurements.** The fixes come with Open Architect tests that build their own inputs, and observed stored forms are recorded in [`docs/file-format.md`](../file-format.md).

### Third party material (D-12)

Enterprise Architect's example model, the images it exports and the projects it writes are third party material. They stay under `target/` or outside the repository and are never committed. The repository holds the scripts, the measurements and findings (in research notes and pull requests) and tests that build their own inputs.

## Consequences

- Visual work is driven by numbers per diagram: a change is done when `ea compare` shows its diagrams at the right size, unshifted, with no shape regions and no colour mismatches left, apart from glyph rasterization specks that are recorded.
- The harness depends on a local Enterprise Architect and on Windows. Results on another Windows machine can differ where Enterprise Architect uses installed fonts or display settings; the export settings in use are part of every report.
- The watermark handling relies on Enterprise Architect painting one bitmap of the text first, on a regular grid, and the diagram over it. The agreement reported per diagram shows when a future version breaks that assumption.

## Verification

- **The watermark is reproduced exactly.** Painting the captured watermark, at the grid found in the capture itself, under plain white paper reproduces Enterprise Architect's capture image pixel for pixel apart from the frame, its title and the two placeholder text elements (99.7 percent of the pixels more than 60 pixels from the edges are equal, the rest being one placeholder; agreement 0.9996). On the showcase model's seven diagrams the agreement is 0.87 to 0.99; the rest is the text hidden under shapes.
- **Identical images compare equal**, a wrong fill is a colour mismatch and not a shape mismatch, a missing line is a shape region, a shifted image is reported with its offset and a size difference is reported (unit tests in `xtask/src/ea/diff.rs`); the watermark's stamp and grid are found in a synthetic image whose grid steps are not whole pixels, and compositing keeps content and shows the watermark on paper (`xtask/src/ea/watermark.rs`).
- **The row comparison masks only what changes on every write.** Two projects made independently by `open-architect new` compare equal, and a changed column is reported with its table, row and both values (`xtask/src/ea/rows.rs`); the view comparison treats flags reported as numbers and GUIDs in another case as equal and leaves out items a sampled dump did not reach (`xtask/src/ea/dump.rs`).
- **The commands run end to end** on this machine with Enterprise Architect 17.2 (build 1722): `ea reference` builds all 15 diagrams of the specification (three embedded diagram objects cannot be placed through COM and are logged), `ea roundtrip` of the showcase model reports no Enterprise Architect error and no Open Architect command failure, and `ea dump` reads the showcase model and a 200 element sample of the example model.
