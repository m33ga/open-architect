//! The `key=value;` list used by most EA style strings.
//!
//! EA stores many settings as a separator terminated list of `key=value`
//! pairs (`ObjectStyle`, diagram `PDATA` and `StyleEx`, link `Style`, the
//! point part of link `Geometry`, connector end styles and more). Files in
//! the wild contain duplicate keys, keys with leading spaces, pieces without
//! `=` and missing trailing separators, so [`KvList`] stores the string as
//! the exact sequence of its pieces. Writing it back reproduces the input
//! byte for byte, and unknown keys keep their position (FR-REPO-144).

use std::fmt;

use serde::{Deserialize, Serialize};

/// One piece between two separators.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    /// `key=value`, split at the first `=`.
    Pair { key: String, value: String },
    /// A piece without `=`, including the empty piece after a trailing
    /// separator.
    Raw(String),
}

/// An order preserving, byte exact `key=value` list.
///
/// Lookups trim surrounding white space from keys and return the first
/// occurrence, which is the one EA honours (for example the first `DUID` of
/// an `ObjectStyle` is the one link `SOID`/`EOID` values refer to).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KvList {
    separator: char,
    pieces: Vec<Piece>,
}

impl KvList {
    /// An empty list using `separator` (usually `;`, `:` inside label slots).
    pub fn new(separator: char) -> Self {
        Self {
            separator,
            pieces: Vec::new(),
        }
    }

    /// Parses `text` with `;` as separator.
    pub fn parse(text: &str) -> Self {
        Self::parse_with(text, ';')
    }

    /// Parses `text` with the given separator. Never fails: every input
    /// round trips through [`fmt::Display`].
    pub fn parse_with(text: &str, separator: char) -> Self {
        if text.is_empty() {
            return Self::new(separator);
        }
        let pieces = text
            .split(separator)
            .map(|piece| match piece.split_once('=') {
                Some((key, value)) => Piece::Pair {
                    key: key.to_owned(),
                    value: value.to_owned(),
                },
                None => Piece::Raw(piece.to_owned()),
            })
            .collect();
        Self { separator, pieces }
    }

    /// The separator this list was parsed or created with.
    pub fn separator(&self) -> char {
        self.separator
    }

    /// Returns `true` when the list holds no pieces at all.
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    /// Value of the first entry whose trimmed key equals `key`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.pieces.iter().find_map(|piece| match piece {
            Piece::Pair { key: k, value } if k.trim() == key => Some(value.as_str()),
            _ => None,
        })
    }

    /// Value of `key` parsed as an integer.
    pub fn get_int(&self, key: &str) -> Option<i64> {
        self.get(key).and_then(|v| v.trim().parse().ok())
    }

    /// Value of `key` as a flag: `1` and `true` are true, everything else
    /// that is present is false.
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key)
            .map(|v| matches!(v.trim(), "1" | "true" | "True" | "TRUE"))
    }

    /// Every `(key, value)` pair in order, keys as written.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.pieces.iter().filter_map(|piece| match piece {
            Piece::Pair { key, value } => Some((key.as_str(), value.as_str())),
            Piece::Raw(_) => None,
        })
    }

    /// Sets the first entry named `key` to `value`, or appends a new entry
    /// at the end (before a trailing separator). Other pieces are untouched.
    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        let value = value.into();
        for piece in &mut self.pieces {
            if let Piece::Pair { key: k, value: v } = piece
                && k.trim() == key
            {
                *v = value;
                return;
            }
        }
        let pair = Piece::Pair {
            key: key.to_owned(),
            value,
        };
        if self.pieces.is_empty() {
            // A fresh list is written in EA's terminated form `k=v;`.
            self.pieces.push(pair);
            self.pieces.push(Piece::Raw(String::new()));
            return;
        }
        let at = match self.pieces.last() {
            Some(Piece::Raw(last)) if last.is_empty() => self.pieces.len() - 1,
            _ => self.pieces.len(),
        };
        if at == self.pieces.len() {
            // The input had no trailing separator; keep it that way.
            self.pieces.push(pair);
        } else {
            self.pieces.insert(at, pair);
        }
    }

    /// Removes every entry named `key`. Returns `true` when one was removed.
    pub fn remove(&mut self, key: &str) -> bool {
        let before = self.pieces.len();
        self.pieces
            .retain(|piece| !matches!(piece, Piece::Pair { key: k, .. } if k.trim() == key));
        if self.pieces.len() == 1 && self.pieces[0] == Piece::Raw(String::new()) {
            self.pieces.clear();
        }
        self.pieces.len() != before
    }
}

