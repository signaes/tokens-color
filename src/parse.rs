//! Top-level colour parser: hex, functional forms and CSS names.

use crate::color::Color;
use crate::error::ParseError;
use crate::functional::parse_function;
use crate::named::named_rgb_lower;

pub(crate) fn parse_color(input: &str) -> Result<Color, ParseError> {
    let text = input.trim();

    if text.is_empty() {
        return Err(ParseError::Empty);
    }

    if let Some(hex) = text.strip_prefix('#') {
        return parse_hex(hex);
    }

    let lower = text.to_ascii_lowercase();

    if is_function(&lower) {
        return parse_function(&lower);
    }

    named_rgb_lower(&lower)
        .map(|(r, g, b)| Color::new(r, g, b))
        .ok_or_else(|| ParseError::UnknownName(text.into()))
}

fn is_function(text: &str) -> bool {
    text.starts_with("rgb(") || text.starts_with("rgba(")
}

fn parse_hex(hex: &str) -> Result<Color, ParseError> {
    let digits = hex_digits(hex)?;

    match digits.as_slice() {
        [r, g, b] => Ok(Color::new(r * 17, g * 17, b * 17)),
        [r, g, b, a] => Ok(Color::new(r * 17, g * 17, b * 17).with_alpha(a * 17)),
        [r1, r2, g1, g2, b1, b2] => Ok(Color::new(r1 * 16 + r2, g1 * 16 + g2, b1 * 16 + b2)),
        [r1, r2, g1, g2, b1, b2, a1, a2] => {
            Ok(Color::new(r1 * 16 + r2, g1 * 16 + g2, b1 * 16 + b2).with_alpha(a1 * 16 + a2))
        }
        _ => Err(ParseError::BadHex(format!("#{hex}"))),
    }
}

fn hex_digits(hex: &str) -> Result<Vec<u8>, ParseError> {
    hex.bytes()
        .map(|byte| {
            let digit = (byte as char).to_digit(16);

            match digit {
                Some(value) => Ok(value as u8),
                None => Err(ParseError::BadHex(format!("#{hex}"))),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
