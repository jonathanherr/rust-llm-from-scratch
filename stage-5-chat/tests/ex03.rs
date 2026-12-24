use candle_core::{Device, Result, Tensor, Var};
use chat::ex02_render::Rendered;
use chat::ex03_finetune::*;

fn rendered(tokens: &[u32], learn: &[u8]) -> Rendered {
    Rendered {
        tokens: tokens.to_vec(),
        learn: learn.iter().map(|&n| n == 1).collect(),
    }
}

#[test]
fn lays_out_rows() {
    let long = rendered(&[1, 2, 3, 4], &[0, 0, 1, 1]);
    let short = rendered(&[5, 6], &[0, 1]);
    let expected = ChatBatch {
        rows: 2,
        columns: 3,
        inputs: vec![1, 2, 3, 5, 0, 0],
        targets: vec![2, 3, 4, 6, 0, 0],
        weights: vec![0.0, 1.0, 1.0, 1.0, 0.0, 0.0],
    };
    assert_eq!(chat_batch(&[&long, &short], 100), expected);
}

#[test]
fn cuts_off_long_rows() {
    let long = rendered(&[1, 2, 3, 4], &[0, 0, 1, 1]);
    let expected = ChatBatch {
        rows: 1,
        columns: 2,
        inputs: vec![1, 2],
        targets: vec![2, 3],
        weights: vec![0.0, 1.0],
    };
    assert_eq!(chat_batch(&[&long], 2), expected);
}

fn number(x: &Tensor) -> f32 {
    x.to_scalar().unwrap()
}

#[test]
fn only_weighted_targets_count() -> Result<()> {
    let cpu = &Device::Cpu;
    // Three positions, two tokens to choose from.
    let scores = Tensor::new(&[[[0f32, 0.0], [0.0, 5.0], [9.0, 0.0]]], cpu)?;
    let targets = Tensor::new(&[[0u32, 0, 1]], cpu)?;
    let loss = |weights: [f32; 3]| -> Result<f32> {
        let weights = Tensor::new(&[weights], cpu)?;
        Ok(number(&weighted_loss(&scores, &targets, &weights)?))
    };
    let (first, second) = (2f32.ln(), (1.0 + 5f32.exp()).ln());
    assert!((loss([1.0, 0.0, 0.0])? - first).abs() < 1e-5);
    assert!((loss([0.0, 1.0, 0.0])? - second).abs() < 1e-5);
    // The average is over two targets, not three.
    assert!((loss([1.0, 1.0, 0.0])? - (first + second) / 2.0).abs() < 1e-5);
    Ok(())
}

#[test]
fn ignored_targets_get_no_gradient() -> Result<()> {
    let cpu = &Device::Cpu;
    let scores = Var::new(&[[[1f32, 0.0], [0.0, 1.0]]], cpu)?;
    let targets = Tensor::new(&[[0u32, 0]], cpu)?;
    let weights = Tensor::new(&[[0f32, 1.0]], cpu)?;
    let gradients = weighted_loss(&scores, &targets, &weights)?.backward()?;
    let gradient = gradients.get(&scores).unwrap().to_vec3::<f32>()?;
    assert_eq!(gradient[0][0], [0.0, 0.0]);
    assert!(gradient[0][1][0] < 0.0);
    Ok(())
}
