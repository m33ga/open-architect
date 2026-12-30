//! The page of an exported image: its size, the content's margins and the
//! diagram frame, as Enterprise Architect 17.2 lays out the images it saves
//! ("Scale Saved Bitmaps" and "Frame saved images"). The values were
//! measured from its exports at 100 to 300 percent
//! (`docs/research/vis-measurements.md`, "Saved images").
//!
//! The page is laid out at 100 percent around the content, then scaled:
//!
//! - the image is the page scaled by the export scale and rounded;
//! - the content is scaled by [`content_scale`], the export scale rounded
//!   to sixtieths: at 1.37 the content is drawn at 41/30 (1.3667), so its
//!   right and bottom margins grow a little with the diagram;
//! - the frame is drawn in image pixels, one pixel wide, with its title in
//!   the font size of the image ([`FrameTab`]).

/// The margin between the image edge and the frame line at 100 percent.
pub(crate) const FRAME_OUTSET: f64 = 6.0;
/// From the frame line to the content's left and right edges.
pub(crate) const FRAME_INSET_X: f64 = 29.0;
/// From the tab's bottom line to the content's top edge.
pub(crate) const FRAME_INSET_TOP: f64 = 17.0;
/// From the content's bottom edge to the frame line.
pub(crate) const FRAME_INSET_BOTTOM: f64 = 24.0;

/// Rounds half up, as Enterprise Architect rounds device coordinates.
pub(crate) fn round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// The scale the content of an image exported at `scale` is drawn at: the
/// scale rounded to sixtieths. Exports at 1.1, 1.25, 1.5, 1.75, 2, 2.5 and
/// 3 draw the content at their scale; 1.37 draws it at 41/30.
#[must_use]
pub fn content_scale(scale: f64) -> f64 {
    let k = (scale * 60.0).round() / 60.0;
    if k > 0.0 { k } else { scale }
}

/// The geometry of the frame's title tab at one export scale, in image
/// pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FrameTab {
    /// The font em of the title.
    pub(crate) em: f64,
    /// From the frame line to the tab's bottom line.
    pub(crate) height: f64,
    /// Length of the vertical part of the tab's right side; the rest is a
    /// 45 degree chamfer down to the bottom line.
    pub(crate) vertical: f64,
    /// From the frame line to the title's origin.
    pub(crate) text_left: f64,
    /// From the frame line to the top of the title's line box (the
    /// baseline is this plus the font's ascent).
    pub(crate) text_top: f64,
    /// From the end of the title to the tab's right side.
    pub(crate) after_text: f64,
}

/// The tabs measured for Enterprise Architect's default diagram font (8
/// point Calibri, a 10 pixel em at 100 percent): scale in percent, then
/// the title em, height, vertical part, title left, title top and the space
/// after the title. Its own rounding of these follows no one formula: the
/// title is 15 pixels at 137 percent, as at 150.
const MEASURED_TABS: [(f64, [f64; 6]); 9] = [
    (100.0, [10.0, 20.0, 6.0, 5.0, 3.0, 20.0]),
    (110.0, [11.0, 21.0, 5.0, 5.0, 3.0, 22.0]),
    (125.0, [13.0, 23.0, 6.0, 5.0, 3.0, 24.0]),
    (137.0, [15.0, 26.0, 7.0, 6.0, 3.0, 26.0]),
    (150.0, [15.0, 29.0, 8.0, 7.0, 5.0, 30.0]),
    (175.0, [18.0, 35.0, 10.0, 7.0, 5.0, 35.0]),
    (200.0, [20.0, 38.0, 10.0, 9.0, 6.0, 40.0]),
    (250.0, [25.0, 48.0, 13.0, 13.0, 8.0, 49.0]),
    (300.0, [30.0, 57.0, 15.0, 15.0, 9.0, 61.0]),
];

impl FrameTab {
    /// The tab at `scale` for a title whose em at 100 percent is `em`.
    /// The measured tabs are used for the default font at the measured
    /// scales; other scales and fonts scale the 100 percent tab.
    pub(crate) fn at(scale: f64, em: f64) -> Self {
        let percent = scale * 100.0;
        let ratio = em / 10.0;
        let measured = MEASURED_TABS
            .iter()
            .find(|(p, _)| (p - percent).abs() < 1e-6)
            .filter(|_| (ratio - 1.0).abs() < 1e-9)
            .map(|(_, v)| *v);
        let s = scale * ratio;
        let [em, height, vertical, text_left, text_top, after_text] = measured.unwrap_or([
            round(em * scale).max(1.0),
            round(20.0 * s),
            round(6.0 * s),
            round(5.0 * s),
            round(3.0 * s),
            round(20.0 * s),
        ]);
        Self {
            em,
            height,
            vertical,
            text_left,
            text_top,
            after_text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FrameTab, content_scale, round};

    #[test]
    fn content_scale_rounds_to_sixtieths() {
        assert!((content_scale(1.37) - 41.0 / 30.0).abs() < 1e-12);
        for s in [1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
            assert!((content_scale(s) - s).abs() < 1e-12, "{s}");
        }
    }

    #[test]
    fn rounding_is_half_up() {
        assert_eq!(round(12.5), 13.0);
        assert_eq!(round(8.22), 8.0);
        assert_eq!(round(-0.5), 0.0);
    }

    #[test]
    fn measured_tabs_are_used_for_the_default_font() {
        let t = FrameTab::at(1.37, 10.0);
        assert_eq!((t.em, t.height, t.vertical), (15.0, 26.0, 7.0));
        assert_eq!(FrameTab::at(1.0, 10.0).height, 20.0);
        assert_eq!(FrameTab::at(1.25, 10.0).em, 13.0);
        // Another font, or an unmeasured scale, scales the 100 percent tab.
        assert_eq!(FrameTab::at(1.0, 12.0).height, 24.0);
        assert_eq!(FrameTab::at(4.0, 10.0).height, 80.0);
    }
}
