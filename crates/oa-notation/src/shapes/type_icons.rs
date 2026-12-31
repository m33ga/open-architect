//! Small type icons, drawn by Open Architect at the size, place and
//! colours measured on Enterprise Architect 17.2's exports at 100 percent:
//! the icon of each Package contents line (FR-VIS-137), the corner icons of
//! Artifacts and «server» Nodes, and the «subsystem» Package tab icon.
//!
//! Each icon is a plain UML symbol (a class box with compartments, a
//! folder, a stick figure and so on) built from rectangles, lines and
//! ellipses. Straight lines are whole pixels so that they stay crisp.

use oa_geom::{Path, Point, Rect};

use crate::{Color, DrawOp, ElementKind, Paint, Stroke};

/// The blue of Enterprise Architect's classifier icons.
const BLUE: u32 = 0x57_7AC1;
/// The pale blue at the ends of short blue lines.
const PALE_BLUE: u32 = 0x9F_BCD1;
/// The dark grey of operation lines and figures.
const INK: u32 = 0x4D_4D4D;
/// The grey of shorter or fainter lines.
const GREY: u32 = 0xA6_A3A1;
const WHITE: u32 = 0xFF_FFFF;

/// The icon of a Package contents line, drawn in a 16 px cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeIcon {
    Class,
    DataType,
    Enumeration,
    Signal,
    Object,
    Requirement,
    Artifact,
    Node,
    Component,
    Interface,
    Package,
    Actor,
    UseCase,
}

/// The icon of a Package contents line for an element of `kind`; other
/// classifiers show the class icon.
pub(crate) const fn content_icon(kind: Option<ElementKind>) -> TypeIcon {
    match kind {
        Some(ElementKind::Actor) => TypeIcon::Actor,
        Some(ElementKind::UseCase) => TypeIcon::UseCase,
        Some(ElementKind::Requirement) => TypeIcon::Requirement,
        Some(ElementKind::Artifact) => TypeIcon::Artifact,
        Some(ElementKind::DataType) => TypeIcon::DataType,
        Some(ElementKind::Enumeration) => TypeIcon::Enumeration,
        Some(ElementKind::Node) => TypeIcon::Node,
        Some(ElementKind::Object) => TypeIcon::Object,
        Some(ElementKind::Signal) => TypeIcon::Signal,
        Some(ElementKind::Component) => TypeIcon::Component,
        Some(ElementKind::Interface) => TypeIcon::Interface,
        Some(ElementKind::Package) => TypeIcon::Package,
        _ => TypeIcon::Class,
    }
}

impl TypeIcon {
    /// Draws the icon in the 16 px cell whose top left corner is `cell`.
    pub(crate) fn draw(self, cell: Point, ops: &mut Vec<DrawOp>) {
        let mut pen = Pen { origin: cell, ops };
        match self {
            Self::Class => class(&mut pen),
            Self::DataType => data_type(&mut pen),
            Self::Enumeration => enumeration(&mut pen),
            Self::Signal => signal(&mut pen),
            Self::Object => object(&mut pen),
            Self::Requirement => requirement(&mut pen),
            Self::Artifact => {
                pen.origin = Point::new(cell.x + 3.0, cell.y + 1.0);
                artifact(&mut pen);
            }
            Self::Node => node(&mut pen),
            Self::Component => component(&mut pen),
            Self::Interface => interface(&mut pen),
            Self::Package => package(&mut pen),
            Self::Actor => actor(&mut pen),
            Self::UseCase => use_case(&mut pen),
        }
    }
}

/// The Artifact corner icon, 12 x 14 px, with its top left at `origin`.
pub(crate) fn artifact_icon(origin: Point, ops: &mut Vec<DrawOp>) {
    artifact(&mut Pen { origin, ops });
}

/// The «server» Node icon, 9 x 14 px: a tower of three units with two
/// lights, its top left at `origin`.
pub(crate) fn server_icon(origin: Point, ops: &mut Vec<DrawOp>) {
    let pen = &mut Pen { origin, ops };
    pen.frame(0.0, 0.0, 9.0, 14.0, 0x01_0101, Some(WHITE));
    pen.fill(1.0, 3.0, 7.0, 1.0, 0x01_0101);
    pen.fill(1.0, 6.0, 7.0, 1.0, 0x01_0101);
    pen.fill(4.0, 7.0, 1.0, 2.0, 0xAB_BCE0);
    pen.fill(4.0, 10.0, 1.0, 2.0, 0xFF_7F7F);
}

