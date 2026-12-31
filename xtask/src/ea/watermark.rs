//! Enterprise Architect's trial watermark.
//!
//! The trial edition paints "EA 17.2 Unregistered Trial Version" over the
//! whole image before it draws the diagram: one bitmap of the text (the
//! stamp, with sub-pixel smoothed edges), pasted on a grid. The grid's
//! steps are not whole pixels (about 453.7 by 76.5 pixels at 137 percent),
//! so consecutive copies are 453 or 454 pixels apart, and where the grid
//! starts depends on the diagram's extent. Every copy of the stamp is the
//! same bitmap. A copy may be cut at any edge: small images often show
//! only the end of the first copy in a row ("7.2 Unregistered") at their
//! left edge, or the bottom of a row at their top edge. One that would not
//! show is left out.
//!
//! The harness captures the stamp once per run: Enterprise Architect
//! exports a large diagram that shows nothing but two tiny empty text
//! elements in opposite corners, in a copy of its base project
//! ([`capture`]). The stamp and the grid steps are measured from the middle
//! of that image ([`Watermark::from_capture`]). For each diagram the grid's
//! rows and columns are found in Enterprise Architect's image
//! ([`Watermark::layer_for`]) and the stamps are pasted there; the result
//! is painted under Open Architect's content before comparing
//! ([`composite`]).
//!
//! A licensed Enterprise Architect paints no watermark; then the capture is
//! plain paper and nothing is painted under Open Architect's images.

use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};

use super::compare::PAPER;
use super::image::Image;
use super::settings::ExportSettings;
use super::{Ea, work_copy};

/// Distance from the capture's edges that the measurements stay away
/// from (the frame, its title tab and the two text elements).
const EDGE: usize = 200;

/// The watermark: the stamp and the steps of its grid.
#[derive(Debug, Clone)]
pub(crate) struct Watermark {
    /// The stamp: its ink's bounding box.
    stamp: Image,
    /// Pixels of the stamp that are ink: x, y, colour.
    ink: Vec<(usize, usize, [u8; 3])>,
    /// Horizontal and vertical step of the grid, in pixels.
    step: (f64, f64),
}

/// How a watermark layer fits one image.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Fit {
    /// Left edges of the stamp columns.
    pub(crate) columns: Vec<isize>,
    /// Top edges of the stamp rows.
    pub(crate) rows: Vec<isize>,
    /// Share of the layer's ink pixels that the image shows exactly, among
    /// those where it shows paper or watermark ink (not the diagram).
    pub(crate) agreement: f64,
}

/// Whether a pixel can be watermark ink: a light neutral grey.
fn inky(p: [u8; 3]) -> bool {
    p[0] == p[1] && p[1] == p[2] && p[0] >= 128 && p != PAPER
}

/// The stamps along one axis: runs of `true` in `marks`, merged across
/// the gaps inside a stamp (between words). The gaps between stamps are
/// the widest and differ by at most a pixel from each other, so every gap
/// narrower than the widest by more than two pixels is inside a stamp.
/// Runs touching either end of `marks` are cut and dropped. Each run is
/// its start and end (exclusive).
fn stamps(marks: &[bool]) -> Vec<(usize, usize)> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (i, &mark) in marks.iter().enumerate() {
        if !mark {
            continue;
        }
        match runs.last_mut() {
            Some(run) if run.1 == i => run.1 = i + 1,
            _ => runs.push((i, i + 1)),
        }
    }
    let widest = runs.windows(2).map(|w| w[1].0 - w[0].1).max().unwrap_or(0);
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for run in runs {
        match merged.last_mut() {
            Some(last) if run.0 - last.1 + 2 < widest => last.1 = run.1,
            _ => merged.push(run),
        }
    }
    merged.retain(|r| r.0 > 0 && r.1 < marks.len());
    merged
}

/// The positions `floor(offset + k * step)` that fall in `low..high`.
fn grid(offset: f64, step: f64, low: isize, high: isize) -> Vec<isize> {
    #[expect(clippy::cast_precision_loss, reason = "image coordinates are small")]
    let first = ((low as f64 - offset) / step).floor() - 1.0;
    let mut out = Vec::new();
    let mut k = first;
    loop {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "image coordinates are small"
        )]
        let p = (offset + k * step).floor() as isize;
        if p >= high {
            break;
        }
        if p >= low {
            out.push(p);
        }
        k += 1.0;
    }
    out
}

