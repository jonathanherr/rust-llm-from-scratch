use tiny_gpt::Value;
use tiny_gpt::ex06_optim::*;

fn with_gradients(numbers: &[(f64, f64)]) -> Vec<Value> {
    numbers
        .iter()
        .map(|&(data, grad)| {
            let value = Value::new(data);
            value.set_grad(grad);
            value
        })
        .collect()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} is not {b}");
}

#[test]
fn zeroes_gradients() {
    let parameters = with_gradients(&[(1.0, 2.0), (3.0, 4.0)]);
    Sgd.zero_grad(&parameters);
    assert!(parameters.iter().all(|p| p.grad() == 0.0));
    assert_eq!(parameters[1].data(), 3.0);
}

#[test]
fn sgd_steps_downhill() {
    let parameters = with_gradients(&[(1.0, 2.0), (1.0, -4.0)]);
    Sgd.step(&parameters, 0.1);
    close(parameters[0].data(), 0.8);
    close(parameters[1].data(), 1.4);
}

#[test]
fn adam_first_step_ignores_the_size_of_the_gradient() {
    let parameters = with_gradients(&[(1.0, 1000.0), (1.0, -0.001)]);
    Adam::default().step(&parameters, 0.1);
    close(parameters[0].data(), 0.9);
    close(parameters[1].data(), 1.0 + 0.1 * 0.001 / (0.001 + 1e-8));
}

#[test]
fn adam_remembers() {
    let parameters = with_gradients(&[(0.0, 1.0)]);
    let mut adam = Adam::default();
    adam.step(&parameters, 0.1);
    parameters[0].set_grad(-1.0);
    adam.step(&parameters, 0.1);
    // mean = 0.85 * 0.15 - 0.15 = -0.0225, corrected by 1 - 0.85^2 = 0.2775.
    close(parameters[0].data(), -0.1 + 0.1 * 0.0225 / 0.2775);
}

/// Works with any optimizer: `dyn` is a virtual call, like in C++ or Java.
fn minimise(optimizer: &mut dyn Optimizer) -> f64 {
    let x = vec![Value::new(5.0)];
    let target = Value::new(2.0);
    for _ in 0..500 {
        (&x[0] - &target).powf(2.0).backward();
        optimizer.step(&x, 0.05);
        optimizer.zero_grad(&x);
    }
    x[0].data()
}

#[test]
fn both_find_the_minimum() {
    assert!((minimise(&mut Sgd) - 2.0).abs() < 0.01);
    assert!((minimise(&mut Adam::default()) - 2.0).abs() < 0.01);
}
