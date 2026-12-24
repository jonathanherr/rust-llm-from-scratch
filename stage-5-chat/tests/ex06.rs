use std::path::PathBuf;

use chat::ex06_cli::*;

fn parse(line: &str) -> Result<Options, String> {
    Options::parse(line.split_whitespace().map(String::from))
}

#[test]
fn fills_in_defaults() {
    let expected = Options {
        model: PathBuf::from("m"),
        tokenizer: PathBuf::from("t.txt"),
        temperature: 0.7,
        top_k: 50,
    };
    assert_eq!(parse("--tokenizer t.txt --model m"), Ok(expected));
}

#[test]
fn reads_every_option() {
    let options = parse("--temperature 0 --model m --top-k 5 --tokenizer t").unwrap();
    assert_eq!((options.temperature, options.top_k), (0.0, 5));
}

#[test]
fn explains_mistakes() {
    let error = |line| parse(line).unwrap_err();
    assert_eq!(error("--speed 3"), "unknown option: --speed");
    assert_eq!(error("--tokenizer t --model"), "--model needs a value");
    assert_eq!(error("--top-k many"), "bad value for --top-k: many");
    assert_eq!(error(""), "--model is required");
    assert_eq!(error("--model m"), "--tokenizer is required");
}

#[test]
fn values_of_any_type() {
    assert_eq!(parse_value::<u8>("x", "200"), Ok(200));
    assert_eq!(
        parse_value::<u8>("x", "300"),
        Err("bad value for x: 300".to_string())
    );
    assert_eq!(parse_value::<bool>("x", "true"), Ok(true));
}

#[test]
fn understands_input() {
    let input = |line: &str| line.parse::<Input>();
    assert_eq!(
        input(" hello there \n"),
        Ok(Input::Say("hello there".to_string()))
    );
    assert_eq!(input("  \n"), Ok(Input::Nothing));
    assert_eq!(input("/reset\n"), Ok(Input::Reset));
    assert_eq!(input("/quit"), Ok(Input::Quit));
    assert_eq!(input("/temperature 0.5"), Ok(Input::Temperature(0.5)));
    assert_eq!(
        input("/temperature warm"),
        Err("bad value for /temperature: warm".to_string())
    );
    assert_eq!(input("/dance"), Err("unknown command: /dance".to_string()));
}