impl Watermark {
    /// Measures the stamp and the grid steps in a capture: an image showing
    /// only the watermark away from its edges. Returns `None` when the
    /// capture has no watermark.
    pub(crate) fn from_capture(capture: &Image) -> Result<Option<Self>> {
        let (x0, y0) = (EDGE, EDGE);
        let (x1, y1) = (
            capture.width.saturating_sub(EDGE),
            capture.height.saturating_sub(EDGE),
        );
        if x1 <= x0 + 1000 || y1 <= y0 + 300 {
            bail!(
                "the watermark capture is too small ({} x {})",
                capture.width,
                capture.height
            );
        }
        // Every pixel that is not paper, the text's coloured sub-pixel
        // fringes included, belongs to the stamp.
        let row_marks: Vec<bool> = (y0..y1)
            .map(|y| (x0..x1).any(|x| capture.at(x, y) != PAPER))
            .collect();
        // Whole stamps only: rows cut by the measured area's edges are
        // dropped.
        let rows: Vec<(usize, usize)> = stamps(&row_marks)
            .into_iter()
            .map(|r| (r.0 + y0, r.1 + y0))
            .collect();
        if rows.is_empty() {
            return Ok(None);
        }
        if rows.len() < 3 {
            bail!("the watermark capture shows {} rows of text", rows.len());
        }
        let (top, bottom) = rows[1];
        let column_marks: Vec<bool> = (x0..x1)
            .map(|x| (top..bottom).any(|y| capture.at(x, y) != PAPER))
            .collect();
        let columns: Vec<(usize, usize)> = stamps(&column_marks)
            .into_iter()
            .map(|r| (r.0 + x0, r.1 + x0))
            .collect();
        if columns.len() < 2 {
            bail!(
                "the watermark capture shows {} whole copies in a row",
                columns.len()
            );
        }
        let (left, right) = columns[0];
        let stamp = capture.crop(
            isize::try_from(left)?,
            isize::try_from(top)?,
            right - left,
            bottom - top,
            PAPER,
        );
        let ink = (0..stamp.height)
            .flat_map(|y| (0..stamp.width).map(move |x| (x, y)))
            .filter_map(|(x, y)| {
                let p = stamp.at(x, y);
                (p != PAPER).then_some((x, y, p))
            })
            .collect();
        #[expect(clippy::cast_precision_loss, reason = "image coordinates are small")]
        let step = (
            (columns[columns.len() - 1].0 - columns[0].0) as f64 / (columns.len() - 1) as f64,
            (rows[rows.len() - 1].0 - rows[0].0) as f64 / (rows.len() - 1) as f64,
        );
        Ok(Some(Self { stamp, ink, step }))
    }

    /// The stamp's size and the grid steps.
    pub(crate) fn geometry(&self) -> ((usize, usize), (f64, f64)) {
        ((self.stamp.width, self.stamp.height), self.step)
    }

    /// The watermark layer for an image of `width` by `height` with stamps
    /// at every column and row.
    pub(crate) fn layer(
        &self,
        width: usize,
        height: usize,
        columns: &[isize],
        rows: &[isize],
    ) -> Image {
        let mut out = Image::filled(width, height, PAPER);
        for &top in rows {
            for &left in columns {
                for &(x, y, p) in &self.ink {
                    let (Some(px), Some(py)) = (
                        left.checked_add_unsigned(x)
                            .and_then(|v| usize::try_from(v).ok()),
                        top.checked_add_unsigned(y)
                            .and_then(|v| usize::try_from(v).ok()),
                    ) else {
                        continue;
                    };
                    if px < width && py < height {
                        out.set(px, py, p);
                    }
                }
            }
        }
        out
    }

