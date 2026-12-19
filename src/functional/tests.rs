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
fn legacy_comma_forms_resolve() {
    let cases: &[(&str, [u8; 4])] = &[
        ("rgb(255, 0, 0)", [255, 0, 0, 255]),
        ("RGB(0,128,255)", [0, 128, 255, 255]),
        ("rgba(0, 0, 0, 0.5)", [0, 0, 0, 128]),
        ("rgba(0,0,0,0)", [0, 0, 0, 0]),
        ("rgb(1, 2, 3, 0.5)", [1, 2, 3, 128]),
        ("rgba(0,0,0,50%)", [0, 0, 0, 128]),
        ("rgb(100%, 0, 0)", [255, 0, 0, 255]),
    ];

    for (input, want) in cases {
        assert_eq!(parsed(input).channels(), *want, "{input}");
    }
}

#[test]
fn modern_space_forms_resolve_with_and_without_slash_spacing() {
    let cases: &[(&str, [u8; 4])] = &[
        ("rgb(255 0 0)", [255, 0, 0, 255]),
        ("rgba(0 0 0 / 50%)", [0, 0, 0, 128]),
        ("rgb(0 0 0 / 50%)", [0, 0, 0, 128]),
        ("rgb(0 0 0/50%)", [0, 0, 0, 128]),
        ("rgb(0 0 0 /50%)", [0, 0, 0, 128]),
        ("rgb(0 0 0/0.5)", [0, 0, 0, 128]),
        ("rgb(0 0 0 / 0.5)", [0, 0, 0, 128]),
        ("rgba(0 0 0 / 0.5)", [0, 0, 0, 128]),
        ("rgb(100% 0% 0%)", [255, 0, 0, 255]),
        ("rgb(50% 50% 50% / 100%)", [128, 128, 128, 255]),
        ("rgb(1 2 3 / 0)", [1, 2, 3, 0]),
        ("rgba(1 2 3)", [1, 2, 3, 255]),
    ];

    for (input, want) in cases {
        assert_eq!(parsed(input).channels(), *want, "{input}");
    }
}

#[test]
fn malformed_function_syntax_is_rejected() {
    let cases = [
        "rgb(0,0)",
        "rgb(1,2,3,4,5)",
        "rgb(1,2,3,)",
        "rgb(,1,2,3)",
        "rgb(1,,2,3)",
        "rgb(1 2)",
        "rgb(1 2 3 4)",
        "rgb(1 2 3 / 0.5 / 0.9)",
        "rgb(1 2 3)junk",
        "rgb(1 2 3))",
        "rgb(1 2 3",
        "rgb()",
        "rgb(1,2,3 / 0.5)",
        "rgb(1 2 / 3 4)",
        "rgb(1 2 3 /)",
        "rgb(1 2 3 / 0.5 extra)",
        "rgb(1 2 3 / / 0.5)",
        "rgba(1, 2 3)",
        "rgb(1 2 3/)",
    ];

    for input in cases {
        assert!(
            matches!(rejected(input), ParseError::BadFunction(_)),
            "{input}"
        );
    }
}

#[test]
fn bad_channel_and_alpha_tokens_are_rejected() {
    let cases: &[(&str, ParseError)] = &[
        ("rgb(300,0,0)", ParseError::BadChannel("300".into())),
        ("rgb(0,300,0)", ParseError::BadChannel("300".into())),
        ("rgb(0 0 300)", ParseError::BadChannel("300".into())),
        ("rgb(-1,0,0)", ParseError::BadChannel("-1".into())),
        ("rgb(101%,0,0)", ParseError::BadChannel("101%".into())),
        ("rgb(x 0 0)", ParseError::BadChannel("x".into())),
        ("rgb(NaN 0 0)", ParseError::BadChannel("nan".into())),
        ("rgb(inf 0 0)", ParseError::BadChannel("inf".into())),
        ("rgba(0,0,0,2)", ParseError::BadAlpha("2".into())),
        ("rgba(0,0,0,-0.1)", ParseError::BadAlpha("-0.1".into())),
        ("rgb(0 0 0 / 101%)", ParseError::BadAlpha("101%".into())),
        ("rgb(0 0 0 / x)", ParseError::BadAlpha("x".into())),
    ];

    for (input, want) in cases {
        assert_eq!(&rejected(input), want, "{input}");
    }
}

#[test]
fn parse_function_rejects_a_non_function_directly() {
    assert_eq!(
        parse_function("nope"),
        Err(ParseError::BadFunction("nope".into()))
    );
}
