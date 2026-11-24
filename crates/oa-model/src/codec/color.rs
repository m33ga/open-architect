//! Windows `COLORREF` colour integers.
//!
//! EA stores colours as `R + 256 * G + 65536 * B` (byte order blue, green,
//! red) and uses `-1` for "use the default colour" (research section 13.3).
//! Values outside both ranges (for example system colour flags) are kept as
//! written.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A colour as EA stores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Colorref(pub i64);

impl Colorref {
    /// The "use the default colour" marker, `-1`.
    pub const DEFAULT: Self = Self(-1);

    /// The colour with the given red, green and blue components.
    pub const fn from_rgb(red: u8, green: u8, blue: u8) -> Self {
        Self(red as i64 + ((green as i64) << 8) + ((blue as i64) << 16))
    }

    /// `true` for the default marker.
    pub const fn is_default(self) -> bool {
        self.0 == -1
    }

    /// The `(red, green, blue)` components, or `None` for the default marker
    /// and values outside the 24 bit range.
    #[expect(
        clippy::cast_sign_loss,
        reason = "each component is masked to eight bits first"
    )]
    pub const fn rgb(self) -> Option<(u8, u8, u8)> {
        if self.0 < 0 || self.0 > 0x00FF_FFFF {
            return None;
        }
        Some((
            (self.0 & 0xFF) as u8,
            ((self.0 >> 8) & 0xFF) as u8,
            ((self.0 >> 16) & 0xFF) as u8,
        ))
    }

    /// The colour as `#rrggbb`, or `None` when it has no RGB value.
    pub fn to_hex(self) -> Option<String> {
        self.rgb()
            .map(|(r, g, b)| format!("#{r:02x}{g:02x}{b:02x}"))
    }

    /// Parses `#rrggbb`.
    pub fn from_hex(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#')?;
        if hex.len() != 6 {
            return None;
        }
        let value = u32::from_str_radix(hex, 16).ok()?;
        let [_, r, g, b] = value.to_be_bytes();
        Some(Self::from_rgb(r, g, b))
    }
}

impl Default for Colorref {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl fmt::Display for Colorref {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Colorref;

    #[test]
    fn decodes_bgr_byte_order() {
        assert_eq!(Colorref(255).rgb(), Some((255, 0, 0)));
        assert_eq!(Colorref(65535).rgb(), Some((255, 255, 0)));
        // The research notes give this value as 0xBCC0C6; it is 0xBCC1C6.
        assert_eq!(Colorref(12_370_374).rgb(), Some((198, 193, 188)));
    }

    #[test]
    fn default_marker_has_no_rgb() {
        assert!(Colorref::DEFAULT.is_default());
        assert_eq!(Colorref::DEFAULT.rgb(), None);
        assert_eq!(Colorref::DEFAULT.to_string(), "-1");
    }

    #[test]
    fn hex_round_trip() {
        let c = Colorref::from_hex("#c6c1bc").unwrap();
        assert_eq!(c, Colorref(12_370_374));
        assert_eq!(c.to_hex().as_deref(), Some("#c6c1bc"));
        assert_eq!(Colorref::from_hex("c6c0bc"), None);
    }

    proptest! {
        #[test]
        fn rgb_round_trips(r in any::<u8>(), g in any::<u8>(), b in any::<u8>()) {
            prop_assert_eq!(Colorref::from_rgb(r, g, b).rgb(), Some((r, g, b)));
        }
    }
}
