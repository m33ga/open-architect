//! Raster back end on `tiny-skia`, producing PNG files.
//!
//! Glyphs are filled from their outlines, so the output does not depend on
//! any platform text engine and is identical on every platform
//! (FR-VIS-003).

use oa_geom::{Affine, Path, PathEl};
use oa_notation::{Color, LineCap, LineJoin, Paint, Stroke};
use oa_text::{FontDb, TextStyle};

use crate::RenderError;
use crate::display_list::{DisplayList, GlyphRun, Item, base64_decode};

/// Largest image in bytes of RGB data (FR-VIS-306: 48 MB image memory
/// limit). Larger images are scaled down to fit.
pub const IMAGE_MEMORY_LIMIT: f64 = 48.0 * 1024.0 * 1024.0;

/// How the raster back end smooths text (FR-VIS-008).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextSmoothing {
    /// GDI ClearType sub-pixel smoothing on an RGB panel, as in Enterprise
    /// Architect's saved images. The default for exported images.
    #[default]
    ClearType,
    /// Grey-scale anti-aliasing, as the desktop canvas draws text.
    Grayscale,
}

/// Options of the raster back end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RasterOptions {
    /// Text smoothing. Ignored when the display list is drawn without
    /// anti-aliasing (Basic mode, FR-VIS-002).
    pub text: TextSmoothing,
}

impl RasterOptions {
    /// Grey-scale text, matching the desktop canvas painter.
    pub const GRAYSCALE: Self = Self {
        text: TextSmoothing::Grayscale,
    };
}

/// A rendered RGB image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Row-major RGB triples.
    pub data: Vec<u8>,
}

impl RgbImage {
    /// The colour of a pixel.
    pub fn pixel(&self, x: u32, y: u32) -> Color {
        let i = ((y as usize) * (self.width as usize) + (x as usize)) * 3;
        Color::rgb(self.data[i], self.data[i + 1], self.data[i + 2])
    }

