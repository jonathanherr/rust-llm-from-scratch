use rust_step1::ex06_enums::*;

#[test]
fn parses() {
    assert_eq!(parse_command("/quit"), Command::Quit);
    assert_eq!(parse_command("  /quit \n"), Command::Quit);
    assert_eq!(
        parse_command("/model llama"),
        Command::SwitchModel("llama".to_string())
    );
    assert_eq!(
        parse_command(" hi there "),
        Command::Say {
            text: "hi there".to_string()
        }
    );
}

#[test]
fn describes() {
    assert_eq!(describe(&Command::Quit), "quitting");
    assert_eq!(
        describe(&Command::SwitchModel("llama".to_string())),
        "switching to llama"
    );
    assert_eq!(
        describe(&Command::Say {
            text: "héllo".to_string()
        }),
        "saying 5 characters"
    );
}
