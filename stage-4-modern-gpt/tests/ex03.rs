mod common;

use candle_core::{Device, Result, Tensor};
use common::{close, noise, numbers, tensor};
use modern_gpt::ex03_rope::Rope;

#[test]
fn position_zero_does_not_turn() -> Result<()> {
    let rope = Rope::new(4, 8, &Device::Cpu)?;
    let x = noise(&[1, 2, 1, 4], 0);
    close(&rope.apply(&x, 0)?, &numbers(&x), 1e-6);
    Ok(())
}

#[test]
fn turns_by_the_right_angle() -> Result<()> {
    let rope = Rope::new(4, 8, &Device::Cpu)?;
    // Pair 0 is (1, 0) and pair 1 is (0, 1). At position 3 the angles are 3
    // and 3 / 10000^(2/4) = 0.03.
    let x = tensor(&[1.0, 0.0, 0.0, 1.0], &[1, 1, 1, 4]);
    let expected = [3f32.cos(), -0.03f32.sin(), 3f32.sin(), 0.03f32.cos()];
    close(&rope.apply(&x, 3)?, &expected, 1e-5);
    Ok(())
}

#[test]
fn start_shifts_the_positions() -> Result<()> {
    let rope = Rope::new(4, 8, &Device::Cpu)?;
    let x = noise(&[1, 2, 5, 4], 0);
    let whole = rope.apply(&x, 0)?;
    let tail = rope.apply(&x.narrow(2, 3, 2)?, 3)?;
    close(&tail, &numbers(&whole.narrow(2, 3, 2)?), 1e-6);
    Ok(())
}

#[test]
fn only_the_distance_matters() -> Result<()> {
    let rope = Rope::new(8, 32, &Device::Cpu)?;
    let (query, key) = (noise(&[1, 1, 1, 8], 1), noise(&[1, 1, 1, 8], 2));
    let score = |query_position, key_position| -> Result<Tensor> {
        let query = rope.apply(&query, query_position)?;
        (query * rope.apply(&key, key_position)?)?.sum_all()
    };
    let near = numbers(&score(5, 2)?);
    close(&score(25, 22)?, &near, 1e-5);
    assert!((numbers(&score(9, 2)?)[0] - near[0]).abs() > 1e-3);
    Ok(())
}
