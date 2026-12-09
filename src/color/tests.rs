use super::*;

fn parsed(input: &str) -> Color {
    Color::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
}

#[test]
fn hex_forms_all_resolve() {
    let cases: &[(&str, [u8; 4])] = &[
        ("#fff", [255, 255, 255, 255]),
        ("#FFF", [255, 255, 255, 255]),
        ("#f00", [255, 0, 0, 255]),
        ("#f008", [255, 0, 0, 136]),
        ("#ff0000", [255, 0, 0, 255]),
        ("#00ff0080", [0, 255, 0, 128]),
        ("  #0f0  ", [0, 255, 0, 255]),
    ];
    for (input, want) in cases {
        assert_eq!(parsed(input).channels(), *want, "{input}");
    }
}

#[test]
fn functional_forms_all_resolve() {
    let cases: &[(&str, [u8; 4])] = &[
        ("rgb(255, 0, 0)", [255, 0, 0, 255]),
        ("rgb(255 0 0)", [255, 0, 0, 255]),
        ("RGB(0,128,255)", [0, 128, 255, 255]),
        ("rgba(0, 0, 0, 0.5)", [0, 0, 0, 128]),
        ("rgba(0,0,0,0)", [0, 0, 0, 0]),
        ("rgb(0 0 0 / 50%)", [0, 0, 0, 128]),
        ("rgb(100% 0% 0%)", [255, 0, 0, 255]),
        ("rgb(50% 50% 50% / 100%)", [128, 128, 128, 255]),
    ];
    for (input, want) in cases {
        assert_eq!(parsed(input).channels(), *want, "{input}");
    }
}

#[test]
fn names_resolve_case_insensitively() {
    assert_eq!(parsed("RED"), parsed("#ff0000"));
    assert_eq!(parsed("RebeccaPurple"), parsed("#663399"));
    assert_eq!(
        named_rgb("transparent"),
        None,
        "transparent is not an sRGB name"
    );
}

#[test]
fn equality_ignores_the_written_form() {
    assert_eq!(parsed("#FFF"), parsed("rgb(255,255,255)"));
    assert_eq!(parsed("#ffffff"), parsed("white"));
    assert_eq!(parsed("#ff000080"), parsed("rgba(255,0,0,0.502)"));
}

#[test]
fn formatting_round_trips() {
    let inputs = [
        "#000000",
        "#ff000080",
        "#00ff00",
        "rgb(12, 34, 56)",
        "#abcdef12",
    ];
    for input in inputs {
        let color = parsed(input);
        let again = Color::parse(&color.to_hex_rgba()).expect("round trip");
        assert_eq!(again, color, "{input}");
        assert_eq!(again.channels(), color.channels());
    }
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
fn bad_input_is_an_error_not_a_clamp() {
    let cases: &[(&str, ParseError)] = &[
        ("", ParseError::Empty),
        ("#12", ParseError::BadHex("#12".into())),
        ("#gggggg", ParseError::BadHex("#gggggg".into())),
        ("rgb(300,0,0)", ParseError::BadChannel("300".into())),
        ("rgb(0,0)", ParseError::BadFunction("0 0".into())),
        ("rgba(0,0,0,2)", ParseError::BadAlpha("2".into())),
        ("nope", ParseError::UnknownName("nope".into())),
    ];
    for (input, want) in cases {
        assert_eq!(&Color::parse(input).unwrap_err(), want, "{input}");
    }
}

#[test]
fn from_str_agrees_with_parse() {
    let color: Color = "#0f08".parse().expect("parses");
    assert_eq!(color, Color::parse("#0f08").unwrap());
}
