# tokens-color

Colour values for design tokens: parse, normalise and compare, with no dependency on any renderer.

One `Color` type with 8-bit sRGB channels and straight (non-premultiplied) alpha,
parsers for the forms a design system actually contains, and equality that does
not depend on how the value was written.

```toml
[dependencies]
tokens-color = "0.1"
```

## Usage

```rust
use tokens_color::Color;

fn main() -> Result<(), tokens_color::ParseError> {
    let white = Color::parse("#FFF")?;
    let same = Color::parse("rgb(255, 255, 255)")?;

    assert_eq!(white, same);
    assert_eq!(white.to_string(), "#ffffff");

    let half = Color::parse("rgb(0 0 0 / 50%)")?;
    assert_eq!(half.channels(), [0, 0, 0, 128]);
    assert_eq!(half.to_string(), "#00000080");

    assert!(Color::parse("rgb(300, 0, 0)").is_err());

    Ok(())
}
```

`Color::parse` also implements `FromStr`, so `"#3366ff".parse::<Color>()` works.

## Accepted forms

| Form | Examples |
| --- | --- |
| Hex | `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa` |
| Legacy `rgb()` / `rgba()` | `rgb(255, 0, 0)`, `rgba(255, 0, 0, 0.5)`, `rgb(100%, 0%, 0%)` |
| Modern `rgb()` / `rgba()` | `rgb(255 0 0)`, `rgb(255 0 0 / 50%)`, `rgb(0 0 0/50%)` |
| CSS named colours | `rebeccapurple`, `Gray`, all 148 CSS Color 4 names |

- Channel numbers are `0..=255` or percentages `0%..=100%`; alpha is a number
  `0..=1` or a percentage `0%..=100%`.
- Channels and alpha are rounded to the nearest 8-bit value.
- Surrounding whitespace and ASCII case in keywords are ignored.
- Out-of-range channels, malformed syntax and unknown names are errors, never
  clamped or defaulted. `transparent`, `currentColor`, system colours and
  wide-gamut forms are not accepted.

## Guarantees

- **Value.** `Color` stores `[r, g, b, a]` as `u8` with straight alpha; equality
  compares those channels. `#FFF`, `#ffffff` and `rgb(255, 255, 255)` are the
  same value.
- **Canonical output.** `Display` prints `#rrggbb` for an opaque colour and
  `#rrggbbaa` otherwise. `to_hex()` drops alpha; `to_hex_rgba()` always prints
  eight digits.
- **Round trip.** Every accepted form normalises and parses back to the same
  value.
- **No panics on input.** Parse failures return `ParseError`, which names the
  offending form or token.
- **Scope.** sRGB values only. Wide-gamut forms (`oklab`, `oklch`, `color()`)
  stay in the CSS crate that needs them; colour-space math lives in
  `color-space`.

## API

| Item | Purpose |
| --- | --- |
| `Color` | Opaque sRGB value with `new`, `with_alpha`, `channels`, `alpha`, `parse`, `to_hex`, `to_hex_rgba`, `Display`, `FromStr` |
| `ParseError` | Typed parse failure: `Empty`, `BadHex`, `BadFunction`, `BadChannel`, `BadAlpha`, `UnknownName` |
| `named_rgb` | Direct lookup of a CSS colour name as `Option<Color>`, for consumers that already know the token is a name |

## Crate family

`tokens-*` crates hold the values a design system is made of. `design-*` crates
hold documents built from them. `mrk-css`, `design_bridge` and the emitters
consume `tokens-color` so they agree on what a colour *is* without depending on
each other.

## Development

```sh
./scripts/check.sh   # fmt, clippy -D warnings, tests, 100% coverage gate
cargo test
cargo doc --no-deps
```