/// The «subsystem» fork, 13 x 17 px, its top left at `origin`: a stem
/// splitting into two legs.
pub(crate) fn subsystem_icon(origin: Point, ops: &mut Vec<DrawOp>) {
    let pen = &mut Pen { origin, ops };
    let black = 0x00_0000;
    pen.fill(6.0, 0.0, 1.0, 5.0, black);
    pen.fill(1.0, 5.0, 11.0, 1.0, black);
    pen.fill(1.0, 6.0, 1.0, 10.0, black);
    pen.fill(11.0, 6.0, 1.0, 11.0, black);
}

/// Draws in the pixel grid of an icon.
struct Pen<'a> {
    origin: Point,
    ops: &'a mut Vec<DrawOp>,
}

impl Pen<'_> {
    fn rect(&self, x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect::new(self.origin.x + x, self.origin.y + y, w, h)
    }

    fn point(&self, x: f64, y: f64) -> Point {
        Point::new(self.origin.x + x, self.origin.y + y)
    }

    /// Fills whole pixels.
    fn fill(&mut self, x: f64, y: f64, w: f64, h: f64, color: u32) {
        let mut p = Path::new();
        p.rect(self.rect(x, y, w, h));
        self.fill_path(p, color);
    }

    fn fill_path(&mut self, path: Path, color: u32) {
        self.ops.push(DrawOp::Fill {
            path,
            paint: Paint::Solid(Color::hex(color)),
        });
    }

    fn stroke_path(&mut self, path: Path, color: u32, width: f64) {
        self.ops.push(DrawOp::Stroke {
            path,
            stroke: Stroke::solid(Color::hex(color), width),
        });
    }

    /// A box of `w` x `h` pixels with a one pixel border.
    fn frame(&mut self, x: f64, y: f64, w: f64, h: f64, line: u32, fill: Option<u32>) {
        if let Some(fill) = fill {
            self.fill(x + 1.0, y + 1.0, w - 2.0, h - 2.0, fill);
        }
        let mut p = Path::new();
        p.rect(self.rect(x, y, w, 1.0));
        p.rect(self.rect(x, y + h - 1.0, w, 1.0));
        p.rect(self.rect(x, y + 1.0, 1.0, h - 2.0));
        p.rect(self.rect(x + w - 1.0, y + 1.0, 1.0, h - 2.0));
        self.fill_path(p, line);
    }

    /// A short line of `len` pixels whose end pixels are fainter.
    fn dash(&mut self, x: f64, y: f64, len: f64, core: u32, end: u32) {
        self.fill(x, y, len, 1.0, end);
        self.fill(x + 1.0, y, len - 2.0, 1.0, core);
    }

    /// A line through pixel centres.
    fn line(&mut self, points: &[(f64, f64)], color: u32, width: f64) {
        let pts: Vec<Point> = points
            .iter()
            .map(|&(x, y)| self.point(x + 0.5, y + 0.5))
            .collect();
        let mut p = Path::new();
        p.polyline(&pts);
        self.stroke_path(p, color, width);
    }

    /// An ellipse whose outline covers the pixels from `x` to `x + w - 1`
    /// and from `y` to `y + h - 1`.
    fn ellipse(&mut self, x: f64, y: f64, w: f64, h: f64, line: u32, fill: Option<u32>) {
        let mut p = Path::new();
        p.ellipse(self.rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0));
        if let Some(fill) = fill {
            self.fill_path(p.clone(), fill);
        }
        self.stroke_path(p, line, 1.0);
    }
}

/// The class box of the classifier icons, 11 x 14 px: a white name band
/// and two compartments.
fn class_box(pen: &mut Pen<'_>, fill: Option<u32>, divider: Option<f64>) {
    pen.frame(3.0, 1.0, 11.0, 14.0, BLUE, fill);
    pen.fill(4.0, 2.0, 9.0, 2.0, WHITE);
    pen.fill(4.0, 4.0, 9.0, 1.0, BLUE);
    if let Some(y) = divider {
        pen.fill(4.0, y, 9.0, 1.0, BLUE);
    }
}

/// Class: an attribute in red, two operations in grey.
fn class(pen: &mut Pen<'_>) {
    class_box(pen, Some(0xFF_FAF5), Some(8.0));
    pen.dash(5.0, 6.0, 5.0, 0xEF_8585, 0xF7_BFBD);
    pen.fill(11.0, 6.0, 2.0, 1.0, 0xF7_BFBD);
    for y in [10.0, 12.0] {
        pen.dash(5.0, y, 5.0, INK, GREY);
        pen.fill(11.0, y, 2.0, 1.0, GREY);
    }
}

