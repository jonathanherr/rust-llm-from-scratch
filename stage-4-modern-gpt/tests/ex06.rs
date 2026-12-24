mod common;

use candle_core::{Device, Result, Tensor, Var};
use common::{close, noise, numbers, small_model, tensor};
use modern_gpt::ex06_muon::*;

/// The row vectors of the result should have a length near 1, and be close to
/// at right angles to each other.
fn check_orthogonal(x: &Tensor) -> Result<()> {
    let size = x.dim(0)?;
    let products = x.matmul(&x.t()?)?.to_vec2::<f32>()?;
    for (i, row) in products.iter().enumerate() {
        for (j, &product) in row.iter().enumerate() {
            let expected = if i == j { 1.0 } else { 0.0 };
            assert!(
                (product - expected).abs() < 0.5,
                "{i}, {j} of {size}: {product}"
            );
        }
    }
    Ok(())
}

#[test]
fn evens_out_the_directions() -> Result<()> {
    // One direction is 20 times stronger than the other.
    let x = tensor(&[20.0, 0.0, 0.0, 0.0, 1.0, 0.0], &[2, 3]);
    let y = orthogonalise(&x)?;
    assert_eq!(y.dims(), [2, 3]);
    let y = numbers(&y);
    assert!(
        (0.5..1.5).contains(&y[0]) && (0.5..1.5).contains(&y[4]),
        "{y:?}"
    );
    Ok(())
}

#[test]
fn wide_and_tall() -> Result<()> {
    let wide = noise(&[4, 32], 3);
    check_orthogonal(&orthogonalise(&wide)?)?;
    let tall = orthogonalise(&wide.t()?.contiguous()?)?;
    assert_eq!(tall.dims(), [32, 4]);
    check_orthogonal(&tall.t()?.contiguous()?)
}

#[test]
fn size_does_not_matter() -> Result<()> {
    let x = noise(&[4, 8], 3);
    let expected = numbers(&orthogonalise(&x)?);
    close(&orthogonalise(&(x * 1000.0)?)?, &expected, 1e-3);
    Ok(())
}

#[test]
fn steps() -> Result<()> {
    let weights = Var::from_tensor(&noise(&[4, 8], 1))?;
    let before = numbers(&weights);
    let direction = noise(&[4, 8], 2);
    let mut muon = Muon::new(vec![weights.clone()], 0.1)?;
    let gradients = (weights.as_tensor() * &direction)?.sum_all()?.backward()?;
    muon.step(&gradients)?;
    // On the first step, only the direction of the gradient counts.
    let step = numbers(&orthogonalise(&direction)?);
    let expected: Vec<f32> = before.iter().zip(step).map(|(w, s)| w - 0.1 * s).collect();
    close(&weights, &expected, 1e-4);

    // Without any gradient, nothing should happen.
    let other = Var::from_tensor(&noise(&[2, 2], 1))?;
    let expected = numbers(&weights);
    muon.step(&other.as_tensor().sum_all()?.backward()?)?;
    close(&weights, &expected, 0.0);
    Ok(())
}

#[test]
fn momentum_carries_over() -> Result<()> {
    let weights = Var::zeros((2, 2), candle_core::DType::F32, &Device::Cpu)?;
    let mut muon = Muon::new(vec![weights.clone()], 1.0)?;
    let step = |muon: &mut Muon, gradient: &Tensor| -> Result<()> {
        muon.step(&(weights.as_tensor() * gradient)?.sum_all()?.backward()?)
    };
    let (a, b) = (noise(&[2, 2], 1), noise(&[2, 2], 2));
    step(&mut muon, &a)?;
    let first = numbers(&weights);
    step(&mut muon, &b)?;
    // average = 0.95 * 0.05 a + 0.05 b, then 0.95 * average + 0.05 b.
    let mixed = ((a * (0.95 * 0.95 * 0.05))? + (b * (0.95 * 0.05 + 0.05))?)?;
    let second = numbers(&orthogonalise(&mixed)?);
    let expected: Vec<f32> = first.iter().zip(second).map(|(w, s)| w - s).collect();
    close(&weights, &expected, 1e-3);
    Ok(())
}

#[test]
fn splits_by_name() {
    let (_, weights) = small_model();
    let (muon, adam) = split_parameters(&weights);
    assert_eq!(muon.len(), 12);
    assert_eq!(adam.len(), 2);
    assert!(adam.iter().all(|var| var.dims() == [11, 16]));
}
