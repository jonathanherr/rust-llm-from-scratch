use tiny_gpt::Value;
use tiny_gpt::ex04_layers::*;

fn vector(numbers: &[f64]) -> Vec<Value> {
    numbers.iter().map(|&n| Value::new(n)).collect()
}

fn close(values: &[Value], expected: &[f64]) {
    assert_eq!(values.len(), expected.len());
    for (value, expected) in values.iter().zip(expected) {
        assert!(
            (value.data() - expected).abs() < 1e-4,
            "{values:?} is not {expected:?}"
        );
    }
}

#[test]
fn matrices() {
    let mut next = 0.0;
    let m = matrix(2, 3, &mut || {
        next += 1.0;
        next
    });
    assert_eq!(m.len(), 2);
    close(&m[0], &[1.0, 2.0, 3.0]);
    close(&m[1], &[4.0, 5.0, 6.0]);
}

#[test]
fn vectors() {
    let (a, b) = (vector(&[1.0, 2.0, 3.0]), vector(&[4.0, 5.0, 6.0]));
    close(&[dot(&a, &b)], &[32.0]);
    close(&add(&a, &b), &[5.0, 7.0, 9.0]);
}

#[test]
fn matrix_times_vector() {
    let weights = vec![
        vector(&[1.0, 2.0]),
        vector(&[3.0, 4.0]),
        vector(&[0.0, -1.0]),
    ];
    close(
        &linear(&weights, &vector(&[10.0, 1.0])),
        &[12.0, 34.0, -1.0],
    );
}

#[test]
fn probabilities() {
    close(&softmax(&vector(&[0.0, 0.0])), &[0.5, 0.5]);
    close(
        &softmax(&vector(&[1.0, 2.0, 3.0])),
        &[0.09003, 0.24473, 0.66524],
    );
    // Without subtracting the largest score first, this is infinity / infinity.
    close(&softmax(&vector(&[1000.0, 1000.0])), &[0.5, 0.5]);
}

#[test]
fn normalises() {
    // The mean of the squares is (9 + 16) / 2 = 12.5.
    close(&rms_norm(&vector(&[3.0, 4.0])), &[0.84853, 1.13137]);
    close(&rms_norm(&vector(&[0.0, 0.0])), &[0.0, 0.0]);
}

#[test]
fn losses() {
    let even = vector(&[0.0; 27]);
    close(&[cross_entropy(&even, 5)], &[27f64.ln()]);
    let sure = vector(&[0.0, 20.0]);
    close(
        &[cross_entropy(&sure, 1), cross_entropy(&sure, 0)],
        &[0.0, 20.0],
    );
}

#[test]
fn loss_gradient_is_probability_minus_answer() {
    let scores = vector(&[1.0, 2.0, 3.0]);
    cross_entropy(&scores, 0).backward();
    let gradients: Vec<Value> = scores.iter().map(|s| Value::new(s.grad())).collect();
    close(&gradients, &[0.09003 - 1.0, 0.24473, 0.66524]);
}
