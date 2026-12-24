mod common;

use candle_core::{DType, Device, Result, Tensor};
use candle_nn::{VarBuilder, VarMap};
use common::{close, noise, numbers, randomise, small_config};
use modern_gpt::ex03_rope::Rope;
use modern_gpt::ex04_attention::*;

fn attention() -> Result<(Attention, Rope)> {
    let config = small_config();
    let weights = VarMap::new();
    let builder = VarBuilder::from_varmap(&weights, DType::F32, &Device::Cpu);
    let attention = Attention::new(&config, 0, builder)?;
    randomise(&weights);
    let rope = Rope::new(config.head_size(), config.context, &Device::Cpu)?;
    Ok((attention, rope))
}

#[test]
fn cache_grows() -> Result<()> {
    let mut cache = KvCache::new();
    assert_eq!(cache.len(0)?, 0);
    let (first, second) = (noise(&[1, 2, 3, 4], 0), noise(&[1, 2, 1, 4], 1));
    cache.append(0, first.clone(), first.clone())?;
    assert_eq!(cache.len(0)?, 3);
    assert_eq!(cache.len(1)?, 0);

    let doubled = (&second * 2.0)?;
    let (keys, values) = cache.append(0, second.clone(), doubled.clone())?;
    assert_eq!(cache.len(0)?, 4);
    assert_eq!(
        numbers(&keys),
        numbers(&Tensor::cat(&[&first, &second], 2)?)
    );
    assert_eq!(
        numbers(&values),
        numbers(&Tensor::cat(&[&first, &doubled], 2)?)
    );
    Ok(())
}

#[test]
fn keeps_the_shape() -> Result<()> {
    let (attention, rope) = attention()?;
    let y = attention.forward(&noise(&[3, 5, 16], 0), &rope, &mut KvCache::new())?;
    assert_eq!(y.dims(), [3, 5, 16]);
    Ok(())
}

#[test]
fn cannot_see_the_future() -> Result<()> {
    let (attention, rope) = attention()?;
    let x = noise(&[1, 5, 16], 0);
    let changed = Tensor::cat(&[&x.narrow(1, 0, 4)?, &noise(&[1, 1, 16], 9)], 1)?;
    let a = attention.forward(&x, &rope, &mut KvCache::new())?;
    let b = attention.forward(&changed, &rope, &mut KvCache::new())?;
    close(&a.narrow(1, 0, 4)?, &numbers(&b.narrow(1, 0, 4)?), 1e-6);
    assert_ne!(numbers(&a.narrow(1, 4, 1)?), numbers(&b.narrow(1, 4, 1)?));
    Ok(())
}

#[test]
fn can_see_the_past() -> Result<()> {
    let (attention, rope) = attention()?;
    let x = noise(&[1, 5, 16], 0);
    let changed = Tensor::cat(&[&noise(&[1, 1, 16], 9), &x.narrow(1, 1, 4)?], 1)?;
    let a = attention.forward(&x, &rope, &mut KvCache::new())?;
    let b = attention.forward(&changed, &rope, &mut KvCache::new())?;
    assert_ne!(numbers(&a.narrow(1, 4, 1)?), numbers(&b.narrow(1, 4, 1)?));
    Ok(())
}

#[test]
fn reading_in_pieces_gives_the_same_answer() -> Result<()> {
    let (attention, rope) = attention()?;
    let x = noise(&[2, 6, 16], 0);
    let whole = attention.forward(&x, &rope, &mut KvCache::new())?;
    let mut cache = KvCache::new();
    let mut pieces = Vec::new();
    for (start, length) in [(0, 3), (3, 1), (4, 2)] {
        pieces.push(attention.forward(&x.narrow(1, start, length)?, &rope, &mut cache)?);
    }
    close(&Tensor::cat(&pieces, 1)?, &numbers(&whole), 1e-5);
    Ok(())
}

#[test]
fn queries_and_keys_are_normalised() -> Result<()> {
    // With QK norm, making the input larger changes only the values. So the
    // result grows in proportion, and the attention pattern stays the same.
    let (attention, rope) = attention()?;
    let x = (noise(&[1, 5, 16], 0) * 10.0)?;
    let y = attention.forward(&x, &rope, &mut KvCache::new())?;
    let y10 = attention.forward(&(x * 10.0)?, &rope, &mut KvCache::new())?;
    close(&(y10 / 10.0)?, &numbers(&y), 1e-3);
    Ok(())
}

#[test]
fn matches_another_implementation() -> Result<()> {
    // Worked out separately in Python. If only this test fails, check that the
    // queries and the keys both go through RoPE and then rms_norm, and that the
    // scores are divided by the square root of the head size.
    let (attention, rope) = attention()?;
    let y = attention.forward(&noise(&[1, 5, 16], 0), &rope, &mut KvCache::new())?;
    let last = y.narrow(1, 4, 1)?.narrow(2, 0, 4)?;
    close(&last, &[0.1519, 0.137, 0.1255, 0.1194], 1e-3);
    Ok(())
}
