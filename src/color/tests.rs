use super::*;

fn parsed(input: &str) -> Color {
    match Color::parse(input) {
        Ok(color) => color,
        Err(err) => panic!("{input}: {err}"),
    }
}

#[test]
fn constants_and_constructors_are_opaque() {
    assert_eq!(Color::BLACK.channels(), [0, 0, 0, 255]);
    assert_eq!(Color::WHITE.channels(), [255, 255, 255, 255]);
    assert_eq!(Color::new(12, 34, 56).channels(), [12, 34, 56, 255]);
    assert_eq!(
        Color::new(12, 34, 56).with_alpha(7).channels(),
        [12, 34, 56, 7]
    );
}

#[test]
fn equality_ignores_the_written_form() {
    assert_eq!(parsed("#FFF"), parsed("rgb(255,255,255)"));
    assert_eq!(parsed("#ffffff"), parsed("white"));
    assert_eq!(parsed("#ff000080"), parsed("rgba(255,0,0,0.502)"));
}

#[test]
fn display_drops_alpha_only_when_opaque() {
    assert_eq!(parsed("#ff0000").to_string(), "#ff0000");
    assert_eq!(parsed("#ff000080").to_string(), "#ff000080");
    assert_eq!(parsed("#ff0000").to_hex(), "#ff0000");
    assert_eq!(
        parsed("#ff000080").to_hex(),
        "#ff0000",
        "to_hex drops alpha"
    );
    assert_eq!(parsed("#ff0000").to_hex_rgba(), "#ff0000ff");
}

#[test]
fn alpha_is_exact_and_human_readable() {
    let half = parsed("rgba(0,0,0,0.5)");

    assert_eq!(half.channels()[3], 128);
    assert!(
        (half.alpha() - 0.5019).abs() < 0.001,
        "alpha {}",
        half.alpha()
    );
    assert_eq!(parsed("#000000ff").alpha(), 1.0);
}

#[test]
fn from_str_agrees_with_parse() {
    let inputs = [
        "#0f08",
        "#ff0000",
        "rgb(12, 34, 56)",
        "rgba(0, 0, 0, 0.5)",
        "rgb(0 0 0 / 50%)",
        "RebeccaPurple",
    ];

    for input in inputs {
        let from_str: Color = match input.parse() {
            Ok(color) => color,
            Err(err) => panic!("{input}: {err}"),
        };

        assert_eq!(from_str, parsed(input), "{input}");
    }

    assert!(matches!(
        "nope".parse::<Color>(),
        Err(ParseError::UnknownName(_))
    ));
}
