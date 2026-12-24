use tokenizer::ex01_ownership::*;

#[test]
fn bytes() {
    assert_eq!(to_byte_tokens("hi"), [104, 105]);
    // One character, two bytes.
    assert_eq!(to_byte_tokens("é"), [195, 169]);
    assert!(to_byte_tokens("").is_empty());
}

#[test]
fn end_token_reuses_the_allocation() {
    let mut tokens = Vec::with_capacity(8);
    tokens.extend([1, 2]);
    let address = tokens.as_ptr();
    let tokens = with_end_token(tokens, 9);
    assert_eq!(tokens, [1, 2, 9]);
    assert_eq!(
        tokens.as_ptr(),
        address,
        "the Vec should move, not be copied"
    );
}

#[test]
fn drains() {
    let mut buffer = vec![1, 2, 3];
    let address = buffer.as_ptr();
    let taken = drain_buffer(&mut buffer);
    assert_eq!(taken, [1, 2, 3]);
    assert_eq!(taken.as_ptr(), address, "the contents should not be cloned");
    assert!(buffer.is_empty());
    buffer.push(4);
    assert_eq!(buffer, [4]);
}

#[test]
fn longest() {
    let text = String::from("a tiny language model");
    let word = longest_word(&text);
    assert_eq!(word, "language");
    assert_eq!(
        word.as_ptr(),
        text[7..].as_ptr(),
        "should point into the text"
    );
    assert_eq!(longest_word("one two"), "one");
    assert_eq!(longest_word("  "), "");
}

#[test]
fn doubles() {
    let mut tokens = [1, 5, 10];
    double_below(&mut tokens, 6);
    assert_eq!(tokens, [2, 10, 10]);
}
