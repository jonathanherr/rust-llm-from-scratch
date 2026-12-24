use chat::ex04_utf8::Utf8Buffer;

#[test]
fn plain_text_comes_straight_out() {
    let mut buffer = Utf8Buffer::default();
    assert_eq!(buffer.push(b"hel"), "hel");
    assert_eq!(buffer.push(b"lo"), "lo");
    assert_eq!(buffer.finish(), "");
}

#[test]
fn waits_for_the_rest_of_a_character() {
    let mut buffer = Utf8Buffer::default();
    let crab = "🦀".as_bytes();
    assert_eq!(buffer.push(&[b'a', crab[0]]), "a");
    assert_eq!(buffer.push(&crab[1..3]), "");
    assert_eq!(buffer.push(&[crab[3], b'b']), "🦀b");
    assert_eq!(buffer.finish(), "");
}

#[test]
fn replaces_what_can_never_be_valid() {
    let mut buffer = Utf8Buffer::default();
    assert_eq!(buffer.push(b"a\xFFb\xFFc"), "a\u{FFFD}b\u{FFFD}c");
    // The first byte of "é", but then an ordinary letter.
    assert_eq!(buffer.push(&[0xC3]), "");
    assert_eq!(buffer.push(b"x"), "\u{FFFD}x");
}

#[test]
fn unfinished_at_the_end() {
    let mut buffer = Utf8Buffer::default();
    assert_eq!(buffer.push(&[0xC3]), "");
    assert_eq!(buffer.finish(), "\u{FFFD}");
}

#[test]
fn byte_by_byte_changes_nothing() {
    let text = "Où est le café? 漢字 🦀!";
    let mut buffer = Utf8Buffer::default();
    let mut output: String = text.bytes().map(|byte| buffer.push(&[byte])).collect();
    output.push_str(&buffer.finish());
    assert_eq!(output, text);
}
