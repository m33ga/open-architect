# 0002 Desktop shell and diagram canvas (milestone M4a)

Status: accepted. Extends D-01, D-04, D-05 and D-12.

## Diagram bridge

- Two typed commands serve diagrams to the web view: `list_diagrams` and `render_diagram(diagram, options)`. A diagram is named by a `DiagramRef`, a tagged union of scene sources. The only source today is the bundled sample scenes (`tests/fidelity/scenes/`, embedded at compile time); the diagrams of an open project become a second variant once the command layer provides their scenes. The painter only sees the display list, so a new source changes nothing on the web side.
- Rendering options travel as `RenderOptions` (today the visual profile override). The command runs off the main thread and keeps one `Renderer`, created on first use with the installed fonts first and the bundled substitutes after them (D-06).
- The bridge depends on `oa-render` directly. Rendering is a query without side effects; when `oa-app` offers a query for the scene of a project diagram, the bridge takes the scene from there and still renders with `oa-render`.

## Wire format of the display list

The web view receives a lossless projection of `oa_render::DisplayList`, defined in the desktop crate with `ts-rs` bindings, instead of the serde form of the renderer's own types:

- Paths are SVG path data strings with the SVG back end's precision (0.001 pixel), which `Path2D` parses natively. Glyph outlines are path data in thousandths of an em, exactly as the SVG back end writes them.
- Colours are CSS hex strings; images are `data:` URLs (allowed by the content security policy); group markers are kept.
- Every renderer item maps to exactly one wire item in the same order; a Rust test asserts that the bridge sends the same list as a direct render (NFR-044).

This keeps the core crates free of TypeScript concerns, gives typed bindings without touching `oa-geom` or `oa-notation`, and is 55 to 60 percent of the size of the renderer's serde JSON for the fidelity scenes.

## Canvas painter

- Preparation parses every path once, caches glyph outlines by path data across diagrams, and joins each glyph run into one path. Every drawing operation carries conservative bounds (from the path data's coordinates, strokes grown by their miter reach), so a view skips what lies outside it.
- Painting sets one transform per frame (zoom times device pixel ratio, origin snapped to whole device pixels so 100 percent is crisp), uses the raster back end's miter limit of 4, fills with the non-zero rule and clips with save and restore. It never lays out or measures text.
- The canvas context is created with `willReadFrequently`, which keeps it on Chromium's software rasterizer, Skia's CPU back end, of which `tiny-skia` is a port. With the GPU rasterizer, glyph edges differed from the raster back end by up to 208 of 255 levels; with the software rasterizer the largest difference is 85 (see below).
- A view renderer paints into an off-screen cache: the whole diagram when it fits 8 million device pixels at the current zoom, otherwise the view and a third of it on each side. A pan inside the cache is a whole pixel copy, giving the pixels a direct paint would give. A zoom gesture on a diagram that takes more than 8 ms to paint shows the scaled cache and paints sharply 120 ms after the gesture stops. Measured in the application's web view on a 390 element, 540 connector diagram (a 6 by 5 tiling of the domain model sample) at 125 percent display scale: a pan frame takes 1.2 to 3.4 ms, a full repaint 44 ms at 100 percent and up to 200 ms at 20 percent zoom.
- Basic render mode (no anti-aliasing, FR-VIS-002) cannot be reproduced on a 2D canvas, which always anti-aliases paths; the painter draws such lists anti-aliased. None of the fidelity scenes uses Basic mode.

## Agreement test (D-05, NFR-041 to NFR-045)

- `cargo xtask agreement`, also run by `cargo xtask check` after the Rust tests, writes for every fidelity scene the wire display list and the raster back end's PNG of the same list at 100, 125, 150 and 200 percent (the desktop crate's `agreement_fixtures` example, bundled fonts only), then paints every list in a real Chromium engine through Vitest browser mode and Playwright and compares pixels. On Windows it drives the installed Microsoft Edge, whose engine is the engine of the Windows web view; elsewhere the installed Google Chrome (`OA_AGREEMENT_CHANNEL` overrides). No browser is downloaded.
- A pixel's difference is the largest of its three channel differences. A reference pixel is flat when every reference pixel within two pixels of it is within two units; all others are edge pixels. The two pixel radius covers a 1 pixel line at 200 percent and the anti-aliasing of strokes meeting arrowheads.
- Tolerances: flat pixels 2 units (the colour tolerance of the fidelity rule, SRS 1.7); edge pixels 96 units; mean difference 1 unit. Over 40 comparisons the largest measured values are 1 (flat), 85 (edge, glyph edges where the two rasterizers' coverage estimates differ) and 0.47 (mean); 85 to 99 percent of all pixels are identical. 96 still fails a missing black or mid-grey line (127 or more) and every missing glyph.
- Control cases in the same run prove the tolerance has teeth: the diagram shifted by one pixel, the diagram without its text and one stroke recoloured to mid grey must each fail.
- The run takes about a minute with warm builds, most of it writing the fixtures with a debug build. The browser part takes about 12 seconds and passed every repeated run.

## Shell

- State is held in pure reducers (layout, open tabs, preferences) persisted in the web view's local storage with validation on load; zoom and pan of each tab are saved when they settle. Zen mode is never restored.
- Every user-invocable function is a command in one registry with a stable identifier, category, menu placement, enablement reason and optional checked state. The menu bar, the command palette, the key bindings and the shortcut reference are all generated from it.
- Two keymap presets: Modern and EA (FR-UI-1471). EA binds only keys the baseline does not use for something else (FR-UI-1473); for example F6, which starts debugging in EA, does not cycle regions there. Two step chords and a `diagramFocus` context are supported.
- The command palette opens with Ctrl+Shift+P and F1 (Modern) and Ctrl+Shift+Q (EA), as FR-UI-1456 requires. Ctrl+K is not used for the palette: it is the chord prefix of the Modern keymap (FR-UI-1351, FR-UI-1404) and opens the Package's default diagram in EA (FR-DGM-176).
- Themes are CSS token sets switched by `data-theme` on the root element; the theme is applied before the first paint. The diagram always draws with its own profile colours on its own paper, on an endless sheet in that colour (FR-UI-1491).
- The title and menu area sits on the brand blueprint in both themes and shows the mark in its app icon colours; the start page is a drafting grid with live previews of the sample diagrams drawn by the same painter.
