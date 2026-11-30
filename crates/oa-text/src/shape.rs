//! Shaping and measurement.

use std::sync::Arc;

use crate::{Font, FontDb, LineMetrics, TextStyle};

/// One positioned glyph of a shaped run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapedGlyph {
    /// Glyph id in the font.
    pub id: u16,
    /// Horizontal pen position relative to the run origin, in pixels.
    pub x: f64,
    /// Vertical offset relative to the baseline, in pixels (y down).
    pub y: f64,
    /// Advance width in pixels.
    pub advance: f64,
    /// Byte offset of the first character of the cluster.
    pub cluster: u32,
}

/// A single-line run of text in one style, shaped and measured.
#[derive(Debug, Clone)]
pub struct ShapedText {
    /// The resolved face.
    pub font: Arc<Font>,
    /// The requested style.
    pub style: TextStyle,
    /// The source text.
    pub text: String,
    /// Positioned glyphs.
    pub glyphs: Vec<ShapedGlyph>,
    /// Total advance width in pixels.
    pub width: f64,
    /// The em size the glyphs are drawn at ([`TextStyle::em_px`]).
    pub em: f64,
    /// Line metrics of the face at the style size.
    pub metrics: LineMetrics,
}

/// A piece of text with its style, for lines mixing bold, italic and
/// underlined runs.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSpan {
    /// The text of the span.
    pub text: String,
    /// The style of the span.
    pub style: TextStyle,
}

impl TextSpan {
    /// Creates a span.
    pub fn new(text: impl Into<String>, style: TextStyle) -> Self {
        Self {
            text: text.into(),
            style,
        }
    }
}

/// Features disabled to match GDI text output: no kerning, no ligatures.
fn gdi_features() -> [harfrust::Feature; 3] {
    let off = |tag: &[u8; 4]| harfrust::Feature::new(harfrust::Tag::new(tag), 0, ..);
    [off(b"kern"), off(b"liga"), off(b"clig")]
}

