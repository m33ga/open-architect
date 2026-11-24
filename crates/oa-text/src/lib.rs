//! Font loading, text shaping and text measurement for diagram text.
//!
//! Decision D-06: Open Architect measures and shapes diagram text itself, with
//! bundled metric compatible fonts as a fallback, so that line breaks and label
//! sizes are identical on every platform. No operating system text API is used.
//!
//! - [`FontDb`] resolves a requested face in the D-06 order: the installed
//!   original font first, then a bundled metric compatible open font
//!   (Carlito for Calibri, Selawik for Segoe UI, `DejaVu Sans Condensed` as the
//!   closest open substitute for Tahoma). Tests use [`FontDb::bundled`], which
//!   never looks at the fonts installed on the machine, so results are
//!   deterministic across platforms.
//! - Shaping uses `harfrust` (the maintained `HarfBuzz` port that succeeds
//!   `rustybuzz`, see `docs/decisions/0001-rendering-core.md`) with kerning
//!   and ligatures disabled and glyph
//!   advances rounded to whole pixels, which is how the GDI text output of the
//!   baseline positions glyphs.
//! - Line metrics follow the GDI rules: the line height is the Windows ascent
//!   plus descent of the font, rounded up to whole pixels (FR-VIS-017,
//!   FR-VIS-138).
//! - [`wrap`](FontDb::wrap) breaks text at word boundaries and breaks a single
//!   word only when it does not fit on a line by itself (FR-VIS-029).
//! - Glyph outlines are extracted as [`oa_geom::Path`]s in em units, so the
//!   renderer can draw text without any platform text engine (D-05).
//!
//! Layering: depends only on `oa-geom`.

mod bundled;
mod fonts;
mod shape;
mod style;
mod wrap;

pub use bundled::{BUNDLED_FONTS, BundledFont};
pub use fonts::{Font, FontDb, FontSource, LineMetrics};
pub use shape::{ShapedGlyph, ShapedText, TextSpan};
pub use style::{TextStyle, pt_to_px};
