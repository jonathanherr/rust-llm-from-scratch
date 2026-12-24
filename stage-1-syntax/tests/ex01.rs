use rust_step1::ex01_basics::*;

#[test]
fn tokens_round_up() {
    assert_eq!(estimate_tokens(0), 0);
    assert_eq!(estimate_tokens(1), 1);
    assert_eq!(estimate_tokens(4), 1);
    assert_eq!(estimate_tokens(5), 2);
    assert_eq!(estimate_tokens(4000), 1000);
}

#[test]
fn percentages() {
    assert_eq!(percent_used(1, 4), 25.0);
    assert_eq!(percent_used(0, 10), 0.0);
    assert_eq!(percent_used(8, 8), 100.0);
    // Multiplying before casting would overflow a u32 here.
    assert_eq!(percent_used(2_000_000_000, 4_000_000_000), 50.0);
}
