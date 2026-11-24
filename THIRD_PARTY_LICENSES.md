# Third party material

Open Architect is licensed under Apache-2.0. The material below is bundled with it under its own licence. Rust crate dependencies are audited separately by `cargo deny` (see `deny.toml`).

## Fonts

Diagram text is shaped and drawn by Open Architect itself (decision D-06). When the original font of a diagram is not installed, a bundled open font is used instead. The font files live in `crates/oa-text/fonts/` and are compiled into the `oa-text` crate; each licence text is stored next to the files.

| Font | Files | Substitutes | Metric compatibility | Licence | Source |
|------|-------|-------------|----------------------|---------|--------|
| Carlito 1.x | `Carlito-Regular.ttf`, `Carlito-Bold.ttf`, `Carlito-Italic.ttf`, `Carlito-BoldItalic.ttf` | Calibri (default diagram font, FR-VIS-011) and any unknown family | Metric compatible with Calibri | SIL Open Font License 1.1, reserved font name "Carlito" (`LICENSE-Carlito.txt`) | https://github.com/google/fonts/tree/main/ofl/carlito |
| Selawik 1.01 | `Selawik-Regular.ttf`, `Selawik-Bold.ttf` | Segoe UI | Metric compatible with Segoe UI | SIL Open Font License 1.1, reserved font name "Selawik" (`LICENSE-Selawik.txt`) | https://github.com/microsoft/Selawik |
| DejaVu Sans Condensed 2.37 | `DejaVuSansCondensed.ttf`, `DejaVuSansCondensed-Bold.ttf`, `DejaVuSansCondensed-Oblique.ttf`, `DejaVuSansCondensed-BoldOblique.ttf` | Tahoma (VP-A diagram font, FR-VIS-012), Verdana | Not metric compatible; advance widths of a reference string are within 2 percent of Tahoma (regular) and 0.5 percent (bold) | Bitstream Vera Fonts licence plus public domain DejaVu changes (`LICENSE-DejaVu.txt`), a permissive licence | https://github.com/dejavu-fonts/dejavu-fonts |

No open font with a compatible licence is metric compatible with Tahoma. The Wine project's Tahoma replacement is metric compatible but licensed under the GNU LGPL 2.1, so it is not bundled; DejaVu Sans Condensed is the closest permissively licensed design. When Tahoma itself is installed it is always preferred.