    /// How many ink pixels of stamps at `columns` by `rows` the image shows
    /// exactly.
    fn matches(&self, image: &Image, columns: &[isize], rows: &[isize]) -> usize {
        let mut n = 0;
        for &top in rows {
            for &left in columns {
                for &(x, y, p) in &self.ink {
                    let (Some(px), Some(py)) = (
                        left.checked_add_unsigned(x)
                            .and_then(|v| usize::try_from(v).ok()),
                        top.checked_add_unsigned(y)
                            .and_then(|v| usize::try_from(v).ok()),
                    ) else {
                        continue;
                    };
                    if px < image.width && py < image.height && image.at(px, py) == p {
                        n += 1;
                    }
                }
            }
        }
        n
    }

    /// Finds the watermark's grid in Enterprise Architect's image `image`
    /// and returns the layer with its fit.
    pub(crate) fn layer_for(&self, image: &Image) -> (Image, Fit) {
        let (w, h) = (
            isize::try_from(image.width).unwrap_or(isize::MAX),
            isize::try_from(image.height).unwrap_or(isize::MAX),
        );
        // Profiles of the light grey pixels and of the stamp's ink.
        let mut stamp_rows = vec![0_u64; self.stamp.height];
        let mut stamp_columns = vec![0_u64; self.stamp.width];
        for &(x, y, _) in &self.ink {
            stamp_rows[y] += 1;
            stamp_columns[x] += 1;
        }
        let mut image_rows = vec![0_u64; image.height];
        let mut image_columns = vec![0_u64; image.width];
        for (i, p) in image.pixels.iter().enumerate() {
            if inky(*p) {
                image_rows[i / image.width] += 1;
                image_columns[i % image.width] += 1;
            }
        }
        // Copies cut at the left and top edges count: their first
        // pixels lie outside the image.
        let (sw, sh) = (
            isize::try_from(self.stamp.width).unwrap_or(isize::MAX),
            isize::try_from(self.stamp.height).unwrap_or(isize::MAX),
        );
        let mut rows = fit_grid(&image_rows, &stamp_rows, self.step.1, 1 - sh, h);
        let mut columns = fit_grid(&image_columns, &stamp_columns, self.step.0, 1 - sw, w);
        // Refine each row and column by a pixel either way, by exact
        // matches of the stamp's ink.
        for _ in 0..2 {
            for row in &mut rows {
                let current = *row;
                *row = [current - 1, current, current + 1]
                    .into_iter()
                    .max_by_key(|&r| (self.matches(image, &columns, &[r]), r == current))
                    .unwrap_or(current);
            }
            for column in &mut columns {
                let current = *column;
                *column = [current - 1, current, current + 1]
                    .into_iter()
                    .max_by_key(|&c| (self.matches(image, &[c], &rows), c == current))
                    .unwrap_or(current);
            }
        }
        // Keep only the rows and columns the image shows: where a copy is
        // painted, its ink matches far better than one pixel off.
        let all_rows = rows.clone();
        rows.retain(|&r| {
            let at = |r| self.matches(image, &columns, &[r]);
            at(r) * 3 > at(r - 1).max(at(r + 1)) * 4
        });
        columns.retain(|&c| {
            let at = |c| self.matches(image, &[c], &all_rows);
            at(c) * 3 > at(c - 1).max(at(c + 1)) * 4
        });
        let layer = self.layer(image.width, image.height, &columns, &rows);
        let agreement = agreement(image, &layer);
        (
            layer,
            Fit {
                columns,
                rows,
                agreement,
            },
        )
    }
}

/// The grid positions (`floor(offset + k * step)` within `low..high`) at
/// which `pattern` best matches `profile`, by correlation, over offsets in
/// quarter pixels.
fn fit_grid(profile: &[u64], pattern: &[u64], step: f64, low: isize, high: isize) -> Vec<isize> {
    let correlation = |p: isize| -> u64 {
        pattern
            .iter()
            .enumerate()
            .filter_map(|(t, weight)| {
                let i = usize::try_from(p.checked_add_unsigned(t)?).ok()?;
                profile.get(i).map(|v| v * weight)
            })
            .sum()
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a step of a few hundred pixels"
    )]
    let quarters = (step * 4.0).ceil() as usize;
    let mut best = (0, Vec::new());
    for q in 0..quarters {
        #[expect(clippy::cast_precision_loss, reason = "small numbers")]
        let positions = grid(q as f64 / 4.0, step, low, high);
        let score = positions.iter().map(|&p| correlation(p)).sum::<u64>();
        if score > best.0 {
            best = (score, positions);
        }
    }
    best.1
}

