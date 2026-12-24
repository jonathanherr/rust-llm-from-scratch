mod common;

use std::collections::HashSet;

use candle_core::Result;
use common::{close, numbers, small_model, tensor, tokens};
use modern_gpt::KvCache;
use modern_gpt::ex08_sampling::*;
use rand::SeedableRng;
use rand::rngs::StdRng;

const BEST: Sampling = Sampling {
    temperature: 0.0,
    top_k: 50,
};

fn rng() -> StdRng {
    StdRng::seed_from_u64(0)
}

#[test]
fn temperature_zero_takes_the_best() {
    assert_eq!(sample(&[1.0, 5.0, -2.0], BEST, &mut rng()), 1);
}

#[test]
fn top_k_leaves_out_the_rest() {
    let sampling = Sampling {
        temperature: 100.0,
        top_k: 2,
    };
    let mut rng = rng();
    let seen: HashSet<u32> = (0..200)
        .map(|_| sample(&[3.0, 0.0, 2.0, 1.0], sampling, &mut rng))
        .collect();
    assert_eq!(seen, HashSet::from([0, 2]));
}

#[test]
fn chances_follow_the_scores() {
    let mut rng = rng();
    // Weights of 3 and 1, so the first should come up 75% of the time.
    let mut share = |temperature: f32| {
        let sampling = Sampling {
            temperature,
            top_k: 10,
        };
        let scores = [3f32.ln() + 500.0, 500.0];
        let count = (0..4000)
            .filter(|_| sample(&scores, sampling, &mut rng) == 0)
            .count();
        count as f64 / 4000.0
    };
    assert!((share(1.0) - 0.75).abs() < 0.04);
    // At half the temperature the weights are 9 and 1.
    assert!((share(0.5) - 0.9).abs() < 0.03);
}

#[test]
fn next_scores_are_for_the_last_token() -> Result<()> {
    let (model, _) = small_model();
    let all = model.forward(&tokens(&[4, 2, 7])?, &mut KvCache::new())?;
    let expected = numbers(&all.narrow(1, 2, 1)?);
    let scores = model.next_scores(&[4, 2, 7], &mut KvCache::new())?;
    close(&tensor(&scores, &[11]), &expected, 1e-5);
    Ok(())
}

#[test]
fn generating_matches_reading_everything_again() -> Result<()> {
    let (model, _) = small_model();
    let mut all = vec![4, 2, 7];
    for _ in 0..6 {
        let scores = model.next_scores(&all, &mut KvCache::new())?;
        all.push(sample(&scores, BEST, &mut rng()));
    }
    assert_eq!(model.generate(&[4, 2, 7], 6, BEST, &mut rng())?, all[3..]);
    Ok(())
}

#[test]
fn stops_when_the_context_is_full() -> Result<()> {
    let (model, _) = small_model();
    assert_eq!(model.generate(&[1; 10], 100, BEST, &mut rng())?.len(), 6);
    assert!(model.generate(&[1; 16], 100, BEST, &mut rng())?.is_empty());
    assert!(model.generate(&[1], 0, BEST, &mut rng())?.is_empty());
    Ok(())
}
