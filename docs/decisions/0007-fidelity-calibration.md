# 0007 Fidelity calibration round

Status: accepted. Extends D-05, D-06 and decisions 0001 and 0006.

This round compares every diagram family the renderer draws with a public baseline screenshot, at the screenshot's own pixel coordinates, by side by side images and pixel overlays, and fixes the causes of the differences. The fidelity scenes in `tests/fidelity/uml/` that mirror a screenshot now use its coordinates. Measurements are in [`docs/research/vis-measurements.md`](../research/vis-measurements.md), the remaining differences with numbers in [`docs/research/vis-calibration-notes.md`](../research/vis-calibration-notes.md), and the changed requirement values in SRS chapter 5 (FR-VIS-017, -029, -138, -173, -179, -182, -241, -256, -257, -258).

## Text metrics

The largest single cause of differences, and of features clipped at stored element sizes, was the text size. The classic class screenshot fixes the rules exactly:

- The em size is the point size at 96 DPI with the fraction cut off: Tahoma 8 pt is drawn at 10 px, not at 10.67 px (decision 0001) or at the 11 px of `CreateFont(-MulDiv(8, 96, 72))`. Every Tahoma name and feature of `exampleofaclassdiagram.png` has exactly the width this gives.
- Glyphs advance by the font's hinted device widths (the `hdmx` table) where the font has them; otherwise by the design advance rounded. Tahoma has `hdmx`, Calibri and the bundled substitutes do not. Bi-level hinted advances computed with the TrueType interpreter (skrifa) equal the `hdmx` values for Tahoma, but for Calibri they are wider than the screenshots, which match the rounded design advances, so no hinting is run.
- The line pitch is the Windows ascent plus descent at the em size rounded as a whole, plus 1 px. It fits the three measured pitches (Tahoma 10 px: 13, Calibri 13 px: 17, Calibri 15 px: 19). Calibri 9 pt at 100 percent is therefore 16 px; the 15 px of the earlier FR-VIS-138 was a 125 percent measurement divided by 1.25.

- A saved image at another scale (FR-VIS-304) lays its text out again at the 100 percent em times the content scale, rounded to whole pixels, with the advances rounded as above and each run starting at a whole pixel: 14 px at 137 percent (not 13.67), 20 px at 200 percent. Scaling the 100 percent layout instead made feature text about 4 percent narrower than Enterprise Architect's. Measured in Enterprise Architect 17.2 (milestone M6): names and features of the website's class diagram have the same ink widths at 137 and 200 percent (112, 73 and 34 px; 162 and 49 px). The frame title is the exception: it scales the point size, 15 px at 137 percent (FR-VIS-297). The desktop canvas still scales the 100 percent layout to the display (it zooms a display list without laying it out again), so `open-architect export --text-layout scaled` reproduces the canvas for the end to end pixel check.

Text is wrapped at spaces only and words are never broken, as GDI word breaking does.

## Connector labels

The middle labels of the baseline stay above (name) or below (guard, stereotype) their anchor whatever the line direction, centred on it, so labels of vertical lines straddle the line; with opaque labels the line is hidden behind them. On routes with an even number of segments the anchor is the centre of the segment that holds the half-way point, and a label that would cross the segment before a bend moves along until it is 5 px clear. Multi-line labels are left aligned.

