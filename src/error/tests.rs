use super::*;

#[test]
fn error_messages_name_the_problem() {
    let cases: &[(ParseError, &str)] = &[
        (ParseError::Empty, "empty colour"),
        (
            ParseError::BadHex("#12".into()),
            "`#12` is not 3, 4, 6 or 8 hex digits",
        ),
        (
            ParseError::BadFunction("rgb(0,0)".into()),
            "`rgb(0,0)` is not a valid rgb() or rgba()",
        ),
        (
            ParseError::BadChannel("300".into()),
            "`300` is not a channel",
        ),
        (ParseError::BadAlpha("2".into()), "`2` is not an alpha"),
        (
            ParseError::UnknownName("nope".into()),
            "`nope` is not a CSS colour name",
        ),
    ];

    for (error, want) in cases {
        assert_eq!(error.to_string(), *want);
    }

    let as_std: &dyn std::error::Error = &ParseError::Empty;
    assert_eq!(as_std.to_string(), "empty colour");
}
