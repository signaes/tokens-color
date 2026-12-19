//! Parser for the `rgb()` and `rgba()` functional forms.

use crate::color::Color;
use crate::component::{parse_alpha, parse_channel};
use crate::error::ParseError;

pub(crate) fn parse_function(text: &str) -> Result<Color, ParseError> {
    let body = function_body(text)?;

    if body.contains(',') {
        return parse_legacy(body, text);
    }

    parse_modern(body, text)
}

fn function_body(text: &str) -> Result<&str, ParseError> {
    let body = text
        .strip_prefix("rgb(")
        .or_else(|| text.strip_prefix("rgba("))
        .ok_or_else(|| ParseError::BadFunction(text.into()))?;
    let body = body
        .strip_suffix(')')
        .ok_or_else(|| ParseError::BadFunction(text.into()))?;

    if body.contains(')') {
        return Err(ParseError::BadFunction(text.into()));
    }

    Ok(body)
}

fn parse_legacy(body: &str, whole: &str) -> Result<Color, ParseError> {
    let parts: Vec<&str> = body.split(',').map(str::trim).collect();

    if parts.iter().any(|part| !is_single_legacy_token(part)) {
        return Err(ParseError::BadFunction(whole.into()));
    }

    match parts.as_slice() {
        [r, g, b] => color_from_channels(r, g, b, None),
        [r, g, b, a] => {
            let alpha = parse_alpha(a)?;
            color_from_channels(r, g, b, Some(alpha))
        }
        _ => Err(ParseError::BadFunction(whole.into())),
    }
}

fn is_single_legacy_token(part: &str) -> bool {
    !part.is_empty() && !part.contains('/') && part.split_whitespace().count() == 1
}

fn parse_modern(body: &str, whole: &str) -> Result<Color, ParseError> {
    // Splitting on the slash first keeps `rgb(0 0 0/50%)` and
    // `rgb(0 0 0 / 50%)` on the same path.
    let normalized = body.replace('/', " / ");
    let parts: Vec<&str> = normalized.split_whitespace().collect();

    match parts.as_slice() {
        [r, g, b] => color_from_channels(r, g, b, None),
        [r, g, b, "/", a] => {
            let alpha = parse_alpha(a)?;
            color_from_channels(r, g, b, Some(alpha))
        }
        _ => Err(ParseError::BadFunction(whole.into())),
    }
}

fn color_from_channels(r: &str, g: &str, b: &str, alpha: Option<u8>) -> Result<Color, ParseError> {
    let red = parse_channel(r)?;
    let green = parse_channel(g)?;
    let blue = parse_channel(b)?;
    Ok(Color::new(red, green, blue).with_alpha(alpha.unwrap_or(255)))
}

#[cfg(test)]
mod tests;
