//! The colour value: two ways in (hex, functional) and one canonical way out.

use std::fmt;
use std::str::FromStr;

use crate::named::named_rgb;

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

/// Why a colour could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    BadHex(String),
    BadFunction(String),
    BadChannel(String),
    BadAlpha(String),
    UnknownName(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty colour"),
            ParseError::BadHex(hex) => write!(f, "`{hex}` is not 3, 4, 6 or 8 hex digits"),
            ParseError::BadFunction(body) => write!(f, "`{body}` is not rgb() or rgba()"),
            ParseError::BadChannel(token) => write!(f, "`{token}` is not a channel"),
            ParseError::BadAlpha(token) => write!(f, "`{token}` is not an alpha"),
            ParseError::UnknownName(name) => write!(f, "`{name}` is not a CSS colour name"),
        }
    }
}

impl std::error::Error for ParseError {}

impl Color {
    pub const BLACK: Color = Color {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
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

    /// A colour with alpha, in eighths of a percent.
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
        let text = input.trim();
        if text.is_empty() {
            return Err(ParseError::Empty);
        }
        if let Some(hex) = text.strip_prefix('#') {
            return parse_hex(hex);
        }
        let lower = text.to_ascii_lowercase();
        if lower.starts_with("rgb(") || lower.starts_with("rgba(") {
            return parse_function(&lower);
        }
        named_rgb(&lower)
            .map(|(r, g, b)| Color::new(r, g, b))
            .ok_or(ParseError::UnknownName(lower))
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

fn parse_hex(hex: &str) -> Result<Color, ParseError> {
    let bad = || ParseError::BadHex(format!("#{hex}"));
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(bad());
    }
    let nibble = |c: char| c.to_digit(16).unwrap_or(0) as u8;
    let pair = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0);
    match hex.len() {
        3 => Ok(Color::new(
            nibble(hex.as_bytes()[0] as char) * 17,
            nibble(hex.as_bytes()[1] as char) * 17,
            nibble(hex.as_bytes()[2] as char) * 17,
        )),
        4 => Ok(Color::new(
            nibble(hex.as_bytes()[0] as char) * 17,
            nibble(hex.as_bytes()[1] as char) * 17,
            nibble(hex.as_bytes()[2] as char) * 17,
        )
        .with_alpha(nibble(hex.as_bytes()[3] as char) * 17)),
        6 => Ok(Color::new(pair(0), pair(2), pair(4))),
        8 => Ok(Color::new(pair(0), pair(2), pair(4)).with_alpha(pair(6))),
        _ => Err(bad()),
    }
}

fn parse_function(text: &str) -> Result<Color, ParseError> {
    let open = text
        .find('(')
        .ok_or_else(|| ParseError::BadFunction(text.into()))?;
    let close = text
        .rfind(')')
        .ok_or_else(|| ParseError::BadFunction(text.into()))?;
    if close < open {
        return Err(ParseError::BadFunction(text.into()));
    }
    let body = &text[open + 1..close];
    // Commas or whitespace both separate; a slash starts the alpha.
    let normalized = body.replace(',', " ");
    let mut parts: Vec<&str> = normalized.split_whitespace().collect();
    let alpha = match parts.iter().position(|part| *part == "/") {
        Some(slash) => {
            let value = parts
                .get(slash + 1)
                .copied()
                .ok_or(ParseError::BadAlpha("/".into()))?;
            parts.truncate(slash);
            Some(parse_alpha(value)?)
        }
        None => None,
    };
    if parts.len() == 4 {
        let value = parts.pop().expect("four channels");
        let alpha = parse_alpha(value)?;
        return build(parts, Some(alpha));
    }
    build(parts, alpha)
}

fn build(parts: Vec<&str>, alpha: Option<u8>) -> Result<Color, ParseError> {
    if parts.len() != 3 {
        return Err(ParseError::BadFunction(parts.join(" ")));
    }
    let mut channels = [0u8; 3];
    for (slot, token) in channels.iter_mut().zip(parts) {
        *slot = parse_channel(token)?;
    }
    Ok(Color::new(channels[0], channels[1], channels[2]).with_alpha(alpha.unwrap_or(255)))
}

fn parse_channel(token: &str) -> Result<u8, ParseError> {
    let bad = || ParseError::BadChannel(token.into());
    if let Some(percent) = token.strip_suffix('%') {
        let value: f32 = percent.parse().map_err(|_| bad())?;
        if !(0.0..=100.0).contains(&value) {
            return Err(bad());
        }
        return Ok((value / 100.0 * 255.0).round() as u8);
    }
    let value: f32 = token.parse().map_err(|_| bad())?;
    if !(0.0..=255.0).contains(&value) {
        return Err(bad());
    }
    Ok(value.round() as u8)
}

fn parse_alpha(token: &str) -> Result<u8, ParseError> {
    let bad = || ParseError::BadAlpha(token.into());
    if let Some(percent) = token.strip_suffix('%') {
        let value: f32 = percent.parse().map_err(|_| bad())?;
        if !(0.0..=100.0).contains(&value) {
            return Err(bad());
        }
        return Ok((value / 100.0 * 255.0).round() as u8);
    }
    let value: f32 = token.parse().map_err(|_| bad())?;
    if !(0.0..=1.0).contains(&value) {
        return Err(bad());
    }
    Ok((value * 255.0).round() as u8)
}

#[cfg(test)]
mod tests;
