//! Colour values for design tokens.
//!
//! One [`Color`] with 8-bit channels and an 8-bit alpha, parsers for the forms a
//! design system actually contains, and equality that does not depend on how the
//! value was written. Wide-gamut forms (`oklab`, `oklch`, `color()`) stay in the
//! CSS crate that needs them; a design token is an sRGB value.

#![forbid(unsafe_code)]

mod color;
mod named;

pub use color::{Color, ParseError};
pub use named::named_rgb;