The baseline does not move default labels away from elements, but its layouts rarely need it. Open Architect keeps a label in its default position whenever its lines overlap no element (elements that contain the label's anchor do not count), and otherwise takes the first clear position from the other side of the line, positions slid along its segment and the other segments. Moved labels keep their stored offsets unchanged (FR-VIS-259), so stored diagrams look as in the baseline.

End labels keep 8 px beside vertical lines and 5 px beside horizontal ones; an end constraint is the second line of the multiplicity label.

## ClearType text

The screenshots show GDI ClearType text, and so do Enterprise Architect 17.2's own saved images (M6). The raster back end reproduces GDI's model (`TextSmoothing::ClearType`, FR-VIS-008): a glyph is sampled six times per pixel across and once down, a sample being in or out, each colour stripe counts the samples of a one pixel window centred on it, and each channel blends by its stripe's level (0 to 6 sixths) in a space of gamma 1.2, with the levels' weights taken from the values black text on white has in Enterprise Architect's images. Until M6 the back end covered glyphs at three times the horizontal resolution with analytic coverage, spread it with the 1-2-3-2-1 filter and blended with a contrast exponent of 0.8; Enterprise Architect's images showed that GDI's output has only seven levels per channel and no partial rows, and the model above gives them exactly. Alternatives considered:

| Option | Verdict |
|---|---|
| Keep grey-scale text everywhere | Rejected: every glyph edge differs from the screenshots in colour. |
| ClearType through the operating system (DirectWrite, GDI) | Rejected: platform dependent output and a text engine outside Rust (D-05, D-06). |
| Hinted outlines as well as sub-pixel coverage | Adopted in M6: the display list keeps one unhinted outline per glyph in em units, and the raster back end asks the fonts the list was laid out with (`rasterize_hinted`, `to_png_hinted`) for each glyph hinted at the run's size in image pixels when that size is whole, running the font's TrueType instructions for a sub-pixel target without vertical supersampling (`skrifa`). Heights, the baseline and horizontal stems then fall on whole pixels as in GDI. GDI also runs the instructions that move points across, which this target ignores as FreeType's does, so a few glyphs still differ by a sample or two across: most visibly the 15 px frame title at 137 percent, whose stems GDI draws 10 samples wide where the outline gives 7 or 8. |

`open-architect export` writes PNG files with ClearType text by default (`--text-smoothing grayscale` gives the previous output). `rasterize` and `to_png` keep grey-scale text, which is what the desktop canvas draws: a web canvas fills glyph outlines with grey-scale anti-aliasing and offers no sub-pixel rendering of paths, so the canvas agreement test and the end to end pixel check compare grey-scale images on both sides. The canvas also keeps scaling the 100 percent layout when zoomed or on a high density display, where Enterprise Architect lays text out again at the scaled em: laying out per zoom level would need a second, zoom dependent rendering beside the incrementally patched one (decision 0008), and text widths would jump when a zoom settles. Saved images lay text out at the scaled em (FR-VIS-304), and the end to end check compares the canvas with an export laid out the canvas's way (`--text-layout scaled`). MCP's `render_diagram` PNG output uses the same hinted ClearType text since M6.

## Sequence diagrams

Heads, self messages and deletes follow `exampleofasequencediagram.png` element by element (FR-VIS-173, -179, -182, -241). The renderer marks elements drawn as lifeline heads (`ElementContent::head`) so that shapes can apply the head rules.

## Stored data read in this round

- `ModelRead::cross_references` returns an item's `t_xref` rows as stored. `oa_repo::partitions` reads a `Partitions` row (`@PAR;Name=..;Size=..;GUID=..;@ENDPAR;` blocks, stored bottom first) top first, and the projection draws them as Combined Fragment operands (guard and size), State regions and Loop, Conditional and Expansion node partitions. The payload and its order were inferred until M6 and are now observed in Enterprise Architect 17.2 ([`docs/research/sequence-storage.md`](../research/sequence-storage.md), decision 0006). A row that does not parse is ignored.
- The ObjectStyle `LBL` slot moves (`OX`, `OY`, y down) or hides (`HDN`) the outside label of Ports, Pins, Activity Parameters and icon elements (observed grammar; the samples only hold zero offsets).

- Formatted notes (`<b>`, `<i>`, `<u>`, `<font color>`, `<sup>`, `<sub>`, lists, entities; observed in `ea-idl_nafv4.qea` and `pymdg_sample.qea`) are kept as styled paragraphs and drawn with their styles, bullets and numbers. Since M6 the list layout follows Enterprise Architect 17.2's images: the bullet or number at the text's left edge, 11 px further in per nested level, the item's text 30 px in at every level; `<br>` and `<br/>` are shown as text, as Enterprise Architect shows them. The size and rise of superscripts are still inferred.
- Element fonts: an element with a font face of its own lays its features out with a visibility column of 3.8 average lowercase advances of that font. Enterprise Architect 17.2's rule for that column is not identified (vis-measurements.md, "Feature column with an element font"); the approximation is the best fit of its 72 probe columns.

Still inferred or not read: suppressed compartment items, the Interface circle notation flag, sequence notes, duration and time constraints, diagram frame images and legends.

## Fidelity scenes and tools

Scenes that mirror a screenshot use its pixel coordinates, its profile and the stored attach points and anchors visible in it, so that an overlay shows only real rendering differences. The comparison tools (alignment search, side by side and overlay images) live outside the repository with the screenshots, which are third party material (D-12).
