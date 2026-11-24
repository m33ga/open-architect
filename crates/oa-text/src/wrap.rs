//! Word wrapping (FR-VIS-029).

use crate::{FontDb, TextStyle};

impl FontDb {
    /// Breaks `text` into lines no wider than `max_width` pixels.
    ///
    /// Explicit line breaks (`\n`, `\r\n`) always break. Within a paragraph,
    /// lines break at spaces; a single word is broken between characters only
    /// when it is wider than `max_width` on its own. Spaces at a break are
    /// dropped. An empty paragraph gives an empty line.
    pub fn wrap(&self, text: &str, style: &TextStyle, max_width: f64) -> Vec<String> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            let paragraph = paragraph.strip_suffix('\r').unwrap_or(paragraph);
            self.wrap_paragraph(paragraph, style, max_width, &mut lines);
        }
        lines
    }

    fn wrap_paragraph(&self, text: &str, style: &TextStyle, max_width: f64, out: &mut Vec<String>) {
        let words: Vec<&str> = text.split(' ').filter(|w| !w.is_empty()).collect();
        if words.is_empty() {
            out.push(String::new());
            return;
        }
        let mut line = String::new();
        for word in words {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if self.measure(&candidate, style) <= max_width + 1e-9 {
                line = candidate;
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            if self.measure(word, style) <= max_width + 1e-9 {
                word.clone_into(&mut line);
            } else {
                // Break the long word between characters.
                for ch in word.chars() {
                    let mut next = line.clone();
                    next.push(ch);
                    if !line.is_empty() && self.measure(&next, style) > max_width + 1e-9 {
                        out.push(std::mem::take(&mut line));
                        line.push(ch);
                    } else {
                        line = next;
                    }
                }
            }
        }
        if !line.is_empty() {
            out.push(line);
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use crate::{FontDb, TextStyle};

    #[test]
    fn fr_vis_029_wraps_at_word_boundaries() {
        let db = FontDb::bundled();
        let style = TextStyle::new("Calibri", 9.0).with_bold(true);
        let text = "REQ011 - Manage User Accounts";
        let width = db.measure("REQ011 - Manage", &style);
        let lines = db.wrap(text, &style, width + 1.0);
        assert_eq!(lines, vec!["REQ011 - Manage", "User Accounts"]);
    }

    #[test]
    fn explicit_breaks_and_empty_paragraphs_are_kept() {
        let db = FontDb::bundled();
        let lines = db.wrap("a\r\n\nb", &TextStyle::default(), 500.0);
        assert_eq!(lines, vec!["a", "", "b"]);
    }

    #[test]
    fn long_word_is_broken_between_characters() {
        let db = FontDb::bundled();
        let style = TextStyle::default();
        let lines = db.wrap("Supercalifragilistic", &style, 30.0);
        assert!(lines.len() > 1);
        assert_eq!(lines.concat(), "Supercalifragilistic");
    }

    proptest! {
        #[test]
        fn wrapped_lines_fit_and_keep_all_words(
            words in proptest::collection::vec("[a-z]{1,8}", 0..20),
            width in 40.0f64..300.0,
        ) {
            let db = FontDb::bundled();
            let style = TextStyle::default();
            let text = words.join(" ");
            let lines = db.wrap(&text, &style, width);
            for line in &lines {
                prop_assert!(db.measure(line, &style) <= width + 1e-6);
            }
            let rejoined: String = lines.join(" ").split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
            // Words may be split between lines but no characters are lost.
            prop_assert_eq!(rejoined.replace(' ', ""), text.replace(' ', ""));
        }
    }
}
