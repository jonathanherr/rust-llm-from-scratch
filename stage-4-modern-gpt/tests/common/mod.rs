//! Helpers shared by the tests. Nothing to fill in here.
#![allow(dead_code)]

use candle_core::{Device, Result, Tensor};
use candle_nn::VarMap;
use modern_gpt::{Gpt, GptConfig, checkpoint};

/// Numbers that look random but are the same every time.
pub fn noise(shape: &[usize], seed: usize) -> Tensor {
    let count: usize = shape.iter().product();
    let numbers: Vec<f32> = (0..count)
        .map(|i| ((i * 7919 + seed * 104_729 + 1) as f32 * 0.618_034).sin())
        .collect();
    Tensor::from_vec(numbers, shape, &Device::Cpu).unwrap()
}

/// New models have layers that start at zero. Fill every weight with noise, so
/// that every part of the model matters.
pub fn randomise(weights: &VarMap) {
    let map = weights.data().lock().unwrap();
    let mut names: Vec<_> = map.keys().cloned().collect();
    names.sort();
    for (seed, name) in names.iter().enumerate() {
        let var = &map[name];
        let values = (noise(var.dims(), seed) * 0.3).unwrap();
        var.set(&values).unwrap();
    }
}

pub fn small_config() -> GptConfig {
    GptConfig {
        vocab_size: 11,
        context: 16,
        depth: 2,
        width: 16,
        heads: 4,
        kv_heads: 2,
    }
}

pub fn small_model() -> (Gpt, VarMap) {
    let (model, weights) = checkpoint::create(small_config(), &Device::Cpu).unwrap();
    randomise(&weights);
    (model, weights)
}

pub fn numbers(x: &Tensor) -> Vec<f32> {
    x.flatten_all().unwrap().to_vec1().unwrap()
}

#[track_caller]
pub fn close(x: &Tensor, expected: &[f32], tolerance: f32) {
    let x = numbers(x);
    assert_eq!(x.len(), expected.len(), "wrong number of elements");
    for (i, (a, b)) in x.iter().zip(expected).enumerate() {
        assert!((a - b).abs() <= tolerance, "element {i}: {a} is not {b}");
    }
}

pub fn tensor(numbers: &[f32], shape: &[usize]) -> Tensor {
    Tensor::from_slice(numbers, shape, &Device::Cpu).unwrap()
}

/// (1, T) token ids.
pub fn tokens(ids: &[u32]) -> Result<Tensor> {
    Tensor::new(ids, &Device::Cpu)?.unsqueeze(0)
}
