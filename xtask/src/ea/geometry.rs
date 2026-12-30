//! The export geometry of an image: where the diagram's content lies
//! inside it, the margins around it and the scale it was drawn at.
//!
//! Enterprise Architect's image export does not draw every diagram at the
//! "Scale Saved Bitmaps" factor exactly: the scale it uses varies with the
//! diagram's extent (about 1.32 to 1.36 at the default 137 percent). The
//! harness therefore measures it per diagram instead of assuming it: the
//! content's extent in the image (everything that is neither paper nor
//! watermark, inside the frame and below its title tab) divided by the
//! extent of the diagram's objects in the project (`t_diagramobjects`).
//! Labels drawn outside a shape widen the content and make the estimate
//! larger; both images are measured the same way, so their scales compare.

use serde_json::{Value, json};

use super::compare::PAPER;
use super::image::Image;

/// Pixels from each image edge that belong to the frame (it lies 8 pixels
/// inside the edge at 137 percent).
const FRAME_EDGE: usize = 10;

/// Rows from the top that belong to the frame's title tab.
const TAB_BOTTOM: usize = 40;

/// The measured geometry of one image.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Geometry {
    /// Image width and height in pixels.
    pub(crate) size: (usize, usize),
    /// Left, top, right and bottom content pixel (inclusive); `None` when
    /// the image shows no content.
    pub(crate) content: Option<[usize; 4]>,
}

impl Geometry {
    /// Measures `image`. `layer` is the watermark painted under it (its
    /// pixels are not content where the image shows them unchanged), and
    /// `frame` says whether the image has the diagram frame.
    pub(crate) fn measure(image: &Image, layer: Option<&Image>, frame: bool) -> Self {
        let (x0, y0, inset) = if frame {
            (FRAME_EDGE, TAB_BOTTOM, FRAME_EDGE)
        } else {
            (0, 0, 0)
        };
        let mut content: Option<[usize; 4]> = None;
        for y in y0..image.height.saturating_sub(inset) {
            for x in x0..image.width.saturating_sub(inset) {
                let pixel = image.at(x, y);
                if pixel == PAPER {
                    continue;
                }
                if let Some(layer) = layer
                    && x < layer.width
                    && y < layer.height
                {
                    let under = layer.at(x, y);
                    if under != PAPER && under == pixel {
                        continue;
                    }
                }
                content = Some(match content {
                    None => [x, y, x, y],
                    Some(bounds) => [
                        bounds[0].min(x),
                        bounds[1].min(y),
                        bounds[2].max(x),
                        bounds[3].max(y),
                    ],
                });
            }
        }
        Self {
            size: (image.width, image.height),
            content,
        }
    }

    /// Left, top, right and bottom margins around the content.
    pub(crate) fn margins(&self) -> Option<[usize; 4]> {
        self.content.map(|[l, t, r, b]| {
            [
                l,
                t,
                self.size.0.saturating_sub(r + 1),
                self.size.1.saturating_sub(b + 1),
            ]
        })
    }

    /// The scale across and down: the content's size over `extent`'s
    /// (left, top, right, bottom in the project's units).
    pub(crate) fn scale(&self, extent: Option<[i64; 4]>) -> Option<[f64; 2]> {
        let [l, t, r, b] = self.content?;
        let [el, et, er, eb] = extent?;
        let (ew, eh) = (er - el, eb - et);
        if ew <= 0 || eh <= 0 {
            return None;
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "image and diagram sizes are far below 2^52"
        )]
        let scale = [
            (r - l + 1) as f64 / ew as f64,
            (b - t + 1) as f64 / eh as f64,
        ];
        Some(scale)
    }

    /// The geometry as JSON, with the scale against `extent`.
    pub(crate) fn to_json(&self, extent: Option<[i64; 4]>) -> Value {
        let round = |v: f64| (v * 10_000.0).round() / 10_000.0;
        json!({
            "size": [self.size.0, self.size.1],
            "content": self.content,
            "margins": self.margins(),
            "scale": self.scale(extent).map(|[x, y]| [round(x), round(y)]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_margins_and_scale_are_measured_inside_the_frame() {
        let mut image = Image::filled(200, 120, PAPER);
        // The frame and its title tab are not content.
        for x in 8..192 {
            image.set(x, 8, [0, 0, 0]);
            image.set(x, 111, [0, 0, 0]);
        }
        for x in 8..60 {
            image.set(x, 30, [0, 0, 0]);
        }
        // A 69 by 35 pixel shape at (50, 60).
        for y in 60..95 {
            for x in 50..119 {
                image.set(x, y, [250, 240, 220]);
            }
        }
        let g = Geometry::measure(&image, None, true);
        assert_eq!(g.content, Some([50, 60, 118, 94]));
        assert_eq!(g.margins(), Some([50, 60, 81, 25]));
        let scale = g.scale(Some([10, 20, 60, 45])).unwrap();
        assert!((scale[0] - 1.38).abs() < 1e-9 && (scale[1] - 1.4).abs() < 1e-9);
        assert_eq!(g.scale(None), None);
    }

    #[test]
    fn watermark_pixels_are_not_content() {
        let mut image = Image::filled(100, 100, PAPER);
        let mut layer = Image::filled(100, 100, PAPER);
        layer.set(70, 70, [230, 230, 230]);
        image.set(70, 70, [230, 230, 230]);
        image.set(50, 50, [0, 0, 0]);
        let g = Geometry::measure(&image, Some(&layer), false);
        assert_eq!(g.content, Some([50, 50, 50, 50]));
    }
}
