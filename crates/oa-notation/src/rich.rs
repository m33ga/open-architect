//! Formatted notes: the HTML-like markup the baseline stores in notes
//! fields (`<b>`, `<i>`, `<u>`, `<font color="...">`, `<sup>`, `<sub>`,
//! `<ul>`, `<ol>`, `<li>`, character entities), as paragraphs of styled
//! spans (FR-VIS-189). Line breaks are stored as line breaks: Enterprise
//! Architect 17.2 shows `<br>` and `<br/>` as text, and so does this
//! parser.
//!
//! The tags are observed in the sample files (`ea-idl_nafv4.qea` "This is
//! formatted note." with bulleted and numbered lists, `pymdg_sample.qea`
//! bold underlined headings and superscript numbers). How lists are laid
//! out is measured in Enterprise Architect 17.2's images; how superscripts
//! are raised is inferred.

use serde::{Deserialize, Serialize};

use crate::Color;

/// A run of text in one style.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RichSpan {
    /// The text.
    pub text: String,
    /// Bold.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bold: bool,
    /// Italic.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub italic: bool,
    /// Underlined.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub underline: bool,
    /// Raised (superscript, positive) or lowered (subscript, negative).
    #[serde(skip_serializing_if = "is_zero")]
    pub shift: i8,
    /// Colour from a `<font color>` tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde predicate")]
fn is_zero(v: &i8) -> bool {
    *v == 0
}

/// A paragraph: one line of the notes, or one list item.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RichParagraph {
    /// List nesting depth, 0 outside lists.
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub depth: u8,
    /// The list marker: a bullet or the item number with a period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marker: Option<String>,
    /// The styled runs.
    pub spans: Vec<RichSpan>,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde predicate")]
fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

impl RichParagraph {
    /// The paragraph's text without styles.
    pub fn plain(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }
}

/// `true` when `text` holds formatting markup worth keeping.
pub fn has_markup(text: &str) -> bool {
    parse_rich(text).iter().any(|p| {
        p.marker.is_some()
            || p.spans
                .iter()
                .any(|s| s.bold || s.italic || s.underline || s.shift != 0 || s.color.is_some())
    })
}

#[derive(Clone, Copy, Default)]
struct State {
    bold: u8,
    italic: u8,
    underline: u8,
    shift: i8,
}

enum List {
    Bullets,
    Numbers(u32),
}

/// A piece of formatted notes.
enum Token<'a> {
    Text(&'a str),
    Break,
    Tag {
        name: String,
        closing: bool,
        body: &'a str,
    },
}

/// `true` for the tags that only structure lists.
fn is_list_tag(t: &Token<'_>) -> bool {
    matches!(t, Token::Tag { name, .. } if matches!(name.as_str(), "ul" | "ol" | "li"))
}

fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let stop = rest.find(['<', '\n']).unwrap_or(rest.len());
        if stop > 0 {
            out.push(Token::Text(&rest[..stop]));
            rest = &rest[stop..];
            continue;
        }
        if let Some(after) = rest.strip_prefix('\n') {
            out.push(Token::Break);
            rest = after;
            continue;
        }
        // At a '<'.
        let opens = rest[1..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '/');
        if let Some(end) = rest.find('>').filter(|_| opens) {
            let raw = rest[1..end].trim();
            if is_break_tag(raw) {
                out.push(Token::Text(&rest[..=end]));
                rest = &rest[end + 1..];
                continue;
            }
            let closing = raw.starts_with('/');
            let body = raw.trim_start_matches('/').trim_end_matches('/').trim();
            let name = body
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase();
            out.push(Token::Tag {
                name,
                closing,
                body,
            });
            rest = &rest[end + 1..];
        } else {
            out.push(Token::Text("<"));
            rest = &rest[1..];
        }
    }
    out
}

