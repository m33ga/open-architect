//! SVG back end. Output is byte identical for the same display list: numbers
//! are printed with at most three decimals, ids are assigned in drawing
//! order, and nothing depends on time, locale or hash order.

use std::fmt::Write as _;

use oa_geom::{Path, PathEl};
use oa_notation::{Color, LineCap, LineJoin, Paint, Stroke};

use crate::display_list::{DisplayList, GlyphRun, Item};

/// How text is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SvgText {
    /// `<text>` elements with font family and size (FR-VIS-309).
    #[default]
    Text,
    /// Glyph outlines as paths, independent of installed fonts.
    Outlines,
}

/// SVG writer options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SvgOptions {
    /// Text output mode.
    pub text: SvgText,
}

/// Formats a number with at most three decimals, without trailing zeros
/// and without negative zero.
pub fn num(v: f64) -> String {
    let rounded = (v * 1000.0).round() / 1000.0;
    let rounded = if rounded == 0.0 || !rounded.is_finite() {
        0.0
    } else {
        rounded
    };
    let mut s = format!("{rounded:.3}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    s
}

/// SVG path data of a path.
pub fn path_data(path: &Path) -> String {
    let mut d = String::new();
    for el in path.elements() {
        if !d.is_empty() {
            d.push(' ');
        }
        match *el {
            PathEl::MoveTo(p) => {
                let _ = write!(d, "M{} {}", num(p.x), num(p.y));
            }
            PathEl::LineTo(p) => {
                let _ = write!(d, "L{} {}", num(p.x), num(p.y));
            }
            PathEl::QuadTo(c, p) => {
                let _ = write!(d, "Q{} {} {} {}", num(c.x), num(c.y), num(p.x), num(p.y));
            }
            PathEl::CubicTo(c1, c2, p) => {
                let _ = write!(
                    d,
                    "C{} {} {} {} {} {}",
                    num(c1.x),
                    num(c1.y),
                    num(c2.x),
                    num(c2.y),
                    num(p.x),
                    num(p.y)
                );
            }
            PathEl::Close => d.push('Z'),
        }
    }
    d
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

fn color_attrs(name: &str, c: Color) -> String {
    let rgb = Color { a: 255, ..c };
    if c.is_opaque() {
        format!(" {name}=\"{rgb}\"")
    } else {
        format!(
            " {name}=\"{rgb}\" {name}-opacity=\"{}\"",
            num(f64::from(c.a) / 255.0)
        )
    }
}

fn stroke_attrs(s: &Stroke) -> String {
    let mut a = String::from(" fill=\"none\"");
    a.push_str(&color_attrs("stroke", s.color));
    let _ = write!(a, " stroke-width=\"{}\"", num(s.width));
    if !s.dash.is_empty() {
        let dash: Vec<String> = s.dash.iter().map(|d| num(*d)).collect();
        let _ = write!(a, " stroke-dasharray=\"{}\"", dash.join(" "));
    }
    match s.cap {
        LineCap::Butt => {}
        LineCap::Round => a.push_str(" stroke-linecap=\"round\""),
        LineCap::Square => a.push_str(" stroke-linecap=\"square\""),
    }
    match s.join {
        LineJoin::Miter => a.push_str(" stroke-miterlimit=\"10\""),
        LineJoin::Round => a.push_str(" stroke-linejoin=\"round\""),
        LineJoin::Bevel => a.push_str(" stroke-linejoin=\"bevel\""),
    }
    a
}

/// Writes a display list as an SVG document.
#[expect(
    clippy::too_many_lines,
    reason = "one dispatch over the primitive kinds"
)]
pub fn to_svg(list: &DisplayList, options: &SvgOptions) -> String {
    let mut defs = String::new();
    let mut body = String::new();
    let mut gradient_count = 0usize;
    let mut clip_count = 0usize;
    let mut indent = 1usize;
    let pad = |n: usize| "  ".repeat(n);
    let outlines = options.text == SvgText::Outlines;
    if outlines {
        for (i, g) in list.glyphs.iter().enumerate() {
            let _ = writeln!(
                defs,
                "    <path id=\"g{i}\" d=\"{}\"/>",
                path_data(&g.outline.transform(oa_geom::Affine::scale(1000.0, 1000.0)))
            );
        }
    }
    for item in &list.items {
        match item {
            Item::Fill { path, paint } => {
                let fill = match paint {
                    Paint::Solid(c) => color_attrs("fill", *c),
                    Paint::LinearGradient { start, end, stops } => {
                        let id = format!("lg{gradient_count}");
                        gradient_count += 1;
                        let _ = writeln!(
                            defs,
                            "    <linearGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">",
                            num(start.x),
                            num(start.y),
                            num(end.x),
                            num(end.y)
                        );
                        for s in stops {
                            let _ = writeln!(
                                defs,
                                "      <stop offset=\"{}\"{}/>",
                                num(s.offset),
                                color_attrs("stop-color", s.color)
                            );
                        }
                        defs.push_str("    </linearGradient>\n");
                        format!(" fill=\"url(#{id})\"")
                    }
                };
                let _ = writeln!(
                    body,
                    "{}<path d=\"{}\"{fill}/>",
                    pad(indent),
                    path_data(path)
                );
            }
            Item::Stroke { path, stroke } => {
                let _ = writeln!(
                    body,
                    "{}<path d=\"{}\"{}/>",
                    pad(indent),
                    path_data(path),
                    stroke_attrs(stroke)
                );
            }
            Item::Glyphs(run) => glyph_run(&mut body, &pad(indent), run, outlines),
            Item::Image { rect, png_base64 } => {
                let _ = writeln!(
                    body,
                    "{}<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,{png_base64}\"/>",
                    pad(indent),
                    num(rect.left()),
                    num(rect.top()),
                    num(rect.width()),
                    num(rect.height())
                );
            }
            Item::PushClip { path } => {
                let id = format!("clip{clip_count}");
                clip_count += 1;
                let _ = writeln!(
                    defs,
                    "    <clipPath id=\"{id}\"><path d=\"{}\"/></clipPath>",
                    path_data(path)
                );
                let _ = writeln!(body, "{}<g clip-path=\"url(#{id})\">", pad(indent));
                indent += 1;
            }
            Item::BeginGroup { id } => {
                let _ = writeln!(body, "{}<g id=\"{}\">", pad(indent), escape(id));
                indent += 1;
            }
            Item::PopClip | Item::EndGroup => {
                indent = indent.saturating_sub(1).max(1);
                let _ = writeln!(body, "{}</g>", pad(indent));
            }
        }
    }
    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">",
        w = num(list.width),
        h = num(list.height)
    );
    if !list.antialias {
        svg.push_str("  <style>path{shape-rendering:crispEdges}</style>\n");
    }
    if !defs.is_empty() {
        svg.push_str("  <defs>\n");
        svg.push_str(&defs);
        svg.push_str("  </defs>\n");
    }
    let _ = writeln!(
        svg,
        "  <rect width=\"{}\" height=\"{}\"{}/>",
        num(list.width),
        num(list.height),
        color_attrs("fill", list.background)
    );
    svg.push_str(&body);
    svg.push_str("</svg>\n");
    svg
}

