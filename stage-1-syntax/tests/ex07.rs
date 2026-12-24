use rust_step1::ex07_errors::*;

#[test]
fn temperatures() {
    assert_eq!(parse_temperature("0.7"), Ok(0.7));
    assert_eq!(parse_temperature("0"), Ok(0.0));
    assert_eq!(parse_temperature("2.0"), Ok(2.0));
    assert_eq!(
        parse_temperature("hot"),
        Err("not a number: hot".to_string())
    );
    assert_eq!(
        parse_temperature("3.5"),
        Err("out of range: 3.5".to_string())
    );
    assert_eq!(parse_temperature("-1"), Err("out of range: -1".to_string()));
}

#[test]
fn settings() {
    assert_eq!(parse_setting("temperature=0.7"), Ok(0.7));
    assert_eq!(parse_setting("temperature"), Err("missing '='".to_string()));
    assert_eq!(
        parse_setting("colour=1"),
        Err("unknown setting: colour".to_string())
    );
    assert_eq!(
        parse_setting("temperature=hot"),
        Err("not a number: hot".to_string())
    );
}