    /// Encodes the image as a 24-bit RGB PNG without alpha (FR-VIS-308).
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::Encode`] when the encoder fails.
    pub fn to_png(&self) -> Result<Vec<u8>, RenderError> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, self.width, self.height);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder
                .write_header()
                .map_err(|e| RenderError::Encode(e.to_string()))?;
            writer
                .write_image_data(&self.data)
                .map_err(|e| RenderError::Encode(e.to_string()))?;
        }
        Ok(out)
    }
}

fn sk_color(c: Color) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(c.r, c.g, c.b, c.a)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "f32 precision suffices for pixels"
)]
fn sk_path(path: &Path, t: Affine) -> Option<tiny_skia::Path> {
    let mut b = tiny_skia::PathBuilder::new();
    let p = |q: oa_geom::Point| {
        let q = t.apply(q);
        (q.x as f32, q.y as f32)
    };
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(a) => {
                let (x, y) = p(a);
                b.move_to(x, y);
            }
            PathEl::LineTo(a) => {
                let (x, y) = p(a);
                b.line_to(x, y);
            }
            PathEl::QuadTo(c, a) => {
                let ((cx, cy), (x, y)) = (p(c), p(a));
                b.quad_to(cx, cy, x, y);
            }
            PathEl::CubicTo(c1, c2, a) => {
                let ((x1, y1), (x2, y2), (x, y)) = (p(c1), p(c2), p(a));
                b.cubic_to(x1, y1, x2, y2, x, y);
            }
            PathEl::Close => b.close(),
        }
    }
    b.finish()
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "f32 precision suffices for pixels"
)]
fn sk_paint(paint: &Paint, t: Affine, antialias: bool) -> tiny_skia::Paint<'static> {
    let shader = match paint {
        Paint::Solid(c) => tiny_skia::Shader::SolidColor(sk_color(*c)),
        Paint::LinearGradient { start, end, stops } => {
            let (s, e) = (t.apply(*start), t.apply(*end));
            let stops = stops
                .iter()
                .map(|st| tiny_skia::GradientStop::new(st.offset as f32, sk_color(st.color)))
                .collect();
            tiny_skia::LinearGradient::new(
                tiny_skia::Point::from_xy(s.x as f32, s.y as f32),
                tiny_skia::Point::from_xy(e.x as f32, e.y as f32),
                stops,
                tiny_skia::SpreadMode::Pad,
                tiny_skia::Transform::identity(),
            )
            .unwrap_or_else(|| tiny_skia::Shader::SolidColor(sk_color(paint.base_color())))
        }
    };
    tiny_skia::Paint {
        shader,
        anti_alias: antialias,
        ..tiny_skia::Paint::default()
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "f32 precision suffices for pixels"
)]
fn sk_stroke(s: &Stroke, scale: f64) -> tiny_skia::Stroke {
    let mut out = tiny_skia::Stroke {
        width: (s.width * scale) as f32,
        line_cap: match s.cap {
            LineCap::Butt => tiny_skia::LineCap::Butt,
            LineCap::Round => tiny_skia::LineCap::Round,
            LineCap::Square => tiny_skia::LineCap::Square,
        },
        line_join: match s.join {
            LineJoin::Miter => tiny_skia::LineJoin::Miter,
            LineJoin::Round => tiny_skia::LineJoin::Round,
            LineJoin::Bevel => tiny_skia::LineJoin::Bevel,
        },
        ..tiny_skia::Stroke::default()
    };
    if !s.dash.is_empty() {
        let dash = s.dash.iter().map(|d| (d * scale) as f32).collect();
        out.dash = tiny_skia::StrokeDash::new(dash, 0.0);
    }
    out
}

/// Rasterizes a display list at `scale` (1.0 is 100 percent) with
/// grey-scale text, the way the desktop canvas paints it. Images that would
/// exceed [`IMAGE_MEMORY_LIMIT`] are scaled down (FR-VIS-306).
///
/// # Errors
///
/// Fails when the image would be empty.
pub fn rasterize(list: &DisplayList, scale: f64) -> Result<RgbImage, RenderError> {
    rasterize_with(list, scale, &RasterOptions::GRAYSCALE)
}

/// Rasterizes a display list at `scale` with the given options; see
/// [`rasterize`]. Text is drawn from its unhinted outlines; see
/// [`rasterize_hinted`].
///
/// # Errors
///
/// Fails when the image would be empty.
pub fn rasterize_with(
    list: &DisplayList,
    scale: f64,
    options: &RasterOptions,
) -> Result<RgbImage, RenderError> {
    rasterize_inner(list, scale, *options, None)
}

/// Rasterizes a display list at `scale` with the given options, drawing
/// ClearType text from outlines that `fonts` hints for each text size in
/// whole image pixels, as GDI does (FR-VIS-008). The fonts must be the ones
/// the display list was laid out with ([`crate::Renderer::fonts`]); a run
/// whose font `fonts` resolves differently keeps its unhinted outlines.
///
/// # Errors
///
/// Fails when the image would be empty.
pub fn rasterize_hinted(
    list: &DisplayList,
    scale: f64,
    options: &RasterOptions,
    fonts: &FontDb,
) -> Result<RgbImage, RenderError> {
    rasterize_inner(list, scale, *options, Some(fonts))
}

#[expect(
    clippy::too_many_lines,
    reason = "one dispatch over the primitive kinds"
)]
fn rasterize_inner(
    list: &DisplayList,
    scale: f64,
    options: RasterOptions,
    fonts: Option<&FontDb>,
) -> Result<RgbImage, RenderError> {
    let mut scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let bytes = list.width * list.height * scale * scale * 3.0;
    if bytes > IMAGE_MEMORY_LIMIT {
        scale *= (IMAGE_MEMORY_LIMIT / bytes).sqrt();
    }
    let (w, h) = ((list.width * scale).ceil(), (list.height * scale).ceil());
    let size_error = || RenderError::ImageSize {
        width: w,
        height: h,
    };
    if !(1.0..=65_535.0).contains(&w) || !(1.0..=65_535.0).contains(&h) {
        return Err(size_error());
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked to be within 1..=65535"
    )]
    let (wi, hi) = (w as u32, h as u32);
    let mut pixmap = tiny_skia::Pixmap::new(wi, hi).ok_or_else(size_error)?;
    pixmap.fill(sk_color(Color {
        a: 255,
        ..list.background
    }));
    let t = Affine::scale(scale, scale);
    let aa = list.antialias;
    let mut clips: Vec<tiny_skia::Mask> = Vec::new();
    let id = tiny_skia::Transform::identity();
    for item in &list.items {
        let mask = clips.last();
        match item {
            Item::Fill { path, paint } => {
                if let Some(p) = sk_path(path, t) {
                    pixmap.fill_path(
                        &p,
                        &sk_paint(paint, t, aa),
                        tiny_skia::FillRule::Winding,
                        id,
                        mask,
                    );
                }
            }
            Item::Stroke { path, stroke } => {
                if let Some(p) = sk_path(path, t) {
                    let paint = sk_paint(&Paint::Solid(stroke.color), t, aa);
                    pixmap.stroke_path(&p, &paint, &sk_stroke(stroke, scale), id, mask);
                }
            }
            Item::Glyphs(run) => {
                if aa && options.text == TextSmoothing::ClearType {
                    let paths = cleartype_paths(list, run, scale, fonts);
                    crate::lcd::fill_text(&mut pixmap, &paths, run.color, mask);
                } else {
                    let paths: Vec<tiny_skia::Path> = run
                        .glyphs
                        .iter()
                        .filter_map(|g| {
                            let def = list.glyphs.get(g.glyph as usize)?;
                            let gt = Affine::scale(run.size, run.size)
                                .then(Affine::translate(run.origin.x + g.x, run.origin.y + g.y))
                                .then(t);
                            sk_path(&def.outline, gt)
                        })
                        .collect();
                    let paint = sk_paint(&Paint::Solid(run.color), t, aa);
                    for p in &paths {
                        pixmap.fill_path(p, &paint, tiny_skia::FillRule::Winding, id, mask);
                    }
                }
            }
            Item::Image { rect, png_base64 } => {
                if let Some(img) = decode_png(png_base64) {
                    let it = Affine::scale(
                        rect.width() / f64::from(img.width()),
                        rect.height() / f64::from(img.height()),
                    )
                    .then(Affine::translate(rect.left(), rect.top()))
                    .then(t);
                    let [a, b, c, d, e, f] = it.0;
                    #[expect(clippy::cast_possible_truncation, reason = "pixel precision")]
                    let tt = tiny_skia::Transform::from_row(
                        a as f32, b as f32, c as f32, d as f32, e as f32, f as f32,
                    );
                    let paint = tiny_skia::PixmapPaint {
                        quality: tiny_skia::FilterQuality::Bicubic,
                        ..tiny_skia::PixmapPaint::default()
                    };
                    pixmap.draw_pixmap(0, 0, img.as_ref(), &paint, tt, mask);
                }
            }
            Item::PushClip { path } => {
                let next = sk_path(path, t).and_then(|p| {
                    if let Some(current) = clips.last() {
                        let mut m = current.clone();
                        m.intersect_path(&p, tiny_skia::FillRule::Winding, aa, id);
                        Some(m)
                    } else {
                        let mut m = tiny_skia::Mask::new(wi, hi)?;
                        m.fill_path(&p, tiny_skia::FillRule::Winding, aa, id);
                        Some(m)
                    }
                });
                // An empty clip path clips everything.
                clips.push(
                    next.or_else(|| tiny_skia::Mask::new(wi, hi))
                        .ok_or_else(size_error)?,
                );
            }
            Item::PopClip => {
                clips.pop();
            }
            Item::BeginGroup { .. } | Item::EndGroup => {}
        }
    }
    let mut data = Vec::with_capacity((wi as usize) * (hi as usize) * 3);
    for px in pixmap.pixels() {
        let c = px.demultiply();
        data.extend_from_slice(&[c.red(), c.green(), c.blue()]);
    }
    Ok(RgbImage {
        width: wi,
        height: hi,
        data,
    })
}

/// Renders a display list to PNG bytes with grey-scale text; see
/// [`rasterize`].
///
/// # Errors
///
/// Fails when the image would be empty or encoding fails.
pub fn to_png(list: &DisplayList, scale: f64) -> Result<Vec<u8>, RenderError> {
    rasterize(list, scale)?.to_png()
}

/// Renders a display list to PNG bytes with the given options.
///
/// # Errors
///
/// Fails when the image would be empty or encoding fails.
pub fn to_png_with(
    list: &DisplayList,
    scale: f64,
    options: &RasterOptions,
) -> Result<Vec<u8>, RenderError> {
    rasterize_with(list, scale, options)?.to_png()
}

/// Renders a display list to PNG bytes with the given options and hinted
/// ClearType text; see [`rasterize_hinted`].
///
/// # Errors
///
/// Fails when the image would be empty or encoding fails.
pub fn to_png_hinted(
    list: &DisplayList,
    scale: f64,
    options: &RasterOptions,
    fonts: &FontDb,
) -> Result<Vec<u8>, RenderError> {
    rasterize_hinted(list, scale, options, fonts)?.to_png()
}

/// The glyph outlines of a text run in image pixels for ClearType text. GDI
/// draws text from a whole pixel origin at whole pixel glyph positions, so
/// both are rounded; at a whole pixel size and with `fonts` given, each
/// glyph is hinted for that size.
fn cleartype_paths(
    list: &DisplayList,
    run: &GlyphRun,
    scale: f64,
    fonts: Option<&FontDb>,
) -> Vec<tiny_skia::Path> {
    let size = run.size * scale;
    let ppem = (size - size.round()).abs() < 1e-6 && size >= 1.0 && size <= f64::from(u16::MAX);
    let font = fonts.filter(|_| ppem).map(|db| {
        db.font(&TextStyle {
            family: run.family.clone(),
            bold: run.bold,
            italic: run.italic,
            ..TextStyle::default()
        })
    });
    let key = font.as_ref().map(|f| f.key());
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked to be a whole number within u16"
    )]
    let px = size.round() as u16;
    let (ox, oy) = (
        (run.origin.x * scale).round(),
        (run.origin.y * scale).round(),
    );
    run.glyphs
        .iter()
        .filter_map(|g| {
            let def = list.glyphs.get(g.glyph as usize)?;
            let at = Affine::translate(ox + (g.x * scale).round(), oy + (g.y * scale).round());
            match (&font, &key) {
                (Some(font), Some(key)) if *key == def.font => {
                    let hinted = font.hinted_outline(def.id, px);
                    sk_path(&hinted, Affine::scale(size.round(), size.round()).then(at))
                }
                _ => sk_path(&def.outline, Affine::scale(size, size).then(at)),
            }
        })
        .collect()
}

fn decode_png(data: &str) -> Option<tiny_skia::Pixmap> {
    let bytes = base64_decode(data)?;
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(info.width, info.height)?;
    let channels = info.color_type.samples();
    for (dst, src) in pixmap.pixels_mut().iter_mut().zip(buf.chunks(channels)) {
        let (r, g, b, a) = match channels {
            1 => (src[0], src[0], src[0], 255),
            2 => (src[0], src[0], src[0], src[1]),
            3 => (src[0], src[1], src[2], 255),
            _ => (src[0], src[1], src[2], src[3]),
        };
        *dst = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
    }
    Some(pixmap)
}
