# 0001 Rendering core (milestone M2)

Status: accepted. Extends D-05, D-06, D-07 and D-08.

## Layering: oa-layout below oa-render

The renderer draws routed connectors, so it needs `oa-layout`. Both crates were on layer 3, where same-layer dependencies are not allowed. Routing works on plain geometry (D-08) and needs nothing from the notation or the renderer, so `oa-layout` moves to layer 2 next to `oa-notation`, and `oa-render` (layer 3) depends on it. `oa-notation` no longer depends on `oa-model`: shapes draw plain element content, and `oa-app` maps repository data into the renderer's scene type.

## Text: harfrust, skrifa, fontdb and GDI compatible metrics

- Shaping uses `harfrust`, not `cosmic-text`. `cosmic-text` brings its own line breaking, font fallback and layout, which would have to be worked around to reproduce the baseline's GDI text; with a plain shaper the line layout stays in our code.
- D-06 names `rustybuzz`. Its maintainer has declared it unmaintained (RUSTSEC-2026-0206) and the same holds for `ttf-parser` (RUSTSEC-2026-0192), so `cargo deny` rejects them as direct dependencies. `harfrust` is the HarfBuzz project's maintained port with the same algorithm; font tables, metrics and glyph outlines come from `read-fonts` and `skrifa` (Google Fonts "fontations"), which share one parsed font with `harfrust`. `fontdb` is only used to find installed fonts.
- Kerning and ligatures are disabled and every glyph advance is rounded to whole pixels, which is how GDI `TextOut` positions glyphs.
- Line height is the font's Windows ascent plus descent at the em size, rounded up (Calibri 9 pt gives the 15 px pitch of FR-VIS-138).
- Fonts resolve in the D-06 order: the installed original, then a bundled substitute. Tests use `FontDb::bundled()` so they never see the machine's fonts. Bundled: Carlito (Calibri, metric compatible, OFL), Selawik (Segoe UI, metric compatible, OFL), DejaVu Sans Condensed (closest permissive design to Tahoma; no openly licensed metric compatible Tahoma exists). Licences are in `THIRD_PARTY_LICENSES.md`.

## Display list

A flat, ordered `Vec<Item>` with a shared glyph table:

- `fill` (path, solid colour or linear gradient with stops), `stroke` (path, colour, width, dash array, cap, join), `glyphs` (origin, em size, colour, source text, family and style, glyph indices with offsets), `image` (rect, base64 PNG), `push_clip`/`pop_clip`, `begin_group`/`end_group` (scene ids).
- Glyph outlines are stored once per face and glyph, in em units with y down, so a painter only scales and translates them. Coordinates are diagram pixels at 100 percent; back ends apply the zoom.
- Serialized with serde (internally tagged `op`), versioned by `DISPLAY_LIST_VERSION`.

Shapes in `oa-notation` emit the same vocabulary (`DrawOp`: fill, stroke, clip, positioned text line), which is the Shape Script drawing model of D-07; the renderer turns text lines into glyph runs.

## Back ends

- SVG: numbers with at most three decimals, ids in drawing order, so output is byte identical. Text is written as `<text>` (FR-VIS-309) or, on request, as glyph outlines.
- Raster: `tiny-skia`, glyphs filled from outlines, 24-bit PNG through the `png` crate. Basic mode turns off anti-aliasing and gradients (FR-VIS-002).
