//! The display list (D-05): a flat, ordered sequence of resolution
//! independent drawing primitives, serializable with serde so that the
//! canvas painter of the desktop application can replay it without
//! measuring text or making layout decisions.

use oa_geom::{Path, Point, Rect};
use oa_notation::{Color, Paint, Stroke};
use serde::{Deserialize, Serialize};

/// Version of the serialized display list format.
pub const DISPLAY_LIST_VERSION: u32 = 1;

/// The rendered diagram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayList {
    /// Format version, [`DISPLAY_LIST_VERSION`].
    pub version: u32,
    /// Width in pixels at 100 percent.
    pub width: f64,
    /// Height in pixels at 100 percent.
    pub height: f64,
    /// Background colour covering the whole image.
    pub background: Color,
    /// `false` in the Basic renderer: back ends draw without anti-aliasing
    /// (FR-VIS-002).
    pub antialias: bool,
    /// Drawing primitives, back to front.
    pub items: Vec<Item>,
    /// Glyph outlines referenced by glyph runs, in order of first use.
    pub glyphs: Vec<GlyphDef>,
}

/// One drawing primitive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "op")]
pub enum Item {
    /// Fill a path (non-zero winding).
    Fill {
        /// The area.
        path: Path,
        /// Solid colour or linear gradient.
        paint: Paint,
    },
    /// Stroke a path.
    Stroke {
        /// The outline.
        path: Path,
        /// Colour, width, dash pattern, cap and join.
        stroke: Stroke,
    },
    /// Positioned glyphs drawn as outlines.
    Glyphs(GlyphRun),
    /// A raster image scaled into `rect`.
    Image {
        /// Destination.
        rect: Rect,
        /// PNG data, base64 encoded.
        png_base64: String,
    },
    /// Intersect the clip with `path` until the matching `pop_clip`.
    PushClip {
        /// The clip area.
        path: Path,
    },
    /// Restore the clip.
    PopClip,
    /// Start a named group (an element or connector).
    BeginGroup {
        /// The scene id.
        id: String,
    },
    /// End the innermost group.
    EndGroup,
}

/// A run of glyphs in one face, size and colour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GlyphRun {
    /// Start of the baseline.
    pub origin: Point,
    /// Em size in pixels.
    pub size: f64,
    /// Fill colour.
    pub color: Color,
    /// The source text, for SVG text output and accessibility.
    pub text: String,
    /// The requested font family.
    pub family: String,
    /// Bold weight.
    pub bold: bool,
    /// Italic style.
    pub italic: bool,
    /// Total advance width.
    pub width: f64,
    /// Glyphs with positions relative to `origin`.
    pub glyphs: Vec<PlacedGlyph>,
}

/// A glyph of a run.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlacedGlyph {
    /// Index into [`DisplayList::glyphs`].
    pub glyph: u32,
    /// Horizontal offset from the run origin.
    pub x: f64,
    /// Vertical offset from the baseline (y down).
    pub y: f64,
}

/// A glyph outline shared by every run that uses it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GlyphDef {
    /// Face key (PostScript name plus synthesis flags).
    pub font: String,
    /// Glyph id in the face.
    pub id: u16,
    /// Outline in em units, y down, origin on the baseline.
    pub outline: Path,
}

impl DisplayList {
    /// Serializes the display list as compact JSON.
    ///
    /// # Errors
    ///
    /// Returns the JSON error if serialization fails.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Parses a display list from JSON.
    ///
    /// # Errors
    ///
    /// Returns the JSON error when the text is not a display list.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encodes bytes as standard base64 with padding.
pub fn base64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18u32, 12, 6, 0].iter().enumerate() {
            if i <= chunk.len() {
                out.push(char::from(BASE64[((n >> shift) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Decodes standard base64; `None` on invalid input.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let mut buf = 0u32;
    let mut bits = 0u32;
    for c in text.bytes().filter(|c| !c.is_ascii_whitespace()) {
        if c == b'=' {
            break;
        }
        let v = u32::try_from(BASE64.iter().position(|&b| b == c)?).ok()?;
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((buf >> bits) & 0xFF).ok()?);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{base64_decode, base64_encode};

    #[test]
    fn base64_known_values() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_decode("Zm9vYg==").unwrap(), b"foob");
        assert!(base64_decode("Zm9*").is_none());
    }

    proptest! {
        #[test]
        fn base64_round_trips(data in proptest::collection::vec(any::<u8>(), 0..64)) {
            prop_assert_eq!(base64_decode(&base64_encode(&data)).unwrap(), data);
        }
    }
}
