use rust_step1::ex03_strings::*;

#[test]
fn prompt() {
    assert_eq!(
        build_prompt("Be brief.", "Hello"),
        "System: Be brief.\nUser: Hello"
    );
}

#[test]
fn short_text_is_unchanged() {
    assert_eq!(truncate("hello", 10), "hello");
    assert_eq!(truncate("hello", 5), "hello");
}

#[test]
fn long_text_is_cut() {
    assert_eq!(truncate("hello world", 5), "hello...");
}

#[test]
fn counts_characters_not_bytes() {
    assert_eq!(truncate("héllo", 5), "héllo");
    assert_eq!(truncate("🦀🦀🦀", 2), "🦀🦀...");
}
