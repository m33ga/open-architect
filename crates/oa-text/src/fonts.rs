//! Font database and face resolution (D-06).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use oa_geom::{Affine, Path, Point};

use crate::TextStyle;
use crate::bundled::{BUNDLED_FONTS, substitute};

/// Horizontal skew of a synthesized italic, as the tangent of the slant.
const SYNTHETIC_ITALIC_SKEW: f64 = 0.2;

/// Where a resolved face came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontSource {
    /// A font installed on the machine (the original font, D-06 step 1).
    Installed,
    /// A font bundled with Open Architect (D-06 step 2).
    Bundled,
}

#[derive(Debug)]
enum FontData {
    Static(&'static [u8]),
    Owned(Arc<Vec<u8>>),
}

/// Vertical metrics of one line of text, in pixels, following GDI rounding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineMetrics {
    /// Distance from the top of the line box to the baseline.
    pub ascent: f64,
    /// Distance from the baseline to the bottom of the line box.
    pub descent: f64,
    /// Line pitch (ascent plus descent).
    pub height: f64,
    /// Underline offset below the baseline.
    pub underline_offset: f64,
    /// Underline thickness.
    pub underline_thickness: f64,
}

/// A resolved font face.
#[derive(Debug)]
pub struct Font {
    data: FontData,
    index: u32,
    family: String,
    postscript_name: String,
    source: FontSource,
    synthetic_italic: bool,
    synthetic_bold: bool,
    units_per_em: f64,
    win_ascent: f64,
    win_descent: f64,
    underline_position: f64,
    underline_thickness: f64,
    outlines: Mutex<HashMap<u16, Path>>,
}

impl Font {
    fn new(
        data: FontData,
        index: u32,
        source: FontSource,
        synthetic_italic: bool,
        synthetic_bold: bool,
    ) -> Option<Self> {
        let bytes = match &data {
            FontData::Static(b) => *b,
            FontData::Owned(b) => b.as_slice(),
        };
        let face = ttf_parser::Face::parse(bytes, index).ok()?;
        let name = |id: u16| {
            face.names()
                .into_iter()
                .filter(|n| n.name_id == id && n.is_unicode())
                .find_map(|n| n.to_string())
        };
        let family = name(ttf_parser::name_id::TYPOGRAPHIC_FAMILY)
            .or_else(|| name(ttf_parser::name_id::FAMILY))
            .unwrap_or_default();
        let postscript_name =
            name(ttf_parser::name_id::POST_SCRIPT_NAME).unwrap_or_else(|| family.replace(' ', ""));
        let units_per_em = f64::from(face.units_per_em());
        let (win_ascent, win_descent) = face.tables().os2.map_or_else(
            || (f64::from(face.ascender()), -f64::from(face.descender())),
            |os2| {
                (
                    f64::from(os2.windows_ascender()),
                    f64::from(os2.windows_descender()).abs(),
                )
            },
        );
        let (underline_position, underline_thickness) = face
            .underline_metrics()
            .map_or((-units_per_em * 0.1, units_per_em * 0.05), |m| {
                (f64::from(m.position), f64::from(m.thickness))
            });
        Some(Self {
            data,
            index,
            family,
            postscript_name,
            source,
            synthetic_italic,
            synthetic_bold,
            units_per_em,
            win_ascent,
            win_descent,
            underline_position,
            underline_thickness,
            outlines: Mutex::new(HashMap::new()),
        })
    }

    /// The raw font file.
    pub fn bytes(&self) -> &[u8] {
        match &self.data {
            FontData::Static(b) => b,
            FontData::Owned(b) => b.as_slice(),
        }
    }

    /// Index of the face within a font collection.
    pub fn index(&self) -> u32 {
        self.index
    }

    /// The family name stored in the font.
    pub fn family(&self) -> &str {
        &self.family
    }

    /// The PostScript name stored in the font.
    pub fn postscript_name(&self) -> &str {
        &self.postscript_name
    }

    /// Where the face came from.
    pub fn source(&self) -> FontSource {
        self.source
    }

    /// `true` when italic is synthesized by slanting an upright face.
    pub fn synthetic_italic(&self) -> bool {
        self.synthetic_italic
    }

    /// `true` when bold was requested but no bold face exists.
    pub fn synthetic_bold(&self) -> bool {
        self.synthetic_bold
    }