/// Data Type: the class box, unfilled, with four grey lines.
fn data_type(pen: &mut Pen<'_>) {
    class_box(pen, None, None);
    for y in [6.0, 8.0, 10.0, 12.0] {
        pen.dash(5.0, y, 4.0, INK, 0xA6_A597);
        pen.fill(10.0, y, 2.0, 1.0, 0xA6_A597);
    }
}

/// Enumeration: a red E beside three literals, and a lower compartment.
fn enumeration(pen: &mut Pen<'_>) {
    pen.frame(3.0, 1.0, 12.0, 13.0, BLUE, Some(0xE7_FFE1));
    pen.fill(4.0, 9.0, 10.0, 1.0, BLUE);
    let red = 0x7D_0000;
    pen.fill(5.0, 3.0, 1.0, 5.0, red);
    for (y, len) in [(3.0, 3.0), (5.0, 2.0), (7.0, 3.0)] {
        pen.fill(6.0, y, len - 1.0, 1.0, red);
        pen.fill(5.0 + len, y, 1.0, 1.0, 0xB2_7F70);
        pen.dash(10.0, y, 3.0, BLUE, PALE_BLUE);
    }
    pen.dash(5.0, 11.0, 8.0, BLUE, PALE_BLUE);
}

/// Signal: the class box with a red zigzag.
fn signal(pen: &mut Pen<'_>) {
    class_box(pen, Some(WHITE), None);
    pen.line(
        &[(9.6, 6.0), (7.5, 9.0), (9.0, 9.0), (6.4, 12.4)],
        0x87_1414,
        1.0,
    );
}

/// Object: a box whose name is underlined in red.
fn object(pen: &mut Pen<'_>) {
    pen.frame(3.0, 1.0, 11.0, 12.0, BLUE, Some(0xD6_FBFC));
    pen.fill(4.0, 2.0, 9.0, 1.0, 0xFF_0000);
    pen.fill(4.0, 3.0, 9.0, 1.0, BLUE);
}

/// Requirement: a sheet with a pink margin and a green tick.
fn requirement(pen: &mut Pen<'_>) {
    pen.frame(2.0, 3.0, 14.0, 10.0, INK, Some(0xEF_FFEB));
    pen.fill(3.0, 4.0, 2.0, 8.0, 0xF4_AEF3);
    pen.fill(5.0, 4.0, 1.0, 8.0, INK);
    pen.line(&[(7.0, 8.0), (9.0, 10.0), (13.0, 5.0)], 0x00_8000, 1.4);
}

/// Artifact: a document with a folded corner and four lines of text,
/// 12 x 14 px.
fn artifact(pen: &mut Pen<'_>) {
    let outline = [
        (0.0, 0.0),
        (8.0, 0.0),
        (11.0, 3.0),
        (11.0, 13.0),
        (0.0, 13.0),
    ];
    let pts: Vec<Point> = outline
        .iter()
        .map(|&(x, y)| pen.point(x + 0.5, y + 0.5))
        .collect();
    let mut sheet = Path::new();
    sheet.polygon(&pts);
    pen.fill_path(sheet.clone(), 0xDD_F8F0);
    pen.stroke_path(sheet, BLUE, 1.0);
    let mut flap = Path::new();
    flap.polygon(&[
        pen.point(8.5, 0.5),
        pen.point(11.5, 3.5),
        pen.point(8.5, 3.5),
    ]);
    pen.fill_path(flap, 0xBB_D8E4);
    pen.line(&[(8.0, 0.0), (8.0, 3.0), (11.0, 3.0)], BLUE, 1.0);
    for (y, len) in [(2.0, 5.0), (4.0, 5.0), (6.0, 8.0), (8.0, 8.0)] {
        pen.dash(2.0, y, len, 0x8C_8C8C, 0xB4_C2BE);
    }
}

/// Node: a box with depth and a label slot on its front.
fn node(pen: &mut Pen<'_>) {
    let grey = 0x8C_8C8C;
    let blue = 0xC3_E7FF;
    let mut top = Path::new();
    top.polygon(&[
        pen.point(2.5, 3.5),
        pen.point(4.5, 1.5),
        pen.point(14.5, 1.5),
        pen.point(12.5, 3.5),
    ]);
    pen.fill_path(top.clone(), WHITE);
    pen.stroke_path(top, grey, 1.0);
    let mut side = Path::new();
    side.polygon(&[
        pen.point(12.5, 3.5),
        pen.point(14.5, 1.5),
        pen.point(14.5, 12.5),
        pen.point(12.5, 14.5),
    ]);
    pen.fill_path(side.clone(), blue);
    pen.stroke_path(side, grey, 1.0);
    pen.frame(2.0, 3.0, 11.0, 12.0, grey, Some(blue));
    pen.frame(4.0, 5.0, 6.0, 3.0, grey, Some(WHITE));
}

