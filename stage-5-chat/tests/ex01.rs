use chat::ex01_conversation::*;

fn conversation(roles: &[Role]) -> Conversation {
    Conversation {
        messages: roles.iter().map(|&role| Message::new(role, "x")).collect(),
    }
}

#[test]
fn messages_take_any_string() {
    let from_str = Message::new(Role::User, "hi");
    let from_string = Message::new(Role::User, String::from("hi"));
    assert_eq!(from_str, from_string);
}

#[test]
fn checks_turns() {
    use Role::*;
    assert_eq!(conversation(&[User]).check(), Ok(()));
    assert_eq!(conversation(&[User, Assistant, User]).check(), Ok(()));
    assert_eq!(conversation(&[]).check(), Err(ConversationError::Empty));
    let first = conversation(&[Assistant, User]);
    assert_eq!(first.check(), Err(ConversationError::WrongRole(0)));
    let twice = conversation(&[User, Assistant, Assistant]);
    assert_eq!(twice.check(), Err(ConversationError::WrongRole(2)));
}

const GOOD: &str =
    r#"{"messages":[{"role":"user","content":"Hi"},{"role":"assistant","content":"Hello!"}]}"#;

#[test]
fn reads_json_lines() {
    let conversations = parse_conversations(&format!("{GOOD}\n\n{GOOD}\n")).unwrap();
    assert_eq!(conversations.len(), 2);
    assert_eq!(
        conversations[1].messages[1],
        Message::new(Role::Assistant, "Hello!")
    );
}

#[test]
fn says_which_line_is_wrong() {
    let result = parse_conversations(&format!("{GOOD}\n\nnot json"));
    assert!(
        matches!(result, Err(ConversationError::BadJson { line: 3, .. })),
        "{result:?}"
    );
    let robot = GOOD.replace("assistant", "robot");
    let error = parse_conversations(&robot).unwrap_err().to_string();
    assert!(error.contains("robot"), "should keep the reason: {error}");
    let result = parse_conversations(r#"{"messages":[]}"#);
    assert_eq!(result, Err(ConversationError::Empty));
}

#[test]
fn the_training_data_is_fine() {
    let text = include_str!("../data/conversations.jsonl");
    assert!(parse_conversations(text).unwrap().len() > 100);
}
