use tiny_gpt::Value;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a} is not {b}");
}

#[test]
fn arithmetic() {
    let (a, b) = (Value::new(6.0), Value::new(-4.0));
    close((&a + &b).data(), 2.0);
    close((&a * &b).data(), -24.0);
    close((-&a).data(), -6.0);
    close((&a - &b).data(), 10.0);
    close((&a / &b).data(), -1.5);
    // Both are still ours.
    close(a.data() + b.data(), 2.0);
}

#[test]
fn functions() {
    let x = Value::new(4.0);
    close(x.powf(0.5).data(), 2.0);
    close(x.exp().data(), 4f64.exp());
    close(x.ln().data(), 4f64.ln());
    close(x.relu().data(), 4.0);
    close(Value::new(-4.0).relu().data(), 0.0);
}

#[test]
fn sums() {
    let total: Value = [1.0, 2.0, 3.5].into_iter().map(Value::new).sum();
    close(total.data(), 6.5);
    let nothing: Value = std::iter::empty().sum();
    close(nothing.data(), 0.0);
}
