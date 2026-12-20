//! The colour value: channels, alpha and canonical formatting.

use std::fmt;
use std::str::FromStr;

use crate::error::ParseError;

/// An sRGB colour with straight (non-premultiplied) alpha.
///
/// Alpha is stored as `u8` on purpose: equality and formatting have to be exact,
/// and an `f32` alpha makes `0.5` print as `0.501…` after a round trip.
///
/// `Display` prints `#rrggbb` for an opaque colour and `#rrggbbaa` otherwise;
/// equality compares the stored channels, not the spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

impl Color {
    /// Opaque black.
    pub const BLACK: Color = Color {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };

    /// Opaque white.
    pub const WHITE: Color = Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };

    /// An opaque colour.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b, a: 255 }
    }

    /// The same colour with a different 8-bit alpha channel.
    ///
    /// ```
    /// use tokens_color::Color;
    ///
    /// let half = Color::new(0, 0, 0).with_alpha(128);
    /// assert_eq!(half.channels(), [0, 0, 0, 128]);
    /// ```
    pub const fn with_alpha(self, a: u8) -> Self {
        Color { a, ..self }
    }

    /// The channels, alpha included.
    ///
    /// ```
    /// use tokens_color::Color;
    ///
    /// assert_eq!(Color::new(12, 34, 56).channels(), [12, 34, 56, 255]);
    /// ```
    pub const fn channels(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// Alpha as a fraction, for readers that expect `0.0..=1.0`.
    ///
    /// ```
    /// use tokens_color::Color;
    ///
    /// assert_eq!(Color::new(0, 0, 0).alpha(), 1.0);
    /// assert!((Color::new(0, 0, 0).with_alpha(128).alpha() - 0.5019).abs() < 0.001);
    /// ```
    pub fn alpha(self) -> f32 {
        self.a as f32 / 255.0
    }

    /// `#rrggbb`, dropping alpha. The form a token file uses when it has none.
    ///
    /// ```
    /// use tokens_color::Color;
    ///
    /// let colour = Color::new(0xff, 0x00, 0x00).with_alpha(128);
    /// assert_eq!(colour.to_hex(), "#ff0000");
    /// ```
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// `#rrggbbaa`, always eight digits.
    ///
    /// ```
    /// use tokens_color::Color;
    ///
    /// assert_eq!(Color::new(0xff, 0x00, 0x00).to_hex_rgba(), "#ff0000ff");
    /// ```
    pub fn to_hex_rgba(self) -> String {
        format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
    }

    /// Any form this crate accepts: hex, `rgb()`/`rgba()` or a CSS colour name.
    ///
    /// Surrounding whitespace and ASCII case in keywords are ignored.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] when the input is empty, malformed, out of range
    /// or not a known CSS colour name. Inputs are never clamped or defaulted.
    ///
    /// # Examples
    ///
    /// ```
    /// use tokens_color::Color;
    ///
    /// let colour = Color::parse("rebeccapurple")?;
    /// assert_eq!(colour.channels(), [0x66, 0x33, 0x99, 255]);
    /// assert_eq!(colour.to_string(), "#663399");
    ///
    /// assert!(Color::parse("#12345").is_err());
    /// # Ok::<(), tokens_color::ParseError>(())
    /// ```
    pub fn parse(input: &str) -> Result<Color, ParseError> {
        crate::parse::parse_color(input)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.a == 255 {
            write!(f, "{}", self.to_hex())
        } else {
            write!(f, "{}", self.to_hex_rgba())
        }
    }
}

impl FromStr for Color {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Color::parse(s)
    }
}

#[cfg(test)]
mod tests;
