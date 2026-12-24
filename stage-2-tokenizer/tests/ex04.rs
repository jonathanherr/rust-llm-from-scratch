use tokenizer::ex04_chunks::*;

fn chunks(text: &str) -> Vec<&str> {
    Chunks::new(text).collect()
}

#[test]
fn kinds() {
    assert_eq!(kind('é'), CharKind::Letter);
    assert_eq!(kind('7'), CharKind::Digit);
    assert_eq!(kind('\n'), CharKind::Space);
    assert_eq!(kind('!'), CharKind::Other);
}

#[test]
fn words_and_punctuation() {
    assert_eq!(chunks("Hi there, 42!"), ["Hi", " there", ",", " 42", "!"]);
    assert_eq!(chunks("abc123"), ["abc", "123"]);
    assert_eq!(chunks("wait..."), ["wait", "..."]);
}

#[test]
fn whitespace() {
    assert_eq!(chunks("a  b"), ["a", " ", " b"]);
    assert_eq!(chunks("a\n\nb"), ["a", "\n", "\n", "b"]);
    assert_eq!(chunks("a \nb "), ["a", " ", "\n", "b", " "]);
    assert!(chunks("").is_empty());
}

#[test]
fn not_only_ascii() {
    assert_eq!(chunks("où est 🦀?"), ["où", " est", " 🦀?"]);
    // A non-breaking space is whitespace, but takes two bytes.
    assert_eq!(chunks("a\u{a0}b"), ["a", "\u{a0}", "b"]);
}

#[test]
fn nothing_is_lost() {
    let text = "  The cat's 3rd nap:\t12.5 hours…\n— «très bien» ";
    assert_eq!(Chunks::new(text).collect::<String>(), text);
}