impl FontDb {
    /// Shapes one line of text. Line breaks are not interpreted; use
    /// [`FontDb::wrap`] first.
    pub fn shape(&self, text: &str, style: &TextStyle) -> ShapedText {
        let font = self.font(style);
        let size = style.em_px();
        let metrics = font.line_metrics(size);
        let mut glyphs = Vec::new();
        let mut pen = 0.0;
        let shaper = harfrust::ShaperFont::new(font.model());
        let mut output = harfrust::Buffer::new();
        output.push_str(text);
        output.guess_segment_properties();
        let features = gdi_features();
        let options = harfrust::ShapeOptions::new().features(&features);
        if harfrust::shape(&shaper, &mut output, options).is_ok() {
            let scale = size / font.units_per_em();
            let bold_extra = if font.synthetic_bold() { 1.0 } else { 0.0 };
            for (info, pos) in output.glyph_infos().iter().zip(output.glyph_positions()) {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "glyph ids of OpenType fonts fit in 16 bits"
                )]
                let id = info.glyph_id as u16;
                // GDI places glyphs on whole pixels with integer advances:
                // the hinted device widths where the font lists them,
                // otherwise the design advance rounded.
                let advance = font
                    .device_advance(id, size)
                    .unwrap_or_else(|| (f64::from(pos.x_advance) * scale).round())
                    + bold_extra;
                glyphs.push(ShapedGlyph {
                    id,
                    x: pen + (f64::from(pos.x_offset) * scale).round(),
                    y: -(f64::from(pos.y_offset) * scale).round(),
                    advance,
                    cluster: info.cluster,
                });
                pen += advance;
            }
        }
        ShapedText {
            font,
            style: style.clone(),
            text: text.to_owned(),
            glyphs,
            width: pen,
            em: size,
            metrics,
        }
    }

    /// Width of one line of text in pixels.
    pub fn measure(&self, text: &str, style: &TextStyle) -> f64 {
        self.shape(text, style).width
    }

    /// Shapes a line made of differently styled spans. Returns every run with
    /// its horizontal offset from the line start.
    pub fn shape_spans(&self, spans: &[TextSpan]) -> Vec<(f64, ShapedText)> {
        let mut x = 0.0;
        spans
            .iter()
            .map(|span| {
                let run = self.shape(&span.text, &span.style);
                let at = x;
                x += run.width;
                (at, run)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::TextSpan;
    use crate::{FontDb, TextStyle};

    #[test]
    fn empty_text_has_no_width() {
        let db = FontDb::bundled();
        assert!(db.measure("", &TextStyle::default()).abs() < f64::EPSILON);
    }

    #[test]
    fn bold_is_wider_than_regular() {
        let db = FontDb::bundled();
        let regular = TextStyle::new("Calibri", 9.0);
        let bold = regular.clone().with_bold(true);
        let text = "AddressBook getContact(): Contact";
        assert!(db.measure(text, &bold) > db.measure(text, &regular));
    }

    #[test]
    fn advances_are_whole_pixels() {
        let db = FontDb::bundled();
        let run = db.shape("Wave AV To", &TextStyle::new("Tahoma", 8.0));
        for g in &run.glyphs {
            assert!((g.advance - g.advance.round()).abs() < 1e-9);
        }
        // No kerning: "AV" advances equal the sum of single glyph advances.
        let av = db.measure("AV", &run.style);
        let sum = db.measure("A", &run.style) + db.measure("V", &run.style);
        assert!((av - sum).abs() < 1e-9);
    }

    /// FR-VIS-017: text is laid out at the whole pixel em size with the
    /// font's hinted device widths. Checked against
    /// `exampleofaclassdiagram.png` when Tahoma is installed; the bundled
    /// fonts carry no device widths.
    #[test]
    fn fr_vis_017_installed_tahoma_matches_baseline_widths() {
        let db = FontDb::with_installed_fonts();
        let style = TextStyle::new("Tahoma", 8.0);
        if db.font(&style).source() != crate::FontSource::Installed {
            return;
        }
        let w = db.measure("getPrimaryContactMethod() : String", &style);
        assert!((w - 163.0).abs() < 1e-9, "{w}");
        let w = db.measure("AddressBook", &style.with_bold(true));
        assert!((w - 67.0).abs() < 1e-9, "{w}");
    }

    #[test]
    fn fr_vis_017_em_size_and_line_pitch() {
        let db = FontDb::bundled();
        let tahoma = TextStyle::new("Tahoma", 8.0);
        assert!((tahoma.em_px() - 10.0).abs() < 1e-9);
        assert!((TextStyle::new("Calibri", 9.0).em_px() - 12.0).abs() < 1e-9);
        // FR-VIS-138: Calibri 9 pt has a 16 px pitch at 100 percent.
        let m = db.line_metrics(&TextStyle::new("Calibri", 9.0));
        assert!((m.height - 16.0).abs() < 1e-9, "{m:?}");
        assert!((db.shape("x", &tahoma).em - 10.0).abs() < 1e-9);
    }

    #[test]
    fn calibri_width_matches_known_metrics() {
        // Carlito is metric compatible with Calibri: "Account" at 9 pt bold.
        let db = FontDb::bundled();
        let w = db.measure("Account", &TextStyle::new("Calibri", 9.0).with_bold(true));
        assert!((38.0..=46.0).contains(&w), "{w}");
    }

    #[test]
    fn spans_are_laid_out_left_to_right() {
        let db = FontDb::bundled();
        let style = TextStyle::default();
        let spans = [
            TextSpan::new("name", style.clone()),
            TextSpan::new(": int", style.with_italic(true)),
        ];
        let runs = db.shape_spans(&spans);
        assert_eq!(runs.len(), 2);
        assert!(runs[0].0.abs() < f64::EPSILON);
        assert!((runs[1].0 - runs[0].1.width).abs() < f64::EPSILON);
    }

    proptest! {
        #[test]
        fn width_is_additive_over_spaces(a in "[a-zA-Z]{0,12}", b in "[a-zA-Z]{0,12}") {
            let db = FontDb::bundled();
            let style = TextStyle::default();
            let joined = db.measure(&format!("{a} {b}"), &style);
            let parts = db.measure(&a, &style) + db.measure(" ", &style) + db.measure(&b, &style);
            prop_assert!((joined - parts).abs() < 1e-9);
        }
    }
}
