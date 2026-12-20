//! Colour values for design tokens.
//!
//! One [`Color`] with 8-bit sRGB channels and straight (non-premultiplied)
//! alpha, parsers for hex, `rgb()`/`rgba()` and the 148 CSS Color 4 named
//! colours, and equality that does not depend on how the value was written.
//!
//! Wide-gamut forms (`oklab`, `oklch`, `color()`) stay in the CSS crate that
//! needs them; a design token is an sRGB value. Colour-space math belongs to
//! the `color-space` crate.
//!
//! # Examples
//!
//! ```
//! use tokens_color::Color;
//!
//! fn main() -> Result<(), tokens_color::ParseError> {
//!     let colour = Color::parse("#3366FF")?;
//!     assert_eq!(colour, Color::new(0x33, 0x66, 0xff));
//!     assert_eq!(colour.to_string(), "#3366ff");
//!
//!     let same = Color::parse("rgb(51, 102, 255)")?;
//!     assert_eq!(colour, same);
//!
//!     let translucent = Color::parse("rgb(0 0 0 / 50%)")?;
//!     assert_eq!(translucent.channels(), [0, 0, 0, 128]);
//!     assert_eq!(translucent.to_string(), "#00000080");
//!
//!     assert!(Color::parse("rgb(300, 0, 0)").is_err());
//!
//!     Ok(())
//! }
//! ```
//!
//! # Guarantees
//!
//! - Equality compares the 8-bit channels, so `#FFF`, `#ffffff` and
//!   `rgb(255, 255, 255)` are the same value.
//! - Every accepted form normalises and parses back to the same value.
//! - [`Color`]'s `Display` prints `#rrggbb` when opaque and `#rrggbbaa` otherwise.
//! - Malformed input and out-of-range channels return [`ParseError`], never a
//!   clamp or a panic.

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
