//! Word wrapping (FR-VIS-029).

use crate::{FontDb, TextStyle};

impl FontDb {
    /// Breaks `text` into lines no wider than `max_width` pixels.
    ///
    /// Explicit line breaks (`\n`, `\r\n`) always break. Within a paragraph,
    /// lines break at spaces only, like GDI `DrawText` with `DT_WORDBREAK`:
    /// a word is never broken, and a word wider than `max_width` stands on a
    /// line of its own, wider than `max_width`, for the caller to clip
    /// (`exampleofacommunicationdiagram.png` keeps `OrderSystem` whole in a
    /// box too narrow for it). Spaces at a break and at the start are
    /// dropped; other spaces are kept, several in a row too, as Enterprise
    /// Architect draws them.
    /// An empty paragraph gives an empty line.
    pub fn wrap(&self, text: &str, style: &TextStyle, max_width: f64) -> Vec<String> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            let paragraph = paragraph.strip_suffix('\r').unwrap_or(paragraph);
            self.wrap_paragraph(paragraph, style, max_width, &mut lines);
        }
        lines
    }

    fn wrap_paragraph(&self, text: &str, style: &TextStyle, max_width: f64, out: &mut Vec<String>) {
        // Each word with the spaces before it (none before the first).
        let mut words: Vec<(usize, &str)> = Vec::new();
        let mut gap = 0;
        for piece in text.split(' ') {
            if piece.is_empty() {
                gap += 1;
            } else {
                // The separator before a word counts once in the split.
                let spaces = if words.is_empty() { 0 } else { gap + 1 };
                words.push((spaces, piece));
                gap = 0;
            }
        }
        if words.is_empty() {
            out.push(String::new());
            return;
        }
        let mut line = String::new();
        for (spaces, word) in words {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line}{}{word}", " ".repeat(spaces))
            };
            if self.measure(&candidate, style) <= max_width + 1e-9 {
                line = candidate;
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            word.clone_into(&mut line);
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
    fn repeated_spaces_are_kept_within_a_line() {
        let db = FontDb::bundled();
        let style = TextStyle::default();
        assert_eq!(db.wrap("a  b   c", &style, 500.0), vec!["a  b   c"]);
        let width = db.measure("aaaa", &style);
        assert_eq!(
            db.wrap("aaaa   bbbb", &style, width + 1.0),
            vec!["aaaa", "bbbb"]
        );
    }

    #[test]
    fn explicit_breaks_and_empty_paragraphs_are_kept() {
        let db = FontDb::bundled();
        let lines = db.wrap("a\r\n\nb", &TextStyle::default(), 500.0);
        assert_eq!(lines, vec!["a", "", "b"]);
    }

    #[test]
    fn fr_vis_029_long_words_are_never_broken() {
        let db = FontDb::bundled();
        let style = TextStyle::default();
        let lines = db.wrap("Supercalifragilistic", &style, 30.0);
        assert_eq!(lines, vec!["Supercalifragilistic"]);
        let lines = db.wrap("a Supercalifragilistic b", &style, 30.0);
        assert_eq!(lines, vec!["a", "Supercalifragilistic", "b"]);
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
                // Only a line holding a single word may be too wide.
                prop_assert!(db.measure(line, &style) <= width + 1e-6 || !line.contains(' '));
            }
            // Words are kept whole and in order.
            let rejoined: Vec<&str> = lines.iter().flat_map(|l| l.split(' ')).filter(|w| !w.is_empty()).collect();
            let original: Vec<&str> = text.split(' ').filter(|w| !w.is_empty()).collect();
            prop_assert_eq!(rejoined, original);
        }
    }
}
