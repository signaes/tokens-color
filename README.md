# tokens-color

Colour values for design tokens: parse, normalise and compare, with no dependency on any renderer.

One `Color` type with 8-bit channels and alpha, parsers for `#rgb`, `#rgba`,
`#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()` and the CSS named colours, and equality
that does not depend on how the value was written.

`tokens-*` crates hold the values a design system is made of. `design-*` crates
hold documents built from them.
