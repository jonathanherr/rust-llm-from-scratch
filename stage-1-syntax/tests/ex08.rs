use rust_step1::ex08_word_count::*;

#[test]
fn counts() {
    let counts = count_words("The cat saw the  dog");
    assert_eq!(counts.get("the"), Some(&2));
    assert_eq!(counts.get("cat"), Some(&1));
    assert_eq!(counts.get("The"), None);
    assert_eq!(counts.len(), 4);
}

#[test]
fn most_common() {
    let top = top_words("b a c b a b", 2);
    assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
}

#[test]
fn ties_are_alphabetical() {
    let top = top_words("pear apple fig", 10);
    let words: Vec<&str> = top.iter().map(|(word, _)| word.as_str()).collect();
    assert_eq!(words, ["apple", "fig", "pear"]);
}

#[test]
fn empty_text() {
    assert!(top_words("", 3).is_empty());
}