/// Component: a box with the two small tabs on its left side.
fn component(pen: &mut Pen<'_>) {
    let mut lines = Path::new();
    lines.rect(pen.rect(5.0, 1.0, 10.0, 1.0));
    lines.rect(pen.rect(5.0, 13.0, 10.0, 1.0));
    lines.rect(pen.rect(14.0, 2.0, 1.0, 11.0));
    for (y, h) in [(2.0, 1.0), (6.0, 1.0), (10.0, 3.0)] {
        lines.rect(pen.rect(5.0, y, 1.0, h));
    }
    pen.fill_path(lines, BLUE);
    for y in [3.0, 7.0] {
        pen.frame(3.0, y, 5.0, 3.0, BLUE, None);
    }
}

/// Interface: a small ball joined to a larger one.
fn interface(pen: &mut Pen<'_>) {
    let line = 0x5A_5A5A;
    pen.fill(6.0, 7.0, 3.0, 1.0, line);
    pen.ellipse(1.0, 4.0, 6.0, 6.0, line, Some(WHITE));
    pen.ellipse(8.0, 3.0, 8.0, 8.0, line, Some(0xF0_E8FE));
}

/// Package: a folder with its tab on the left.
fn package(pen: &mut Pen<'_>) {
    let brown = 0xB0_7F40;
    let fill = 0xFD_F2ED;
    pen.frame(2.0, 1.0, 9.0, 4.0, brown, Some(fill));
    pen.frame(2.0, 4.0, 14.0, 9.0, brown, Some(fill));
}

/// Actor: a stick figure.
fn actor(pen: &mut Pen<'_>) {
    pen.ellipse(5.0, 1.0, 8.0, 8.0, 0x59_5857, None);
    pen.fill(6.0, 9.0, 7.0, 1.0, INK);
    pen.fill(9.0, 10.0, 1.0, 2.0, INK);
    pen.line(&[(7.0, 15.0), (9.0, 12.0), (11.0, 15.0)], INK, 1.0);
}

/// Use Case: an ellipse.
fn use_case(pen: &mut Pen<'_>) {
    pen.ellipse(1.0, 2.0, 15.0, 11.0, 0x70_8DC7, Some(0xE4_F2FF));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [TypeIcon; 13] = [
        TypeIcon::Class,
        TypeIcon::DataType,
        TypeIcon::Enumeration,
        TypeIcon::Signal,
        TypeIcon::Object,
        TypeIcon::Requirement,
        TypeIcon::Artifact,
        TypeIcon::Node,
        TypeIcon::Component,
        TypeIcon::Interface,
        TypeIcon::Package,
        TypeIcon::Actor,
        TypeIcon::UseCase,
    ];

    fn bounds(ops: &[DrawOp]) -> Rect {
        ops.iter()
            .filter_map(|op| match op {
                DrawOp::Fill { path, .. } => path.bounds(),
                DrawOp::Stroke { path, stroke } => {
                    path.bounds().map(|b| b.inflate(stroke.width / 2.0))
                }
                _ => None,
            })
            .reduce(|a, b| a.union(&b))
            .expect("the icon draws something")
    }

    #[test]
    fn fr_vis_137_every_contents_icon_stays_in_its_cell() {
        for icon in ALL {
            let mut ops = Vec::new();
            icon.draw(Point::new(10.0, 20.0), &mut ops);
            let b = bounds(&ops);
            let cell = Rect::new(10.0, 20.0, 16.0, 16.0);
            assert!(
                b.left() >= cell.left()
                    && b.top() >= cell.top()
                    && b.right() <= cell.right()
                    && b.bottom() <= cell.bottom(),
                "{icon:?} {b:?}"
            );
        }
    }

    #[test]
    fn fr_vis_156_the_corner_icons_have_their_measured_size() {
        let mut ops = Vec::new();
        artifact_icon(Point::new(0.0, 0.0), &mut ops);
        assert_eq!(bounds(&ops), Rect::new(0.0, 0.0, 12.0, 14.0));
        ops.clear();
        server_icon(Point::new(0.0, 0.0), &mut ops);
        assert_eq!(bounds(&ops), Rect::new(0.0, 0.0, 9.0, 14.0));
        ops.clear();
        subsystem_icon(Point::new(0.0, 0.0), &mut ops);
        assert_eq!(bounds(&ops), Rect::new(1.0, 0.0, 11.0, 17.0));
    }
}
