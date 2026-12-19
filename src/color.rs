//! The colour value: channels, alpha and canonical formatting.

use std::fmt;
use std::str::FromStr;

use crate::error::ParseError;

/// An sRGB colour with straight (non-premultiplied) alpha.
///
/// Alpha is stored as `u8` on purpose: equality and formatting have to be exact,
/// and an `f32` alpha makes `0.5` print as `0.501…` after a round trip.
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
    pub const fn with_alpha(self, a: u8) -> Self {
        Color { a, ..self }
    }

    /// The channels, alpha included.
    pub const fn channels(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// Alpha as a fraction, for readers that expect `0.0..=1.0`.
    pub fn alpha(self) -> f32 {
        self.a as f32 / 255.0
    }

    /// `#rrggbb`, dropping alpha. The form a token file uses when it has none.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// `#rrggbbaa`, always eight digits.
    pub fn to_hex_rgba(self) -> String {
        format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
    }

    /// Any form this crate accepts.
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