    /// A stable key naming this face and its synthesis, used to share glyph
    /// outlines in a display list.
    pub fn key(&self) -> String {
        let mut key = self.postscript_name.clone();
        if self.synthetic_bold {
            key.push_str("+bold");
        }
        if self.synthetic_italic {
            key.push_str("+italic");
        }
        key
    }

    /// Font design units per em.
    pub fn units_per_em(&self) -> f64 {
        self.units_per_em
    }

    pub(crate) fn face(&self) -> Option<ttf_parser::Face<'_>> {
        ttf_parser::Face::parse(self.bytes(), self.index).ok()
    }

    /// Line metrics at the em size `size_px`, rounded like GDI: the line
    /// height is the Windows ascent plus descent rounded up to whole pixels.
    pub fn line_metrics(&self, size_px: f64) -> LineMetrics {
        let scale = size_px / self.units_per_em;
        let height = ((self.win_ascent + self.win_descent) * scale - 1e-6).ceil();
        let ascent = (self.win_ascent * scale).round();
        LineMetrics {
            ascent,
            descent: height - ascent,
            height,
            underline_offset: (-self.underline_position * scale).round().max(1.0),
            underline_thickness: (self.underline_thickness * scale).round().max(1.0),
        }
    }

    /// The outline of glyph `glyph` in em units (1.0 is one em) with the y
    /// axis pointing down and the origin on the baseline. Synthetic italic is
    /// applied as a slant. Glyphs without an outline (space) give an empty
    /// path.
    pub fn glyph_outline(&self, glyph: u16) -> Path {
        let mut cache = self.outlines.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(path) = cache.get(&glyph) {
            return path.clone();
        }
        let mut builder = OutlineBuilder {
            path: Path::new(),
            scale: 1.0 / self.units_per_em,
        };
        if let Some(face) = self.face() {
            face.outline_glyph(ttf_parser::GlyphId(glyph), &mut builder);
        }
        let mut path = builder.path;
        if self.synthetic_italic {
            path = path.transform(Affine::skew_x(-SYNTHETIC_ITALIC_SKEW));
        }
        cache.insert(glyph, path.clone());
        path
    }
}

struct OutlineBuilder {
    path: Path,
    scale: f64,
}

impl OutlineBuilder {
    fn pt(&self, x: f32, y: f32) -> Point {
        Point::new(f64::from(x) * self.scale, -f64::from(y) * self.scale)
    }
}

impl ttf_parser::OutlineBuilder for OutlineBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = self.pt(x, y);
        self.path.move_to(p);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.pt(x, y);
        self.path.line_to(p);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (c, p) = (self.pt(x1, y1), self.pt(x, y));
        self.path.quad_to(c, p);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (c1, c2, p) = (self.pt(x1, y1), self.pt(x2, y2), self.pt(x, y));
        self.path.cubic_to(c1, c2, p);
    }

    fn close(&mut self) {
        self.path.close();
    }
}

type CacheKey = (String, bool, bool);

/// The font database: installed fonts (optional) and the bundled set.
#[derive(Debug)]
pub struct FontDb {
    installed: Option<fontdb::Database>,
    cache: Mutex<HashMap<CacheKey, Arc<Font>>>,
}

