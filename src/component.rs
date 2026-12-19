//! Channel and alpha token parsing for the functional colour forms.

use crate::error::ParseError;

pub(crate) fn parse_channel(token: &str) -> Result<u8, ParseError> {
    parse_scaled(token, 255.0, || ParseError::BadChannel(token.into()))
}

pub(crate) fn parse_alpha(token: &str) -> Result<u8, ParseError> {
    parse_scaled(token, 1.0, || ParseError::BadAlpha(token.into()))
}

fn parse_scaled(
    token: &str,
    number_max: f32,
    bad: impl Fn() -> ParseError,
) -> Result<u8, ParseError> {
    let (number, max) = match token.strip_suffix('%') {
        Some(percent) => (percent, 100.0),
        None => (token, number_max),
    };

    if !is_css_number(number) {
        return Err(bad());
    }

    let value: f32 = number.parse().map_err(|_| bad())?;

    if !(0.0..=max).contains(&value) {
        return Err(bad());
    }

    Ok((value / max * 255.0).round() as u8)
}

fn is_css_number(token: &str) -> bool {
    // Rust accepts `5.` and `5.e2`; CSS requires a digit after the point.
    match token.find('.') {
        Some(dot) => token[dot + 1..].starts_with(|c: char| c.is_ascii_digit()),
        None => true,
    }
}

#[cfg(test)]
mod tests;
