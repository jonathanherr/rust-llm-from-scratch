use tokenizer::{Tokenizer, TokenizerError};

const TEXT: &str = "the cat sat on the mat. the cat ate the rat! \
    The café was closed, so the cat sat at home. 🦀 12 cats, 12 mats.";

#[test]
fn from_merges_builds_the_vocabulary() {
    // "a" + "b", then "ab" + "c".
    let tokenizer = Tokenizer::from_merges(vec![(97, 98), (256, 99)]).unwrap();
    assert_eq!(tokenizer.vocab_size(), 258);
    assert_eq!(tokenizer.token_bytes(97), Some(&b"a"[..]));
    assert_eq!(tokenizer.token_bytes(257), Some(&b"abc"[..]));
    assert_eq!(tokenizer.token_bytes(258), None);
}

#[test]
fn from_merges_refuses_ids_from_the_future() {
    let result = Tokenizer::from_merges(vec![(97, 98), (257, 99)]);
    assert!(matches!(result, Err(TokenizerError::BadLine(2))));
}

#[test]
fn training_learns_the_most_common_pair_first() {
    // "aaab" pairs: (a,a) twice in each of three chunks, (a,b) once in each.
    let tokenizer = Tokenizer::train("aaab aaab aaab", 257).unwrap();
    assert_eq!(tokenizer.token_bytes(256), Some(&b"aa"[..]));
}

#[test]
fn training_stops_when_nothing_is_left() {
    let tokenizer = Tokenizer::train("ab", 1000).unwrap();
    assert_eq!(tokenizer.vocab_size(), 257);
    assert_eq!(Tokenizer::train("", 300).unwrap().vocab_size(), 256);
}

#[test]
fn training_needs_room_for_the_bytes() {
    let result = Tokenizer::train("hello", 255);
    assert!(matches!(result, Err(TokenizerError::VocabTooSmall(255))));
}

#[test]
fn training_never_crosses_chunks() {
    let tokenizer = Tokenizer::train("a, a, a, a, a,", 300).unwrap();
    for id in 0..tokenizer.vocab_size() as u32 {
        assert_ne!(tokenizer.token_bytes(id), Some(&b"a,"[..]));
    }
}

#[test]
fn encoding_applies_the_earliest_merge_first() {
    // 256 = "bc", 257 = "ab". In "abc" both fit, and "bc" was learned first.
    let tokenizer = Tokenizer::from_merges(vec![(98, 99), (97, 98)]).unwrap();
    assert_eq!(tokenizer.encode("abc"), [97, 256]);
    assert_eq!(tokenizer.encode("ab"), [257]);
}

#[test]
fn round_trips() {
    let tokenizer = Tokenizer::train(TEXT, 300).unwrap();
    for text in [TEXT, "", "words it has never seen: zebra ß 漢字 🦀🦀\n"] {
        assert_eq!(tokenizer.decode(&tokenizer.encode(text)).unwrap(), text);
    }
    assert!(tokenizer.encode(TEXT).len() < TEXT.len() * 2 / 3);
}

#[test]
fn decoding_errors() {
    let tokenizer = Tokenizer::train("", 256).unwrap();
    assert!(matches!(
        tokenizer.decode(&[104, 300]),
        Err(TokenizerError::UnknownToken(300))
    ));
    // The first half of "é".
    assert!(matches!(
        tokenizer.decode(&[195]),
        Err(TokenizerError::InvalidUtf8)
    ));
}

#[test]
fn saves_and_loads() {
    let path = std::env::temp_dir().join(format!("tokenizer-{}.txt", std::process::id()));
    let tokenizer = Tokenizer::train(TEXT, 300).unwrap();
    tokenizer.save(&path).unwrap();
    let loaded = Tokenizer::load(&path);

    std::fs::write(&path, "104 101\noops\n").unwrap();
    let broken = Tokenizer::load(&path);
    std::fs::remove_file(&path).unwrap();

    assert_eq!(loaded.unwrap(), tokenizer);
    assert!(matches!(broken, Err(TokenizerError::BadLine(2))));
    assert!(matches!(Tokenizer::load(&path), Err(TokenizerError::Io(_))));
}
