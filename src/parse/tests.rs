use super::*;

fn parsed(input: &str) -> Color {
    match Color::parse(input) {
        Ok(color) => color,
        Err(err) => panic!("{input}: {err}"),
    }
}

fn rejected(input: &str) -> ParseError {
    match Color::parse(input) {
        Ok(color) => panic!("{input} parsed as {color}"),
        Err(err) => err,
    }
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
fn names_resolve_case_insensitively() {
    let cases: &[(&str, [u8; 4])] = &[
        ("RED", [255, 0, 0, 255]),
        ("RebeccaPurple", [102, 51, 153, 255]),
        ("white", [255, 255, 255, 255]),
    ];

    for (input, want) in cases {
        assert_eq!(parsed(input).channels(), *want, "{input}");
    }
}

#[test]
fn malformed_hex_is_rejected() {
    let cases = [
        "#",
        "#1",
        "#12",
        "#12345",
        "#1234567",
        "#123456789",
        "#ggg",
        "#12g",
        "#12 34",
        "#-12",
    ];

    for input in cases {
        assert_eq!(rejected(input), ParseError::BadHex(input.into()), "{input}");
    }
}

#[test]
fn empty_and_unknown_names_are_rejected() {
    assert_eq!(rejected(""), ParseError::Empty);
    assert_eq!(rejected("   "), ParseError::Empty);
    assert_eq!(rejected("nope"), ParseError::UnknownName("nope".into()));
    assert_eq!(rejected("NOPE"), ParseError::UnknownName("NOPE".into()));
    assert_eq!(
        rejected("transparent"),
        ParseError::UnknownName("transparent".into())
    );
    assert_eq!(
        rejected("RED BLUE"),
        ParseError::UnknownName("RED BLUE".into())
    );
}

#[test]
fn accepted_forms_round_trip_through_display_and_normal_form() {
    let inputs = [
        "#000000",
        "#ff000080",
        "#00ff00",
        "#f008",
        "rgb(12, 34, 56)",
        "rgba(12, 34, 56, 0.5)",
        "rgb(0 0 0 / 50%)",
        "#abcdef12",
        "red",
        "RebeccaPurple",
    ];

    for input in inputs {
        let color = parsed(input);
        assert_eq!(parsed(&color.to_string()), color, "{input}");
        assert_eq!(parsed(&color.to_hex_rgba()), color, "{input}");

        if color.channels()[3] == 255 {
            assert_eq!(parsed(&color.to_hex()), color, "{input}");
        }
    }
}

#[test]
fn adversarial_input_returns_errors() {
    let long_name = "a".repeat(10_000);
    let cases = ["#", "rgb(", "rgb()", "rgba(", "🔴", "rgb(1 2 3", &long_name];

    for input in cases {
        assert!(Color::parse(input).is_err(), "{input}");
    }
}