impl Default for KvList {
    fn default() -> Self {
        Self::new(';')
    }
}

impl fmt::Display for KvList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for piece in &self.pieces {
            if !first {
                write!(f, "{}", self.separator)?;
            }
            first = false;
            match piece {
                Piece::Pair { key, value } => write!(f, "{key}={value}")?,
                Piece::Raw(raw) => f.write_str(raw)?,
            }
        }
        Ok(())
    }
}

impl Serialize for KvList {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for KvList {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Ok(Self::parse(&text))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::KvList;

    #[test]
    fn reads_first_occurrence_with_trimmed_keys() {
        let style = KvList::parse(" DUID=074A393A;NSL=0;BCol=-1;DUID=352153E6;");
        assert_eq!(style.get("DUID"), Some("074A393A"));
        assert_eq!(style.get_int("BCol"), Some(-1));
        assert_eq!(style.get("Missing"), None);
    }

    #[test]
    fn values_keep_nested_equals_signs() {
        let props = KvList::parse("DGS=On=0:CNT=8:;AR=0;");
        assert_eq!(props.get("DGS"), Some("On=0:CNT=8:"));
    }

    #[test]
    fn set_replaces_in_place_and_appends_before_the_terminator() {
        let mut style = KvList::parse("Mode=3;EOID=A;SOID=B;");
        style.set("EOID", "C");
        style.set("Color", "255");
        assert_eq!(style.to_string(), "Mode=3;EOID=C;SOID=B;Color=255;");
    }

    #[test]
    fn set_on_an_empty_list_writes_the_terminated_form() {
        let mut style = KvList::default();
        style.set("DUID", "0000ABCD");
        assert_eq!(style.to_string(), "DUID=0000ABCD;");
    }

    #[test]
    fn set_keeps_a_missing_terminator_missing() {
        let mut style = KvList::parse("a=1;b=2");
        style.set("c", "3");
        assert_eq!(style.to_string(), "a=1;b=2;c=3");
    }

    #[test]
    fn remove_drops_every_occurrence() {
        let mut style = KvList::parse("a=1;b=2;a=3;");
        assert!(style.remove("a"));
        assert_eq!(style.to_string(), "b=2;");
        assert!(style.remove("b"));
        assert_eq!(style.to_string(), "");
    }

    #[test]
    fn colon_separated_label_slots_parse() {
        let label = KvList::parse_with("CX=50:CY=16:OX=0:", ':');
        assert_eq!(label.get_int("CY"), Some(16));
        assert_eq!(label.to_string(), "CX=50:CY=16:OX=0:");
    }

    proptest! {
        /// FR-REPO-144: any style string survives a parse and write unchanged.
        #[test]
        fn any_string_round_trips(text in ".*") {
            prop_assert_eq!(KvList::parse(&text).to_string(), text);
        }

        #[test]
        fn key_value_strings_round_trip(
            pairs in proptest::collection::vec(("[A-Za-z .]{0,6}", "[^;]{0,8}"), 0..8),
            terminated in any::<bool>(),
        ) {
            let mut text = pairs.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(";");
            if terminated && !text.is_empty() { text.push(';'); }
            prop_assert_eq!(KvList::parse(&text).to_string(), text);
        }
    }
}