fn glyph_run(body: &mut String, pad: &str, run: &GlyphRun, outlines: bool) {
    if outlines {
        let _ = writeln!(body, "{pad}<g{}>", color_attrs("fill", run.color));
        let s = run.size / 1000.0;
        for g in &run.glyphs {
            let _ = writeln!(
                body,
                "{pad}  <use href=\"#g{}\" transform=\"translate({} {}) scale({})\"/>",
                g.glyph,
                num(run.origin.x + g.x),
                num(run.origin.y + g.y),
                num(s)
            );
        }
        let _ = writeln!(body, "{pad}</g>");
    } else {
        let mut attrs = format!(
            " x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"{}\"",
            num(run.origin.x),
            num(run.origin.y),
            escape(&run.family),
            num(run.size)
        );
        if run.bold {
            attrs.push_str(" font-weight=\"bold\"");
        }
        if run.italic {
            attrs.push_str(" font-style=\"italic\"");
        }
        attrs.push_str(&color_attrs("fill", run.color));
        let _ = writeln!(
            body,
            "{pad}<text{attrs} xml:space=\"preserve\">{}</text>",
            escape(&run.text)
        );
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::num;

    #[test]
    fn numbers_are_short_and_stable() {
        assert_eq!(num(1.0), "1");
        assert_eq!(num(0.5), "0.5");
        assert_eq!(num(-0.0001), "0");
        assert_eq!(num(1.23456), "1.235");
        assert_eq!(num(-2.5), "-2.5");
        assert_eq!(num(100.0), "100");
    }

    proptest! {
        #[test]
        fn formatted_numbers_parse_back_within_rounding(v in -1.0e6f64..1.0e6) {
            let parsed: f64 = num(v).parse().unwrap();
            prop_assert!((parsed - v).abs() <= 0.0005 + 1e-9);
        }
    }
}
