use std::io;

use tokenizer::TokenizerError;
use tokenizer::ex05_errors::parse_merge;

#[test]
fn messages() {
    use TokenizerError::*;
    assert_eq!(
        VocabTooSmall(10).to_string(),
        "vocabulary size 10 is below 256"
    );
    assert_eq!(UnknownToken(999).to_string(), "unknown token 999");
    assert_eq!(
        InvalidUtf8.to_string(),
        "tokens do not decode to valid UTF-8"
    );
    assert_eq!(BadLine(3).to_string(), "line 3 is not a valid merge");
    assert_eq!(
        Io(io::Error::other("disk on fire")).to_string(),
        "file error: disk on fire"
    );
}

#[test]
fn question_mark_converts_io_errors() {
    fn read() -> Result<String, TokenizerError> {
        Ok(std::fs::read_to_string("/no/such/file")?)
    }
    assert!(matches!(read(), Err(TokenizerError::Io(_))));
}

#[test]
fn parses_merges() {
    assert_eq!(parse_merge("104 101", 1).unwrap(), (104, 101));
    for bad in ["", "104", "104 x", "1 2 3", "-1 5"] {
        assert!(
            matches!(parse_merge(bad, 7), Err(TokenizerError::BadLine(7))),
            "{bad:?} should be refused"
        );
    }
}
