//! The open fonts bundled with Open Architect (licences in
//! `THIRD_PARTY_LICENSES.md` and next to the font files).

/// A font file compiled into the binary.
#[derive(Debug, Clone, Copy)]
pub struct BundledFont {
    /// Family label used for resolution.
    pub family: &'static str,
    /// Bold face.
    pub bold: bool,
    /// Italic or oblique face.
    pub italic: bool,
    /// File name under `crates/oa-text/fonts/`.
    pub file: &'static str,
    /// The font file.
    pub data: &'static [u8],
}

macro_rules! font {
    ($family:literal, $bold:literal, $italic:literal, $file:literal) => {
        BundledFont {
            family: $family,
            bold: $bold,
            italic: $italic,
            file: $file,
            data: include_bytes!(concat!("../fonts/", $file)),
        }
    };
}

/// Every bundled font face.
pub static BUNDLED_FONTS: &[BundledFont] = &[
    font!("Carlito", false, false, "Carlito-Regular.ttf"),
    font!("Carlito", true, false, "Carlito-Bold.ttf"),
    font!("Carlito", false, true, "Carlito-Italic.ttf"),
    font!("Carlito", true, true, "Carlito-BoldItalic.ttf"),
    font!("Selawik", false, false, "Selawik-Regular.ttf"),
    font!("Selawik", true, false, "Selawik-Bold.ttf"),
    font!(
        "DejaVu Sans Condensed",
        false,
        false,
        "DejaVuSansCondensed.ttf"
    ),
    font!(
        "DejaVu Sans Condensed",
        true,
        false,
        "DejaVuSansCondensed-Bold.ttf"
    ),
    font!(
        "DejaVu Sans Condensed",
        false,
        true,
        "DejaVuSansCondensed-Oblique.ttf"
    ),
    font!(
        "DejaVu Sans Condensed",
        true,
        true,
        "DejaVuSansCondensed-BoldOblique.ttf"
    ),
];

/// The bundled family that substitutes a requested family (D-06), matched
/// case-insensitively. Unknown families fall back to Carlito, the substitute
/// of the default diagram font (FR-VIS-011).
pub(crate) fn substitute(family: &str) -> &'static str {
    match family.trim().to_ascii_lowercase().as_str() {
        // Metric compatible.
        "segoe ui" | "selawik" => "Selawik",
        // Closest open design; advance widths within about 2 percent of Tahoma
        // (see docs/research/vis-calibration-notes.md).
        "tahoma" | "verdana" | "dejavu sans condensed" | "dejavu sans" => "DejaVu Sans Condensed",
        // Calibri is metric compatible with Carlito; everything else falls back
        // to the default diagram font substitute.
        _ => "Carlito",
    }
}

#[cfg(test)]
mod tests {
    use super::{BUNDLED_FONTS, substitute};

    #[test]
    fn every_bundled_font_parses() {
        for font in BUNDLED_FONTS {
            assert!(
                skrifa::raw::FontRef::from_index(font.data, 0).is_ok(),
                "{} does not parse",
                font.file
            );
        }
    }

    #[test]
    fn substitutes_follow_d06() {
        assert_eq!(substitute("Calibri"), "Carlito");
        assert_eq!(substitute("TAHOMA"), "DejaVu Sans Condensed");
        assert_eq!(substitute("Segoe UI"), "Selawik");
        assert_eq!(substitute("Unknown Font"), "Carlito");
    }
}
