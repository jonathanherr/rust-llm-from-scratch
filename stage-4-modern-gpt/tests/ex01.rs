mod common;

use candle_core::{Device, Result, Tensor};
use common::{close, numbers, tensor};
use modern_gpt::ex01_tensors::*;

#[test]
fn normalises_each_vector() -> Result<()> {
    let x = tensor(&[3.0, 4.0, 30.0, 40.0], &[2, 2]);
    let y = rms_norm(&x)?;
    assert_eq!(y.dims(), [2, 2]);
    close(&y, &[0.8485, 1.1314, 0.8485, 1.1314], 1e-4);
    close(&rms_norm(&tensor(&[0.0; 4], &[1, 1, 4]))?, &[0.0; 4], 0.0);
    Ok(())
}

#[test]
fn mask_without_a_past() -> Result<()> {
    let mask = causal_mask(0, 3, &Device::Cpu)?;
    assert_eq!(mask.dims(), [3, 3]);
    let no = f32::NEG_INFINITY;
    assert_eq!(numbers(&mask), [0.0, no, no, 0.0, 0.0, no, 0.0, 0.0, 0.0]);
    Ok(())
}

#[test]
fn mask_with_a_past() -> Result<()> {
    let mask = causal_mask(2, 2, &Device::Cpu)?;
    assert_eq!(mask.dims(), [2, 4]);
    let no = f32::NEG_INFINITY;
    assert_eq!(numbers(&mask), [0.0, 0.0, 0.0, no, 0.0, 0.0, 0.0, 0.0]);
    Ok(())
}

#[test]
fn repeats_heads_side_by_side() -> Result<()> {
    // One batch, two heads, one token, two numbers.
    let x = tensor(&[1.0, 2.0, 3.0, 4.0], &[1, 2, 1, 2]);
    let y = repeat_heads(&x, 2)?;
    assert_eq!(y.dims(), [1, 4, 1, 2]);
    assert_eq!(numbers(&y), [1.0, 2.0, 1.0, 2.0, 3.0, 4.0, 3.0, 4.0]);
    assert_eq!(numbers(&repeat_heads(&x, 1)?), numbers(&x));
    Ok(())
}

#[test]
fn loss_of_a_batch() -> Result<()> {
    let targets = Tensor::new(&[[0u32, 1, 2], [2, 1, 0]], &Device::Cpu)?;
    let even = tensor(&[0.0; 24], &[2, 3, 4]);
    close(&batch_loss(&even, &targets)?, &[4f32.ln()], 1e-5);
    Ok(())
}
