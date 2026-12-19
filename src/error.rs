//! Parse errors for colour strings.

use std::fmt;

/// Why a colour could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The input was empty or only whitespace.
    Empty,
    /// A `#` form was not 3, 4, 6 or 8 hex digits.
    BadHex(String),
    /// A functional form did not match `rgb()` or `rgba()` syntax.
    BadFunction(String),
    /// A channel token was not a number or percentage in range.
    BadChannel(String),
    /// An alpha token was not a number or percentage in range.
    BadAlpha(String),
    /// A name was not a CSS colour name.
    UnknownName(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty colour"),
            ParseError::BadHex(hex) => write!(f, "`{hex}` is not 3, 4, 6 or 8 hex digits"),
            ParseError::BadFunction(text) => write!(f, "`{text}` is not a valid rgb() or rgba()"),
            ParseError::BadChannel(token) => write!(f, "`{token}` is not a channel"),
            ParseError::BadAlpha(token) => write!(f, "`{token}` is not an alpha"),
            ParseError::UnknownName(name) => write!(f, "`{name}` is not a CSS colour name"),
        }
    }
}

impl std::error::Error for ParseError {}

#[cfg(test)]
mod tests;
