//! Font database and face resolution (D-06).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use oa_geom::{Affine, Path, Point};
use skrifa::raw::types::NameId;
use skrifa::raw::{FontRef, TableProvider};
use skrifa::{DrawMemory, PathSink};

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
    /// Device advance widths of the `hdmx` table by pixel size: the hinted
    /// whole-pixel advances GDI lays text out with.
    device_widths: Vec<(u8, Vec<u8>)>,
    outlines: Mutex<HashMap<u16, Path>>,
    /// Hinted outlines by pixel size and glyph, in em units.
    hinted: Mutex<HashMap<(u16, u16), Path>>,
    /// Hinting scalers by pixel size.
    hinters: Mutex<HashMap<u16, skrifa::ScalerFont>>,
    model: ModelFont,
    scaler: skrifa::ScalerFont,
}

/// The parsed font shared by the shaper and the outline scaler.
#[derive(Clone)]
struct ModelFont(harfrust::Font);

impl std::fmt::Debug for ModelFont {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ModelFont")
    }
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
        let face = FontRef::from_index(bytes, index).ok()?;
        let name = |id: NameId| {
            let table = face.name().ok()?;
            table
                .name_record()
                .iter()
                .filter(|r| r.name_id() == id && r.is_unicode())
                .find_map(|r| {
                    r.string(table.string_data())
                        .ok()
                        .map(|s| s.chars().collect::<String>())
                })
        };
        let family = name(NameId::TYPOGRAPHIC_FAMILY_NAME)
            .or_else(|| name(NameId::FAMILY_NAME))
            .unwrap_or_default();
        let postscript_name =
            name(NameId::POSTSCRIPT_NAME).unwrap_or_else(|| family.replace(' ', ""));
        let units_per_em = f64::from(face.head().ok()?.units_per_em());
        let (win_ascent, win_descent) = if let Ok(os2) = face.os2() {
            (
                f64::from(os2.us_win_ascent()),
                f64::from(os2.us_win_descent()),
            )
        } else {
            let hhea = face.hhea().ok()?;
            (
                f64::from(hhea.ascender().to_i16()),
                -f64::from(hhea.descender().to_i16()),
            )
        };
        let (underline_position, underline_thickness) =
            face.post()
                .map_or((-units_per_em * 0.1, units_per_em * 0.05), |post| {
                    (
                        f64::from(post.underline_position().to_i16()),
                        f64::from(post.underline_thickness().to_i16()),
                    )
                });
        let device_widths = match face.hdmx() {
            Ok(hdmx) => hdmx
                .records()
                .iter()
                .filter_map(Result::ok)
                .map(|r| (r.pixel_size(), r.widths().to_vec()))
                .collect(),
            Err(_) => Vec::new(),
        };
        let blob: harfrust::font::Blob = match &data {
            FontData::Static(b) => (*b).into(),
            FontData::Owned(b) => {
                let shared: Arc<dyn AsRef<[u8]> + Send + Sync> = b.clone();
                shared.into()
            }
        };
        let model = harfrust::Font::new(blob, index)?;
        let scaler = skrifa::ScalerFont::unhinted(model.clone(), None);
        Some(Self {
            data,
            index,
            model: ModelFont(model),
            scaler,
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
            device_widths,
            outlines: Mutex::new(HashMap::new()),
            hinted: Mutex::new(HashMap::new()),
            hinters: Mutex::new(HashMap::new()),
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

    /// The font as the shaper and scaler see it.
    pub(crate) fn model(&self) -> &harfrust::Font {
        &self.model.0
    }

    /// The device advance width of `glyph` at the whole pixel em size
    /// `ppem` from the font's `hdmx` table, when the font has one for that
    /// size. GDI lays text out with these hinted widths, also under
    /// `ClearType` ("compatible widths").
    pub fn device_advance(&self, glyph: u16, ppem: f64) -> Option<f64> {
        let (_, widths) = self
            .device_widths
            .iter()
            .find(|(size, _)| (f64::from(*size) - ppem).abs() < 1e-9)?;
        widths.get(usize::from(glyph)).map(|&w| f64::from(w))
    }

    /// The glyph mapped to a character, if any.
    pub fn glyph_for(&self, c: char) -> Option<u16> {
        let gid = self.model().charmap().map_unicode(u32::from(c))?;
        u16::try_from(gid.to_u32()).ok()
    }

    /// Line metrics at the em size `size_px`: the line pitch is the
    /// Windows ascent plus descent rounded to whole pixels, plus one pixel
    /// of line spacing, with the baseline at the rounded ascent. Measured
    /// pitches: Tahoma at 10 px 12 + 1 = 13 px
    /// (`exampleofaclassdiagram.png`), Calibri at 13 px 16 + 1 = 17 px
    /// (`compartmented-element.png`) and at 15 px 18 + 1 = 19 px
    /// (FR-VIS-138). Calibri 9 pt at 100 percent (12 px) gives 16 px.
    pub fn line_metrics(&self, size_px: f64) -> LineMetrics {
        let scale = size_px / self.units_per_em;
        let ascent = (self.win_ascent * scale).round();
        let height = ((self.win_ascent + self.win_descent) * scale).round() + 1.0;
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
        if let Some(outline) = self.scaler.outline(skrifa::GlyphId::new(u32::from(glyph))) {
            // A glyph that fails to draw is left empty rather than partial.
            if outline.draw(DrawMemory::Scratch, &mut builder).is_err() {
                builder.path = Path::new();
            }
        }
        let mut path = builder.path;
        if self.synthetic_italic {
            path = path.transform(Affine::skew_x(-SYNTHETIC_ITALIC_SKEW));
        }
        cache.insert(glyph, path.clone());
        path
    }

    /// The outline of glyph `glyph` hinted for a pixel size of `ppem` by
    /// the font's own instructions, as GDI ClearType text runs them: for a
    /// sub-pixel target without vertical supersampling, so that heights and
    /// horizontal stems fall on whole pixels (FR-VIS-008). In em units like
    /// [`Font::glyph_outline`]: drawn `ppem` pixels tall from a whole pixel
    /// origin it lands on the grid it was hinted for.
    pub fn hinted_outline(&self, glyph: u16, ppem: u16) -> Path {
        let mut cache = self.hinted.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(path) = cache.get(&(ppem, glyph)) {
            return path.clone();
        }
        let mut hinters = self.hinters.lock().unwrap_or_else(PoisonError::into_inner);
        let scaler = hinters.entry(ppem).or_insert_with(|| {
            skrifa::ScalerFont::hinted(
                self.model.0.clone(),
                f32::from(ppem),
                skrifa::HintOptions::interpreter()
                    .with_target(skrifa::RasterTarget::Lcd)
                    .with_symmetric_rendering(false),
            )
        });
        let mut builder = OutlineBuilder {
            path: Path::new(),
            scale: 1.0 / f64::from(ppem),
        };
        // A glyph that fails to draw is left empty rather than partial.
        if let Some(outline) = scaler.outline(skrifa::GlyphId::new(u32::from(glyph)))
            && outline.draw(DrawMemory::Scratch, &mut builder).is_err()
        {
            builder.path = Path::new();
        }
        let mut path = builder.path;
        if self.synthetic_italic {
            path = path.transform(Affine::skew_x(-SYNTHETIC_ITALIC_SKEW));
        }
        cache.insert((ppem, glyph), path.clone());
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

impl PathSink for OutlineBuilder {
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
    /// otherwise the bundled substitute.
    ///
    /// # Panics
    ///
    /// Only if the compiled-in Carlito font could not be parsed, which the
    /// tests rule out.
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
            .map(Arc::new)
            // The bundled Carlito face is compiled in and checked by the
            // tests, so this fallback always exists.
            .expect("the bundled Carlito font parses");
        cache.insert(key, Arc::clone(&font));
        font
    }

    /// Line metrics for a style.
    pub fn line_metrics(&self, style: &TextStyle) -> LineMetrics {
        self.font(style).line_metrics(style.em_px())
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
    fn fr_vis_138_line_pitch_follows_the_measured_rule() {
        // Calibri at 13 px gives the 17 px pitch of compartmented-element.png,
        // at 15 px (125 percent) the 19 px of FR-VIS-138; 9 pt at 100
        // percent is 16 px.
        let db = FontDb::bundled();
        let m = db.line_metrics(&TextStyle::new("Calibri", 9.0));
        assert!((m.height - 16.0).abs() < f64::EPSILON, "{m:?}");
        let font = db.font(&TextStyle::new("Calibri", 9.0));
        assert!((font.line_metrics(13.0).height - 17.0).abs() < f64::EPSILON);
        assert!((font.line_metrics(15.0).height - 19.0).abs() < f64::EPSILON);
        assert!((m.ascent + m.descent - m.height).abs() < f64::EPSILON);
    }

    #[test]
    fn glyph_outline_is_in_em_units() {
        let db = FontDb::bundled();
        let font = db.font(&TextStyle::default());
        let gid = font.glyph_for('H').unwrap();
        let bounds = font.glyph_outline(gid).bounds().unwrap();
        // Cap height of Carlito is about 0.63 em, above the baseline.
        assert!(bounds.top() < -0.5 && bounds.top() > -0.8, "{bounds:?}");
        assert!(bounds.bottom().abs() < 0.01);
        let space = font.glyph_for(' ').unwrap();
        assert!(font.glyph_outline(space).is_empty());
    }

    #[test]
    fn fr_vis_008_hinted_outlines_put_heights_on_whole_pixels() {
        let db = FontDb::bundled();
        let font = db.font(&TextStyle::default());
        let gid = font.glyph_for('H').unwrap();
        for ppem in [11u16, 14, 15, 20] {
            let px = f64::from(ppem);
            let hinted = font.hinted_outline(gid, ppem).bounds().unwrap();
            let top = hinted.top() * px;
            assert!(
                (top - top.round()).abs() < 1e-6,
                "cap height {top} at {ppem}"
            );
            assert!((hinted.bottom() * px).abs() < 1e-6, "baseline at {ppem}");
            // Still the same glyph: within a pixel of the outline.
            let plain = font.glyph_outline(gid).bounds().unwrap();
            assert!((plain.top() * px - top).abs() < 1.0);
        }
        let space = font.glyph_for(' ').unwrap();
        assert!(font.hinted_outline(space, 11).is_empty());
    }
}
