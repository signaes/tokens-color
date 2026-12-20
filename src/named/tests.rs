use super::*;

use crate::{Color, ParseError};

fn parsed(name: &str) -> Color {
    match Color::parse(name) {
        Ok(color) => color,
        Err(err) => panic!("{name}: {err}"),
    }
}

#[test]
fn table_has_all_148_css_names_in_order() {
    assert_eq!(NAMED.len(), 148);

    for pair in NAMED.windows(2) {
        assert!(
            pair[0].0 < pair[1].0,
            "{} should come before {}",
            pair[0].0,
            pair[1].0
        );
    }
}

#[test]
fn every_name_resolves_to_its_channels() {
    for &(name, rgb) in &NAMED {
        assert_eq!(named_rgb(name), Some(parsed(name)), "{name}");
        assert_eq!(
            named_rgb(&name.to_ascii_uppercase()),
            Some(parsed(name)),
            "{name}"
        );
        assert_eq!(
            parsed(name).channels(),
            [rgb.0, rgb.1, rgb.2, 255],
            "{name}"
        );
    }
}

#[test]
fn aliases_and_unknown_names() {
    assert_eq!(named_rgb("gray"), named_rgb("grey"));
    assert_eq!(named_rgb("darkgray"), named_rgb("darkgrey"));
    assert_eq!(named_rgb("transparent"), None);
    assert_eq!(named_rgb("not-a-colour"), None);
    assert_eq!(
        Color::parse("transparent"),
        Err(ParseError::UnknownName("transparent".into()))
    );
}
