//! RGB images for the comparison: reading and writing PNG files, and the
//! few operations the harness needs (crop, side by side, compositing).

use std::path::Path;

use anyhow::{Context, Result, bail};

/// An 8-bit RGB image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Image {
    /// Width in pixels.
    pub(crate) width: usize,
    /// Height in pixels.
    pub(crate) height: usize,
    /// Pixels, row by row.
    pub(crate) pixels: Vec<[u8; 3]>,
}

impl Image {
    /// An image of one colour.
    pub(crate) fn filled(width: usize, height: usize, colour: [u8; 3]) -> Self {
        Self {
            width,
            height,
            pixels: vec![colour; width * height],
        }
    }

    /// The pixel at `x`, `y`.
    pub(crate) fn at(&self, x: usize, y: usize) -> [u8; 3] {
        self.pixels[y * self.width + x]
    }

    /// Sets the pixel at `x`, `y`.
    pub(crate) fn set(&mut self, x: usize, y: usize, colour: [u8; 3]) {
        self.pixels[y * self.width + x] = colour;
    }

    /// Reads a PNG file of any colour type; transparency is composited
    /// over white.
    pub(crate) fn read(path: &Path) -> Result<Self> {
        let file =
            std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder
            .read_info()
            .with_context(|| format!("reading {}", path.display()))?;
        let mut buffer = vec![0; reader.output_buffer_size().unwrap_or(0)];
        let info = reader
            .next_frame(&mut buffer)
            .with_context(|| format!("decoding {}", path.display()))?;
        let channels = info.color_type.samples();
        let (width, height) = (info.width as usize, info.height as usize);
        let line = info.line_size;
        let mut pixels = Vec::with_capacity(width * height);
        for y in 0..height {
            let row = &buffer[y * line..y * line + width * channels];
            for px in row.chunks_exact(channels) {
                pixels.push(match channels {
                    1 => [px[0]; 3],
                    2 => [over_white(px[0], px[1]); 3],
                    3 => [px[0], px[1], px[2]],
                    4 => [
                        over_white(px[0], px[3]),
                        over_white(px[1], px[3]),
                        over_white(px[2], px[3]),
                    ],
                    _ => bail!("{} has {channels} channels", path.display()),
                });
            }
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Writes the image as an RGB PNG file.
    pub(crate) fn write(&self, path: &Path) -> Result<()> {
        let file =
            std::fs::File::create(path).with_context(|| format!("creating {}", path.display()))?;
        let mut encoder = png::Encoder::new(
            std::io::BufWriter::new(file),
            u32::try_from(self.width)?,
            u32::try_from(self.height)?,
        );
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder
            .write_header()
            .with_context(|| format!("writing {}", path.display()))?;
        writer
            .write_image_data(self.pixels.as_flattened())
            .with_context(|| format!("writing {}", path.display()))?;
        writer
            .finish()
            .with_context(|| format!("writing {}", path.display()))
    }

    /// The part of the image at `x`, `y` of `width` by `height` pixels;
    /// pixels outside the image are `fill`.
    pub(crate) fn crop(
        &self,
        x: isize,
        y: isize,
        width: usize,
        height: usize,
        fill: [u8; 3],
    ) -> Self {
        let mut out = Self::filled(width, height, fill);
        for oy in 0..height {
            let Some(sy) = y
                .checked_add_unsigned(oy)
                .and_then(|v| usize::try_from(v).ok())
            else {
                continue;
            };
            if sy >= self.height {
                continue;
            }
            for ox in 0..width {
                let Some(sx) = x
                    .checked_add_unsigned(ox)
                    .and_then(|v| usize::try_from(v).ok())
                else {
                    continue;
                };
                if sx < self.width {
                    out.set(ox, oy, self.at(sx, sy));
                }
            }
        }
        out
    }

    /// The images next to each other, with a gap of `gap` pixels.
    pub(crate) fn side_by_side(images: &[&Self], gap: usize, fill: [u8; 3]) -> Self {
        let width =
            images.iter().map(|i| i.width).sum::<usize>() + gap * images.len().saturating_sub(1);
        let height = images.iter().map(|i| i.height).max().unwrap_or(0);
        let mut out = Self::filled(width.max(1), height.max(1), fill);
        let mut left = 0;
        for image in images {
            for y in 0..image.height {
                for x in 0..image.width {
                    out.set(left + x, y, image.at(x, y));
                }
            }
            left += image.width + gap;
        }
        out
    }

    /// A copy scaled down by an integer `factor` (box filter).
    pub(crate) fn shrink(&self, factor: usize) -> Self {
        let factor = factor.max(1);
        let (width, height) = (self.width.div_ceil(factor), self.height.div_ceil(factor));
        let mut out = Self::filled(width.max(1), height.max(1), [255; 3]);
        for oy in 0..height {
            for ox in 0..width {
                let mut sum = [0_u32; 3];
                let mut n = 0_u32;
                for y in oy * factor..((oy + 1) * factor).min(self.height) {
                    for x in ox * factor..((ox + 1) * factor).min(self.width) {
                        let p = self.at(x, y);
                        for k in 0..3 {
                            sum[k] += u32::from(p[k]);
                        }
                        n += 1;
                    }
                }
                let n = n.max(1);
                out.set(ox, oy, sum.map(|s| u8::try_from(s / n).unwrap_or(u8::MAX)));
            }
        }
        out
    }
}

/// A channel with coverage `alpha` composited over white.
fn over_white(value: u8, alpha: u8) -> u8 {
    let (v, a) = (u32::from(value), u32::from(alpha));
    u8::try_from((v * a + 255 * (255 - a) + 127) / 255).unwrap_or(u8::MAX)
}

#[cfg(test)]
mod tests {
    use super::Image;

    #[test]
    fn images_survive_a_round_trip_through_png() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let path = dir.path().join("a.png");
        let mut image = Image::filled(3, 2, [255; 3]);
        image.set(1, 1, [10, 20, 30]);
        image.write(&path).expect("written");
        assert_eq!(Image::read(&path).expect("read"), image);
    }

    #[test]
    fn crops_fill_outside_the_image() {
        let mut image = Image::filled(2, 2, [0; 3]);
        image.set(1, 1, [9; 3]);
        let crop = image.crop(1, 1, 2, 2, [255; 3]);
        assert_eq!(crop.at(0, 0), [9; 3]);
        assert_eq!(crop.at(1, 0), [255; 3]);
        assert_eq!(crop.at(1, 1), [255; 3]);
    }
}
