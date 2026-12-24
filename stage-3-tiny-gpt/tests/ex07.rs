use tiny_gpt::ex05_model::{Config, Gpt};
use tiny_gpt::ex06_optim::{Adam, Optimizer};
use tiny_gpt::ex07_text::*;
use tiny_gpt::rng::Rng;

fn config(vocab: &CharVocab) -> Config {
    Config {
        vocab_size: vocab.size(),
        context: 6,
        width: 8,
        heads: 2,
        layers: 1,
    }
}

#[test]
fn vocabulary() {
    let vocab = CharVocab::new(&["cab", "bad"]);
    assert_eq!(vocab.size(), 5);
    assert_eq!(vocab.encode("dab"), Some(vec![4, 3, 0, 1, 4]));
    assert_eq!(vocab.encode(""), Some(vec![4, 4]));
    assert_eq!(vocab.encode("dog"), None);
}

#[test]
fn an_empty_model_guesses_evenly() {
    let vocab = CharVocab::new(&["abc"]);
    let model = Gpt::new(config(&vocab), || 0.0);
    let loss = sequence_loss(&model, &vocab.encode("cab").unwrap());
    assert!((loss.data() - 4f64.ln()).abs() < 1e-9);
}

#[test]
fn long_names_stop_at_the_context() {
    let vocab = CharVocab::new(&["abc"]);
    let mut rng = Rng::new(3);
    let model = Gpt::new(config(&vocab), || rng.normal(0.3));
    let loss = |name: &str| sequence_loss(&model, &vocab.encode(name).unwrap()).data();
    // They only differ after the first 6 predictions.
    assert_eq!(loss("abcabcaaa"), loss("abcabcbbb"));
}

#[test]
fn picks() {
    let probabilities = [0.2, 0.5, 0.3];
    assert_eq!(pick(&probabilities, 0.0), 0);
    assert_eq!(pick(&probabilities, 0.3), 1);
    assert_eq!(pick(&probabilities, 0.9), 2);
    assert_eq!(pick(&[0.0, 1.0], 0.0), 1);
    assert_eq!(pick(&[0.3, 0.3], 0.99), 1);
}

#[test]
fn learns_names_by_heart() {
    let names = ["anna", "bob"];
    let vocab = CharVocab::new(&names);
    let mut rng = Rng::new(7);
    let model = Gpt::new(config(&vocab), || rng.normal(0.08));
    let parameters = model.parameters();
    let mut optimizer = Adam::default();
    for step in 0..150 {
        let tokens = vocab.encode(names[step % 2]).unwrap();
        sequence_loss(&model, &tokens).backward();
        optimizer.step(&parameters, 0.02);
        optimizer.zero_grad(&parameters);
    }
    for _ in 0..5 {
        let name = generate(&model, &vocab, 0.2, || rng.uniform());
        assert!(names.contains(&name.as_str()), "it made up {name:?}");
    }
}

#[test]
fn generated_names_fit_the_context() {
    let vocab = CharVocab::new(&["abc"]);
    let model = Gpt::new(config(&vocab), || 0.0);
    // Always picks "a", so the end never comes up.
    assert_eq!(generate(&model, &vocab, 1.0, || 0.0), "aaaaaa");
}
