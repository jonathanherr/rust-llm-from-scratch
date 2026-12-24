use chat::ex01_conversation::{Conversation, Message, Role};
use chat::ex02_render::*;

const RENDERER: Renderer = Renderer { vocab_size: 256 };

/// One token per byte.
fn encode(text: &str) -> Vec<u32> {
    text.bytes().map(u32::from).collect()
}

fn messages(texts: &[&str]) -> Vec<Message> {
    let roles = [Role::User, Role::Assistant].into_iter().cycle();
    texts
        .iter()
        .zip(roles)
        .map(|(text, role)| Message::new(role, *text))
        .collect()
}

#[test]
fn special_tokens_follow_the_vocabulary() {
    assert_eq!(RENDERER.special(Special::Bos), 256);
    assert_eq!(RENDERER.special(Special::AssistantEnd), 260);
}

#[test]
fn renders_a_conversation() {
    let conversation = Conversation {
        messages: messages(&["ab", "cd", "e"]),
    };
    let rendered = RENDERER.render(&conversation, &encode);
    let expected = [
        (256, false),
        (257, false),
        (97, false),
        (98, false),
        (258, false),
        (259, false),
        (99, true),
        (100, true),
        (260, true),
        (257, false),
        (101, false),
        (258, false),
    ];
    assert_eq!(rendered.tokens, expected.map(|(token, _)| token));
    assert_eq!(rendered.learn, expected.map(|(_, learn)| learn));
}

#[test]
fn prompts_end_where_the_answer_starts() {
    let prompt = RENDERER.prompt(&messages(&["a"]), 100, &encode);
    assert_eq!(prompt, [256, 257, 97, 258, 259]);
}

#[test]
fn long_prompts_lose_the_oldest_turns() {
    let messages = messages(&["a", "b", "c", "d", "e"]);
    let whole = [
        256, 257, 97, 258, 259, 98, 260, 257, 99, 258, 259, 100, 260, 257, 101, 258, 259,
    ];
    assert_eq!(RENDERER.prompt(&messages, 17, &encode), whole);
    let shorter = [256, 257, 99, 258, 259, 100, 260, 257, 101, 258, 259];
    assert_eq!(RENDERER.prompt(&messages, 16, &encode), shorter);
    // The last message always stays.
    assert_eq!(
        RENDERER.prompt(&messages, 1, &encode),
        [256, 257, 101, 258, 259]
    );
}
