use tiny_gpt::Value;
use tiny_gpt::ex05_model::*;
use tiny_gpt::rng::Rng;

const CONFIG: Config = Config {
    vocab_size: 5,
    context: 4,
    width: 8,
    heads: 2,
    layers: 2,
};

fn model() -> Gpt {
    let mut rng = Rng::new(1);
    Gpt::new(CONFIG, || rng.normal(0.3))
}

fn vector(numbers: &[f64]) -> Vec<Value> {
    numbers.iter().map(|&n| Value::new(n)).collect()
}

fn numbers(values: &[Value]) -> Vec<f64> {
    values.iter().map(Value::data).collect()
}

/// The scores after reading all the tokens.
fn read(model: &Gpt, tokens: &[usize]) -> Vec<Value> {
    let mut memory = Memory::default();
    let mut scores = Vec::new();
    for (position, &token) in tokens.iter().enumerate() {
        scores = model.forward(token, position, &mut memory);
    }
    scores
}

#[test]
fn attention_mixes_the_values() {
    let (same, a, b) = (
        vector(&[1.0, 1.0]),
        vector(&[2.0, 0.0]),
        vector(&[4.0, 6.0]),
    );
    // Equal keys get equal weights.
    let mixed = attention(&same, &[&same, &same], &[&a, &b]);
    assert_eq!(numbers(&mixed), [3.0, 3.0]);
}

#[test]
fn attention_prefers_matching_keys() {
    let query = vector(&[2.0, 0.0]);
    let (key_a, key_b) = (vector(&[1.0, 0.0]), vector(&[0.0, 1.0]));
    let (a, b) = (vector(&[1.0, 0.0]), vector(&[0.0, 1.0]));
    let mixed = numbers(&attention(&query, &[&key_a, &key_b], &[&a, &b]));
    // Scores of 2 / sqrt(2) and 0.
    let expected = 1.0 / (1.0 + (-2f64.sqrt()).exp());
    assert!((mixed[0] - expected).abs() < 1e-9, "{mixed:?}");
    assert!((mixed[1] - (1.0 - expected)).abs() < 1e-9, "{mixed:?}");
}

#[test]
fn counts_parameters() {
    // Embeddings and head: 5*8 + 4*8 + 5*8. Each layer: 4 * 8*8 + 2 * 32*8.
    assert_eq!(model().parameters().len(), 112 + 2 * 768);
}

#[test]
fn parameters_are_shared_with_the_model() {
    let model = model();
    let before = numbers(&read(&model, &[1, 2]));
    for parameter in model.parameters() {
        parameter.set_data(0.0);
    }
    assert_ne!(numbers(&read(&model, &[1, 2])), before);
    assert_eq!(numbers(&read(&model, &[1, 2])), [0.0; 5]);
}

#[test]
fn earlier_tokens_and_their_order_matter() {
    let model = model();
    assert_eq!(read(&model, &[1, 2, 3]).len(), 5);
    assert_ne!(
        numbers(&read(&model, &[1, 2, 3])),
        numbers(&read(&model, &[4, 2, 3]))
    );
    assert_ne!(
        numbers(&read(&model, &[1, 2, 3])),
        numbers(&read(&model, &[2, 1, 3]))
    );
}

#[test]
fn heads_are_separate() {
    let build = |heads| {
        let mut rng = Rng::new(1);
        Gpt::new(Config { heads, ..CONFIG }, || rng.normal(0.3))
    };
    // The same weights, cut up differently.
    assert_ne!(
        numbers(&read(&build(1), &[1, 2])),
        numbers(&read(&build(2), &[1, 2]))
    );
}

#[test]
fn every_parameter_gets_the_right_gradient() {
    let model = model();
    let tokens = [1, 3, 0, 2];
    let parameters = model.parameters();
    read(&model, &tokens)[2].backward();
    let gradients: Vec<f64> = parameters.iter().map(Value::grad).collect();
    let step = 1e-5;
    // Every 37th is enough to touch each matrix.
    for (parameter, gradient) in parameters.iter().zip(gradients).step_by(37) {
        let original = parameter.data();
        parameter.set_data(original + step);
        let above = read(&model, &tokens)[2].data();
        parameter.set_data(original - step);
        let below = read(&model, &tokens)[2].data();
        parameter.set_data(original);
        let measured = (above - below) / (2.0 * step);
        assert!(
            (gradient - measured).abs() < 1e-5,
            "{gradient} is not {measured}"
        );
    }
}

#[test]
fn matches_another_implementation() {
    // Worked out separately in Python. If only this test fails, look for a
    // missing rms_norm, or a residual connection that isn't added.
    let mut count = 0.0;
    let model = Gpt::new(CONFIG, || {
        count += 1.0;
        f64::sin(count) * 0.5
    });
    let expected = [1.50002, 2.517706, -2.232673, -1.867998, 2.77626];
    for (score, expected) in numbers(&read(&model, &[1, 3, 0])).iter().zip(expected) {
        assert!((score - expected).abs() < 1e-4, "{score} is not {expected}");
    }
}
