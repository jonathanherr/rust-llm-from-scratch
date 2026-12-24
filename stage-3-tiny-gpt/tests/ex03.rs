use tiny_gpt::Value;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-5, "{a} is not {b}");
}

/// Compare the gradient with what happens if we nudge the input a little.
fn check(at: f64, f: impl Fn(&Value) -> Value) {
    let x = Value::new(at);
    f(&x).backward();
    let step = 1e-6;
    let above = f(&Value::new(at + step)).data();
    let below = f(&Value::new(at - step)).data();
    close(x.grad(), (above - below) / (2.0 * step));
}

#[test]
fn product_of_two() {
    let (a, b) = (Value::new(2.0), Value::new(-3.0));
    let c = &a * &b;
    c.backward();
    close(c.grad(), 1.0);
    close(a.grad(), -3.0);
    close(b.grad(), 2.0);
}

#[test]
fn each_operation() {
    let two = Value::new(2.0);
    check(1.5, |x| x + &two);
    check(1.5, |x| x * &two);
    check(1.5, |x| -x);
    check(1.5, |x| x - &two);
    check(1.5, |x| &two - x);
    check(1.5, |x| x / &two);
    check(1.5, |x| &two / x);
    check(1.5, |x| x.powf(3.0));
    check(1.5, |x| x.exp());
    check(1.5, |x| x.ln());
    check(1.5, |x| x.relu());
    check(-1.5, |x| x.relu());
    check(1.5, |x| [x.exp(), x.clone(), x.ln()].into_iter().sum());
}

#[test]
fn a_value_used_twice_gets_both_gradients() {
    check(3.0, |x| x + x);
    check(3.0, |x| x * x);
    check(0.7, |x| {
        let y = x * x;
        &(&y.exp() * &y) + &(x / &y)
    });
}

#[test]
fn each_value_is_visited_once() {
    // There are 2^60 paths from the end to the start. If this never finishes,
    // the same Value is being handled more than once.
    let x = Value::new(1.0);
    let mut y = x.clone();
    for _ in 0..60 {
        y = &y + &y;
    }
    y.backward();
    close(x.grad(), 2f64.powi(60));
}

#[test]
fn gradients_add_up_until_they_are_reset() {
    let x = Value::new(2.0);
    (&x * &x).backward();
    (&x * &x).backward();
    close(x.grad(), 8.0);
}
