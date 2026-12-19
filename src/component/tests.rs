use super::*;

#[test]
fn channels_accept_numbers_and_percentages() {
    let cases = [
        ("0", 0),
        (".5", 1),
        ("0.5", 1),
        ("255", 255),
        ("0%", 0),
        ("50%", 128),
        ("100%", 255),
    ];

    for (input, want) in cases {
        assert_eq!(parse_channel(input), Ok(want), "{input}");
    }
}

#[test]
fn alpha_accepts_numbers_and_percentages() {
    let cases = [
        ("0", 0),
        ("0.5", 128),
        ("1", 255),
        ("0%", 0),
        ("50%", 128),
        ("100%", 255),
    ];

    for (input, want) in cases {
        assert_eq!(parse_alpha(input), Ok(want), "{input}");
    }
}

#[test]
fn channel_and_alpha_ranges_are_enforced() {
    let channels = ["-1", "256", "101%", "x", "%", "5.", "5.e2"];

    for input in channels {
        assert_eq!(
            parse_channel(input),
            Err(ParseError::BadChannel(input.into())),
            "{input}"
        );
    }

    let alphas = ["-0.1", "1.1", "101%", "x", "%", "0."];

    for input in alphas {
        assert_eq!(
            parse_alpha(input),
            Err(ParseError::BadAlpha(input.into())),
            "{input}"
        );
    }
}