/// The share of the layer's ink pixels that `image` shows exactly, among
/// those where it shows paper or watermark ink.
fn agreement(image: &Image, layer: &Image) -> f64 {
    let (mut same, mut seen) = (0_u64, 0_u64);
    for (p, t) in image.pixels.iter().zip(&layer.pixels) {
        if *t == PAPER || !(*p == PAPER || inky(*p)) {
            continue;
        }
        seen += 1;
        if p == t {
            same += 1;
        }
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "pixel counts are far below 2^52"
    )]
    let share = same as f64 / seen.max(1) as f64;
    share
}

/// Paints the watermark `layer` under Open Architect's content, given its
/// image on white paper (`on_white`) and on black paper (`on_black`).
///
/// Both programs paint the paper, then the content over it with partial
/// coverage at edges and in text. Per channel, a pixel on white paper is
/// `c + (1 - a) * 255` and on black paper `c`, where `c` is the content's
/// contribution and `a` its coverage; so the same pixel over the watermark
/// is `on_black + layer * (on_white - on_black) / 255`, which is exact for
/// fills, strokes and sub-pixel text alike.
pub(crate) fn composite(on_white: &Image, on_black: &Image, layer: &Image) -> Image {
    let mut out = on_white.clone();
    for y in 0..out.height.min(on_black.height).min(layer.height) {
        for x in 0..out.width.min(on_black.width).min(layer.width) {
            let (white, black, under) = (on_white.at(x, y), on_black.at(x, y), layer.at(x, y));
            let mut pixel = [0_u8; 3];
            for k in 0..3 {
                let uncovered = u32::from(white[k].saturating_sub(black[k]));
                let value = u32::from(black[k]) + (u32::from(under[k]) * uncovered + 127) / 255;
                pixel[k] = u8::try_from(value).unwrap_or(u8::MAX);
            }
            out.set(x, y, pixel);
        }
    }
    out
}

/// The watermark an earlier [`capture`] saved into `dir`.
pub(crate) fn read(dir: &Path) -> Result<Option<Watermark>> {
    let file = dir.join("capture.png");
    ensure!(
        file.is_file(),
        "{} does not exist; run once without --reuse-ea first",
        file.display()
    );
    println!(
        "\n==> Enterprise Architect: reusing the watermark capture {}",
        file.display()
    );
    Watermark::from_capture(&Image::read(&file)?)
}

/// Captures the watermark with Enterprise Architect, from a scratch
/// diagram in a copy of its base project. Returns `None` for an edition
/// without a watermark.
pub(crate) fn capture(
    ea: &Ea,
    dir: &Path,
    settings: ExportSettings,
    timeout: Duration,
) -> Result<Option<Watermark>> {
    let base = ea.install_dir().join("EABase.qea");
    let copy = work_copy(&base, &dir.join(".work")).with_context(|| {
        format!(
            "copying Enterprise Architect's base project {}",
            base.display()
        )
    })?;
    let file = dir.join("capture.png");
    println!("\n==> Enterprise Architect: capturing the trial watermark");
    let mut args: Vec<OsString> = vec![
        "-Project".into(),
        copy.into(),
        "-File".into(),
        file.clone().into(),
    ];
    args.extend(settings.script_args());
    let result = ea.run("watermark", &args, timeout);
    let _ = std::fs::remove_dir_all(dir.join(".work"));
    result?;
    let watermark = Watermark::from_capture(&Image::read(&file)?)?;
    match &watermark {
        Some(w) => {
            let ((sw, sh), (dx, dy)) = w.geometry();
            println!("watermark: a {sw} by {sh} pixel stamp every {dx:.2} by {dy:.2} pixels");
        }
        None => println!("watermark: none (a licensed edition)"),
    }
    Ok(watermark)
}

