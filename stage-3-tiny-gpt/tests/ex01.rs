use tiny_gpt::Value;

#[test]
fn holds_a_number() {
    let x = Value::new(3.0);
    assert_eq!(x.data(), 3.0);
    assert_eq!(x.grad(), 0.0);
}

#[test]
fn clones_share_the_same_node() {
    let x = Value::new(3.0);
    let y = x.clone();
    y.set_data(5.0);
    y.set_grad(2.0);
    assert_eq!(x.data(), 5.0);
    assert_eq!(x.grad(), 2.0);
}

#[test]
fn same_is_not_equal() {
    let x = Value::new(3.0);
    assert!(x.is_same(&x.clone()));
    assert!(!x.is_same(&Value::new(3.0)));
}
