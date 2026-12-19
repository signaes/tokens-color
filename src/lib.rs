//! Colour values for design tokens.
//!
//! One [`Color`] with 8-bit channels and an 8-bit alpha, parsers for the forms a
//! design system actually contains, and equality that does not depend on how the
//! value was written. Wide-gamut forms (`oklab`, `oklch`, `color()`) stay in the
//! CSS crate that needs them; a design token is an sRGB value.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(clippy::unwrap_used)]

mod color;
mod component;
mod error;
mod functional;
mod named;
mod parse;

pub use color::Color;
pub use error::ParseError;
pub use named::named_rgb;
