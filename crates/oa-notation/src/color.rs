//! Colours.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// An 8-bit sRGB colour with alpha. Serialized as `#RRGGBB`, or `#RRGGBBAA`
/// when not opaque.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Alpha; 255 is opaque.
    pub a: u8,
}

impl Color {
    /// Opaque black.
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    /// Opaque white.
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    /// Fully transparent black.
    pub const TRANSPARENT: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    /// An opaque colour.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// An opaque colour from `0xRRGGBB`.
    pub const fn hex(value: u32) -> Self {
        let [_, r, g, b] = value.to_be_bytes();
        Self::rgb(r, g, b)
    }

    /// Interpolates per channel in RGB space and quantizes to 8 bits
    /// (FR-VIS-063); `t = 0` is `self`.
    #[must_use]
    pub fn lerp(self, other: Self, t: f64) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| {
            let v = f64::from(a) + (f64::from(b) - f64::from(a)) * t;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "value is clamped to 0..=255"
            )]
            let out = v.round().clamp(0.0, 255.0) as u8;
            out
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
            a: mix(self.a, other.a),
        }
    }

    /// Lowers the HSL lightness by `amount` (0 to 1), keeping hue and
    /// saturation. Enterprise Architect ends element gradients at the fill
    /// darkened so (FR-VIS-058).
    #[must_use]
    pub fn darken(self, amount: f64) -> Self {
        let [r, g, b] = [self.r, self.g, self.b].map(|c| f64::from(c) / 255.0);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let l = f64::midpoint(max, min);
        let d = max - min;
        let (h, s) = if d == 0.0 {
            (0.0, 0.0)
        } else {
            let s = if l > 0.5 {
                d / (2.0 - max - min)
            } else {
                d / (max + min)
            };
            let h = if (max - r).abs() < f64::EPSILON {
                (g - b) / d + if g < b { 6.0 } else { 0.0 }
            } else if (max - g).abs() < f64::EPSILON {
                (b - r) / d + 2.0
            } else {
                (r - g) / d + 4.0
            };
            (h / 6.0, s)
        };
        let l = (l - amount).clamp(0.0, 1.0);
        let q = if l < 0.5 {
            l * (1.0 + s)
        } else {
            l + s - l * s
        };
        let p = 2.0 * l - q;
        let channel = |t: f64| {
            let t = t.rem_euclid(1.0);
            let v = if t < 1.0 / 6.0 {
                p + (q - p) * 6.0 * t
            } else if t < 0.5 {
                q
            } else if t < 2.0 / 3.0 {
                p + (q - p) * (2.0 / 3.0 - t) * 6.0
            } else {
                p
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "value is clamped to 0..=255"
            )]
            let out = (v * 255.0).round().clamp(0.0, 255.0) as u8;
            out
        };
        Self {
            r: channel(h + 1.0 / 3.0),
            g: channel(h),
            b: channel(h - 1.0 / 3.0),
            ..self
        }
    }

    /// Adds `delta` to each colour channel, clamped to 0..=255.
    #[must_use]
    pub fn offset(self, delta: i16) -> Self {
        let f = |c: u8| u8::try_from((i16::from(c) + delta).clamp(0, 255)).unwrap_or(u8::MAX);
        Self {
            r: f(self.r),
            g: f(self.g),
            b: f(self.b),
            a: self.a,
        }
    }

    /// Multiplies each colour channel by `factor` (darkens below 1).
    #[must_use]
    pub fn scale(self, factor: f64) -> Self {
        let f = |c: u8| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "value is clamped to 0..=255"
            )]
            let out = (f64::from(c) * factor).round().clamp(0.0, 255.0) as u8;
            out
        };
        Self {
            r: f(self.r),
            g: f(self.g),
            b: f(self.b),
            a: self.a,
        }
    }

    /// `true` when fully opaque.
    pub const fn is_opaque(self) -> bool {
        self.a == 255
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_opaque() {
            write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            write!(
                f,
                "#{:02X}{:02X}{:02X}{:02X}",
                self.r, self.g, self.b, self.a
            )
        }
    }
}

/// An error parsing a colour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseColorError(String);

impl fmt::Display for ParseColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid colour `{}`, expected #RRGGBB or #RRGGBBAA",
            self.0
        )
    }
}

impl std::error::Error for ParseColorError {}

impl FromStr for Color {
    type Err = ParseColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || ParseColorError(s.to_owned());
        let hex = s.strip_prefix('#').ok_or_else(err)?;
        if !(hex.len() == 6 || hex.len() == 8) || !hex.is_ascii() {
            return Err(err());
        }
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| err());
        Ok(Self {
            r: byte(0)?,
            g: byte(2)?,
            b: byte(4)?,
            a: if hex.len() == 8 { byte(6)? } else { 255 },
        })
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Color;

    #[test]
    fn darken_lowers_the_hsl_lightness() {
        // End colours of Enterprise Architect's gradients for user fills
        // (`docs/research/vis-measurements.md`, "Default appearance").
        for (fill, end) in [
            (0xFC_F2E3, 0xF9_E3C3),
            (0xFF_0000, 0xDB_0000),
            (0x80_8080, 0x6E_6E6E),
            (0xFF_FFFF, 0xED_EDED),
        ] {
            assert_eq!(Color::hex(fill).darken(0.07), Color::hex(end), "{fill:06X}");
        }
        assert_eq!(Color::BLACK.darken(0.07), Color::BLACK);
        // Node faces (FR-VIS-160).
        assert_eq!(Color::hex(0xFC_F2E3).offset(35), Color::WHITE);
        assert_eq!(Color::hex(0xFC_F2E3).offset(-35), Color::hex(0xD9_CFC0));
    }

    #[test]
    fn parses_and_prints_hex() {
        let c: Color = "#9a8484".parse().unwrap();
        assert_eq!(c, Color::hex(0x9A_8484));
        assert_eq!(c.to_string(), "#9A8484");
        let t: Color = "#00000080".parse().unwrap();
        assert_eq!(t.to_string(), "#00000080");
        assert!("9A8484".parse::<Color>().is_err());
        assert!("#12345".parse::<Color>().is_err());
    }

    #[test]
    fn fr_vis_063_lerp_quantizes_per_channel() {
        let a = Color::hex(0xFD_FAF7);
        let b = Color::hex(0xF6_EADE);
        assert_eq!(a.lerp(b, 0.0), a);
        assert_eq!(a.lerp(b, 1.0), b);
        assert_eq!(a.lerp(b, 0.5), Color::rgb(250, 242, 235));
    }

    proptest! {
        #[test]
        fn serde_round_trips(r: u8, g: u8, b: u8, a: u8) {
            let c = Color { r, g, b, a };
            let json = serde_json::to_string(&c).unwrap();
            let back: Color = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(back, c);
        }
    }
}