#[cfg(test)]
mod tests {
    use super::{Watermark, composite, grid};
    use crate::ea::image::Image;

    /// Pastes a 30 by 4 stamp with a few greys on a grid of 47.6 by 13.4
    /// pixels starting at `offset`, copies cut at the edges included, as
    /// Enterprise Architect does.
    fn stamped(width: usize, height: usize, offset: (f64, f64)) -> Image {
        let mut image = Image::filled(width, height, [255; 3]);
        let (w, h) = (
            isize::try_from(width).unwrap(),
            isize::try_from(height).unwrap(),
        );
        for top in grid(offset.1, 13.4, -3, h) {
            for left in grid(offset.0, 47.6, -29, w) {
                for y in 0..4_isize {
                    for x in 0..30_isize {
                        let (px, py) = (left + x, top + y);
                        if (0..w).contains(&px) && (0..h).contains(&py) && (x * 7 + y) % 5 != 0 {
                            let grey = u8::try_from(150 + (x * 3 + y * 11) % 100).unwrap();
                            image.set(
                                usize::try_from(px).unwrap(),
                                usize::try_from(py).unwrap(),
                                [grey; 3],
                            );
                        }
                    }
                }
            }
        }
        image
    }

    #[test]
    fn the_stamp_and_its_grid_are_found() {
        let mut capture = stamped(1500, 800, (3.3, 1.7));
        for x in 0..1500 {
            capture.set(x, 5, [0; 3]);
        }
        let w = Watermark::from_capture(&capture)
            .expect("measured")
            .expect("a watermark");
        let ((sw, sh), (dx, dy)) = w.geometry();
        assert_eq!((sw, sh), (30, 4));
        assert!((dx - 47.6).abs() < 0.3, "{dx}");
        assert!((dy - 13.4).abs() < 0.1, "{dy}");
        // Another image: the same stamps at another offset, partly covered.
        let mut image = stamped(400, 200, (21.1, 7.9));
        let expected = image.clone();
        for y in 40..90 {
            for x in 60..200 {
                image.set(x, y, [250, 230, 200]);
            }
        }
        let (layer, fit) = w.layer_for(&image);
        assert!(fit.agreement > 0.999, "{fit:?}");
        for y in 0..200 {
            for x in 0..400 {
                if !(60..200).contains(&x) || !(40..90).contains(&y) {
                    assert_eq!(layer.at(x, y), expected.at(x, y), "{x}, {y}");
                }
            }
        }
    }

    #[test]
    fn copies_cut_at_the_left_and_top_edges_are_found() {
        let capture = stamped(1500, 800, (3.3, 1.7));
        let w = Watermark::from_capture(&capture)
            .expect("measured")
            .expect("a watermark");
        // The first column starts 25 px left of the image and the first
        // row 3 px above it: both show only their ends.
        let image = stamped(300, 120, (22.6, 10.4));
        let (layer, fit) = w.layer_for(&image);
        assert_eq!(fit.columns.first(), Some(&-25), "{fit:?}");
        assert_eq!(fit.rows.first(), Some(&-3), "{fit:?}");
        assert_eq!(layer.pixels, image.pixels);
    }

    #[test]
    fn paper_without_watermark_gives_none() {
        let image = Image::filled(1500, 800, [255; 3]);
        assert!(Watermark::from_capture(&image).expect("measured").is_none());
    }

    #[test]
    fn compositing_keeps_content_and_shows_the_layer_on_paper() {
        let mut on_white = Image::filled(3, 1, [255; 3]);
        let mut on_black = Image::filled(3, 1, [0; 3]);
        // Opaque content.
        on_white.set(1, 0, [10, 20, 30]);
        on_black.set(1, 0, [10, 20, 30]);
        // Half covered black text: 128 on white, 0 on black.
        on_white.set(2, 0, [128; 3]);
        let layer = Image::filled(3, 1, [200; 3]);
        let out = composite(&on_white, &on_black, &layer);
        assert_eq!(out.at(0, 0), [200; 3]);
        assert_eq!(out.at(1, 0), [10, 20, 30]);
        assert_eq!(out.at(2, 0), [100; 3]);
    }
}