impl FontDb {
    /// A database that only knows the bundled fonts. Output does not depend on
    /// the machine; tests and golden files use it.
    pub fn bundled() -> Self {
        Self {
            installed: None,
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// A database that prefers fonts installed on the machine and falls back
    /// to the bundled set (D-06).
    pub fn with_installed_fonts() -> Self {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        Self {
            installed: Some(db),
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// Resolves the face for a style: the installed family when present,
    /// otherwise the bundled substitute. Never fails.
    pub fn font(&self, style: &TextStyle) -> Arc<Font> {
        let key = (style.family.to_ascii_lowercase(), style.bold, style.italic);
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(font) = cache.get(&key) {
            return Arc::clone(font);
        }
        let font = self
            .installed_font(style)
            .or_else(|| bundled_font(&style.family, style.bold, style.italic))
            .or_else(|| bundled_font("Carlito", false, false))
            .map_or_else(|| Arc::new(empty_font()), Arc::new);
        cache.insert(key, Arc::clone(&font));
        font
    }

    /// Line metrics for a style.
    pub fn line_metrics(&self, style: &TextStyle) -> LineMetrics {
        self.font(style).line_metrics(style.size_px())
    }

    fn installed_font(&self, style: &TextStyle) -> Option<Font> {
        let db = self.installed.as_ref()?;
        let query = fontdb::Query {
            families: &[fontdb::Family::Name(&style.family)],
            weight: if style.bold {
                fontdb::Weight::BOLD
            } else {
                fontdb::Weight::NORMAL
            },
            stretch: fontdb::Stretch::Normal,
            style: if style.italic {
                fontdb::Style::Italic
            } else {
                fontdb::Style::Normal
            },
        };
        let id = db.query(&query)?;
        let info = db.face(id)?;
        if !info
            .families
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case(&style.family))
        {
            return None;
        }
        let synthetic_italic = style.italic && info.style == fontdb::Style::Normal;
        let synthetic_bold = style.bold && info.weight.0 < 600;
        let (data, index) =
            db.with_face_data(id, |data, index| (Arc::new(data.to_vec()), index))?;
        Font::new(
            FontData::Owned(data),
            index,
            FontSource::Installed,
            synthetic_italic,
            synthetic_bold,
        )
    }
}

fn bundled_font(family: &str, bold: bool, italic: bool) -> Option<Font> {
    let family = substitute(family);
    let candidates: Vec<_> = BUNDLED_FONTS
        .iter()
        .filter(|f| f.family == family)
        .collect();
    let exact = candidates
        .iter()
        .find(|f| f.bold == bold && f.italic == italic);
    let (chosen, synth_italic, synth_bold) = if let Some(f) = exact {
        (*f, false, false)
    } else if let Some(f) = candidates.iter().find(|f| f.bold == bold && !f.italic) {
        (*f, italic, false)
    } else {
        let f = candidates.iter().find(|f| !f.bold && !f.italic)?;
        (*f, italic, bold)
    };
    Font::new(
        FontData::Static(chosen.data),
        0,
        FontSource::Bundled,
        synth_italic,
        synth_bold,
    )
}

/// A placeholder used only if the bundled data were unreadable, which the
/// tests rule out; it measures every string as empty.
fn empty_font() -> Font {
    Font {
        data: FontData::Static(&[]),
        index: 0,
        family: String::new(),
        postscript_name: String::from("empty"),
        source: FontSource::Bundled,
        synthetic_italic: false,
        synthetic_bold: false,
        units_per_em: 1000.0,
        win_ascent: 800.0,
        win_descent: 200.0,
        underline_position: -100.0,
        underline_thickness: 50.0,
        outlines: Mutex::new(HashMap::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::{FontDb, FontSource};
    use crate::TextStyle;

    #[test]
    fn bundled_database_substitutes_calibri_with_carlito() {
        let db = FontDb::bundled();
        let font = db.font(&TextStyle::new("Calibri", 9.0));
        assert_eq!(font.family(), "Carlito");
        assert_eq!(font.source(), FontSource::Bundled);
        let bold = db.font(&TextStyle::new("Calibri", 9.0).with_bold(true));
        assert_eq!(bold.postscript_name(), "Carlito-Bold");
    }

    #[test]
    fn missing_italic_is_synthesized() {
        let db = FontDb::bundled();
        let font = db.font(&TextStyle::new("Segoe UI", 9.0).with_italic(true));
        assert_eq!(font.family(), "Selawik");
        assert!(font.synthetic_italic());
        assert!(font.key().ends_with("+italic"));
    }

    #[test]
    fn calibri_nine_point_line_pitch_is_fifteen_pixels() {
        // FR-VIS-138: about 15 px pitch at 9 pt Calibri, 100 percent.
        let m = FontDb::bundled().line_metrics(&TextStyle::new("Calibri", 9.0));
        assert!((m.height - 15.0).abs() < f64::EPSILON, "{m:?}");
        assert!((m.ascent + m.descent - m.height).abs() < f64::EPSILON);
    }

    #[test]
    fn glyph_outline_is_in_em_units() {
        let db = FontDb::bundled();
        let font = db.font(&TextStyle::default());
        let face = font.face().unwrap();
        let gid = face.glyph_index('H').unwrap();
        let bounds = font.glyph_outline(gid.0).bounds().unwrap();
        // Cap height of Carlito is about 0.63 em, above the baseline.
        assert!(bounds.top() < -0.5 && bounds.top() > -0.8, "{bounds:?}");
        assert!(bounds.bottom().abs() < 0.01);
        let space = face.glyph_index(' ').unwrap();
        assert!(font.glyph_outline(space.0).is_empty());
    }
}