/// Parses formatted notes into paragraphs. Unknown tags are dropped, a `<`
/// that does not open a tag is text, and line breaks start paragraphs;
/// line breaks and indentation around list tags only lay out the markup.
#[expect(clippy::too_many_lines, reason = "one pass over the tokens")]
pub fn parse_rich(markup: &str) -> Vec<RichParagraph> {
    let text = markup.replace("\r\n", "\n").replace('\r', "\n");
    let all = tokens(&text);
    // Drop breaks and blank text next to list tags (looking past other
    // blank pieces).
    let blank = |t: &Token<'_>| match t {
        Token::Break => true,
        Token::Text(s) => s.trim().is_empty(),
        Token::Tag { .. } => false,
    };
    let near_list = |i: usize| {
        let before = all[..i].iter().rev().find(|t| !blank(t));
        let after = all[i + 1..].iter().find(|t| !blank(t));
        before.is_some_and(is_list_tag) || after.is_some_and(is_list_tag)
    };
    let kept: Vec<&Token<'_>> = all
        .iter()
        .enumerate()
        .filter(|&(i, t)| !(blank(t) && near_list(i)))
        .map(|(_, t)| t)
        .collect();

    let mut out = vec![RichParagraph::default()];
    let mut state = State::default();
    let mut colors: Vec<Option<Color>> = Vec::new();
    let mut lists: Vec<List> = Vec::new();
    // A list ended: the next text starts a new paragraph.
    let mut pending = false;
    for t in kept {
        match t {
            Token::Text(s) => {
                if pending {
                    out.push(RichParagraph {
                        depth: depth(&lists),
                        ..RichParagraph::default()
                    });
                    pending = false;
                }
                let span = RichSpan {
                    text: decode_entities(s),
                    bold: state.bold > 0,
                    italic: state.italic > 0,
                    underline: state.underline > 0,
                    shift: state.shift,
                    color: colors.last().copied().flatten(),
                };
                let Some(p) = out.last_mut() else { continue };
                match p.spans.last_mut() {
                    Some(last)
                        if (
                            last.bold,
                            last.italic,
                            last.underline,
                            last.shift,
                            last.color,
                        ) == (
                            span.bold,
                            span.italic,
                            span.underline,
                            span.shift,
                            span.color,
                        ) =>
                    {
                        last.text.push_str(&span.text);
                    }
                    _ => p.spans.push(span),
                }
            }
            Token::Break => {
                out.push(RichParagraph {
                    depth: depth(&lists),
                    ..RichParagraph::default()
                });
                pending = false;
            }
            Token::Tag {
                name,
                closing,
                body,
            } => {
                let closing = *closing;
                let step = |v: &mut u8| {
                    *v = if closing {
                        v.saturating_sub(1)
                    } else {
                        v.saturating_add(1)
                    };
                };
                match name.as_str() {
                    "b" | "strong" => step(&mut state.bold),
                    "i" | "em" => step(&mut state.italic),
                    "u" => step(&mut state.underline),
                    "sup" => state.shift = i8::from(!closing),
                    "sub" => state.shift = if closing { 0 } else { -1 },
                    "font" if closing => {
                        colors.pop();
                    }
                    "font" => {
                        let inherited = colors.last().copied().flatten();
                        colors.push(font_color(body).or(inherited));
                    }
                    "ul" | "ol" if closing => {
                        lists.pop();
                        pending = true;
                    }
                    "ul" => lists.push(List::Bullets),
                    "ol" => lists.push(List::Numbers(0)),
                    "li" if closing => pending = true,
                    "li" => {
                        let marker = match lists.last_mut() {
                            Some(List::Numbers(n)) => {
                                *n += 1;
                                format!("{n}.")
                            }
                            _ => "\u{2022}".to_owned(),
                        };
                        let last_empty = out
                            .last()
                            .is_some_and(|p| p.spans.is_empty() && p.marker.is_none());
                        if last_empty && out.len() > 1 {
                            out.pop();
                        }
                        out.push(RichParagraph {
                            depth: depth(&lists).max(1),
                            marker: Some(marker),
                            spans: Vec::new(),
                        });
                        pending = false;
                    }
                    _ => {}
                }
            }
        }
    }
    while out.len() > 1
        && out
            .last()
            .is_some_and(|p| p.spans.is_empty() && p.marker.is_none())
    {
        out.pop();
    }
    out
}

