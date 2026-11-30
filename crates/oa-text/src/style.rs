//! Text style requests.

use serde::{Deserialize, Serialize};

/// Converts a font size in points to pixels at 96 DPI and 100 percent zoom
/// (FR-VIS-017: 9 pt is a 12 px em).
pub fn pt_to_px(pt: f64) -> f64 {
    pt * 96.0 / 72.0
}

/// A requested text style: font family, size and decoration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextStyle {
    /// Requested font family, for example `Calibri`.
    pub family: String,
    /// Size in points.
    pub size_pt: f64,
    /// Bold weight.
    pub bold: bool,
    /// Italic or oblique style.
    pub italic: bool,
    /// Underlined.
    pub underline: bool,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self::new("Calibri", 9.0)
    }
}

impl TextStyle {
    /// A regular style of the family and point size.
    pub fn new(family: impl Into<String>, size_pt: f64) -> Self {
        Self {
            family: family.into(),
            size_pt,
            bold: false,
            italic: false,
            underline: false,
        }
    }

    /// The em size in pixels.
    pub fn size_px(&self) -> f64 {
        pt_to_px(self.size_pt)
    }

    /// The em size the baseline draws the font at: the pixel size cut to
    /// whole pixels (8 pt is 10 px, 9 pt 12 px). Glyphs, advances and line
    /// metrics all use this size. Measured: Tahoma names and features in
    /// `exampleofaclassdiagram.png` have exactly the hinted advances of
    /// Tahoma at 10 px ("getPrimaryContactMethod() : String" 163 px, bold
    /// "AddressBook" 67 px), not at 11 px (172, 74) or 10.67 px.
    pub fn em_px(&self) -> f64 {
        (self.size_px() + 1e-9).floor().max(1.0)
    }

    /// This style with bold set as given.
    #[must_use]
    pub fn with_bold(mut self, bold: bool) -> Self {
        self.bold = bold;
        self
    }

    /// This style with italic set as given.
    #[must_use]
    pub fn with_italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// This style with underline set as given.
    #[must_use]
    pub fn with_underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{TextStyle, pt_to_px};

    #[test]
    fn nine_points_is_a_twelve_pixel_em() {
        // FR-VIS-017
        assert!((pt_to_px(9.0) - 12.0).abs() < 1e-12);
        assert!((TextStyle::new("Tahoma", 8.0).size_px() - 32.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn builders_set_flags() {
        let s = TextStyle::default()
            .with_bold(true)
            .with_italic(true)
            .with_underline(true);
        assert!(s.bold && s.italic && s.underline);
    }
}
