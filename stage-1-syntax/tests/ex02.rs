use rust_step1::ex02_control_flow::*;

#[test]
fn temperatures() {
    assert_eq!(describe_temperature(0.0), "focused");
    assert_eq!(describe_temperature(0.3), "balanced");
    assert_eq!(describe_temperature(0.99), "balanced");
    assert_eq!(describe_temperature(1.0), "creative");
}

#[test]
fn multiples() {
    assert_eq!(sum_of_multiples(0), 0);
    assert_eq!(sum_of_multiples(5), 8);
    assert_eq!(sum_of_multiples(15), 60);
}

#[test]
fn powers() {
    assert_eq!(next_power_of_two(0), 1);
    assert_eq!(next_power_of_two(1), 1);
    assert_eq!(next_power_of_two(5), 8);
    assert_eq!(next_power_of_two(64), 64);
}