/// `true` for `br`, `br/` and `/br` in any case.
fn is_break_tag(raw: &str) -> bool {
    raw.trim_matches('/').trim().eq_ignore_ascii_case("br")
}

fn depth(lists: &[List]) -> u8 {
    u8::try_from(lists.len()).unwrap_or(u8::MAX)
}

/// The colour of a `font` tag body: `color="#rrggbb"`.
fn font_color(body: &str) -> Option<Color> {
    let lower = body.to_ascii_lowercase();
    let at = lower.find("color")?;
    let value = body[at + 5..]
        .trim_start()
        .strip_prefix('=')?
        .trim()
        .trim_matches(|c| c == '"' || c == '\'');
    let hex = value.split(['"', '\'', ' ']).next()?.strip_prefix('#')?;
    u32::from_str_radix(hex, 16)
        .ok()
        .filter(|_| hex.len() == 6)
        .map(Color::hex)
}

/// Decodes the character entities the baseline writes.
fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let decoded = after.find(';').filter(|&end| end <= 10).and_then(|end| {
            let name = &after[1..end];
            let ch = match name {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{a0}'),
                _ => name
                    .strip_prefix("#x")
                    .or_else(|| name.strip_prefix("#X"))
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                    .and_then(char::from_u32),
            }?;
            Some((ch, end))
        });
        if let Some((ch, end)) = decoded {
            out.push(ch);
            rest = &after[end + 1..];
        } else {
            out.push('&');
            rest = &after[1..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::{RichParagraph, has_markup, parse_rich};
    use crate::Color;

    /// FR-VIS-189: the formatted note of `ea-idl_nafv4.qea`.
    #[test]
    fn fr_vis_189_lists_become_marked_paragraphs() {
        let p = parse_rich(
            "This is formatted note.\r\nWe have bullets:\r\n<ul>\r\n\t<li>one </li>\r\n\t<li>two</li>\r\n</ul>\r\nEnumeration\r\n<ol>\r\n\t<li>one</li>\r\n\t<li>two</li>\r\n</ol>",
        );
        let plain: Vec<(u8, Option<&str>, String)> = p
            .iter()
            .map(|q| (q.depth, q.marker.as_deref(), q.plain()))
            .collect();
        assert_eq!(
            plain,
            vec![
                (0, None, "This is formatted note.".to_owned()),
                (0, None, "We have bullets:".to_owned()),
                (1, Some("\u{2022}"), "one ".to_owned()),
                (1, Some("\u{2022}"), "two".to_owned()),
                (0, None, "Enumeration".to_owned()),
                (1, Some("1."), "one".to_owned()),
                (1, Some("2."), "two".to_owned()),
            ]
        );
    }

    #[test]
    fn styles_colours_and_entities() {
        let p = parse_rich(
            "<b><u>Basic Path</u></b>\r\n<sup>1</sup> When &amp; <font color=\"#ff0000\">red</font> 3 < 4",
        );
        assert_eq!(p.len(), 2);
        let head = &p[0].spans[0];
        assert!(head.bold && head.underline && head.text == "Basic Path");
        assert_eq!(p[1].spans[0].shift, 1);
        assert_eq!(p[1].spans[1].text, " When & ");
        assert_eq!(p[1].spans[2].color, Some(Color::hex(0xFF_0000)));
        assert_eq!(p[1].spans[3].text, " 3 < 4");
        assert!(has_markup("<b>x</b>"));
        assert!(!has_markup("plain\r\ntext &amp; more"));
    }

    /// FR-VIS-189: Enterprise Architect 17.2 shows break tags as text.
    #[test]
    fn fr_vis_189_break_tags_stay_text() {
        let p = parse_rich("one<br/>two<BR>three\r\n<b>four</b>");
        let plain: Vec<String> = p.iter().map(RichParagraph::plain).collect();
        assert_eq!(plain, ["one<br/>two<BR>three", "four"]);
        assert!(!has_markup("a<br>b"));
    }
}
