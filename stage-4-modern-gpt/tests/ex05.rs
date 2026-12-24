mod common;

use candle_core::{DType, Device, Result, Tensor};
use candle_nn::{Module, VarBuilder, VarMap};
use common::{close, noise, numbers, small_config, small_model, tensor, tokens};
use modern_gpt::ex05_model::Mlp;
use modern_gpt::{KvCache, checkpoint};

#[test]
fn mlp_squares_the_relu() -> Result<()> {
    let weights = VarMap::new();
    let builder = VarBuilder::from_varmap(&weights, DType::F32, &Device::Cpu);
    let mlp = Mlp::new(1, builder)?;
    {
        let map = weights.data().lock().unwrap();
        map["up.weight"].set(&tensor(&[1.0, 2.0, -1.0, 0.0], &[4, 1]))?;
        map["down.weight"].set(&tensor(&[1.0, 1.0, 1.0, 1.0], &[1, 4]))?;
    }
    // For 3: 9 + 36. For -3: only the third one is above zero, giving 9.
    close(
        &mlp.forward(&tensor(&[3.0, -3.0], &[1, 2, 1]))?,
        &[45.0, 9.0],
        1e-4,
    );
    Ok(())
}

#[test]
fn weights_have_the_right_names() -> Result<()> {
    let (_, weights) = small_model();
    let map = weights.data().lock().unwrap();
    let mut names: Vec<&str> = map.keys().map(String::as_str).collect();
    names.sort();
    let parts = [
        "attention.key",
        "attention.output",
        "attention.query",
        "attention.value",
        "mlp.down",
        "mlp.up",
    ];
    let mut expected: Vec<String> = Vec::new();
    for layer in 0..2 {
        expected.extend(parts.map(|part| format!("blocks.{layer}.{part}.weight")));
    }
    expected.extend(["embedding.weight".into(), "head.weight".into()]);
    assert_eq!(names, expected);
    Ok(())
}

#[test]
fn a_new_model_guesses_evenly() -> Result<()> {
    let (model, _) = checkpoint::create(small_config(), &Device::Cpu)?;
    let scores = model.forward(&tokens(&[1, 2, 3])?, &mut KvCache::new())?;
    assert_eq!(scores.dims(), [1, 3, 11]);
    assert_eq!(numbers(&scores), [0.0; 33]);
    Ok(())
}

#[test]
fn every_weight_gets_a_gradient() -> Result<()> {
    let (model, weights) = small_model();
    let scores = model.forward(&tokens(&[1, 2, 3, 4])?, &mut KvCache::new())?;
    let gradients = (&scores * noise(scores.dims(), 5))?.sum_all()?.backward()?;
    for (name, var) in weights.data().lock().unwrap().iter() {
        let gradient = gradients
            .get(var)
            .unwrap_or_else(|| panic!("no gradient for {name}"));
        let size = gradient.abs()?.sum_all()?.to_scalar::<f32>()?;
        assert!(
            size.is_finite() && size > 0.0,
            "{name} has a gradient of {size}"
        );
    }
    Ok(())
}

#[test]
fn reads_in_pieces() -> Result<()> {
    let (model, _) = small_model();
    let ids = [3, 1, 4, 1, 5, 9, 2, 6];
    let whole = model.forward(&tokens(&ids)?, &mut KvCache::new())?;
    let mut cache = KvCache::new();
    let mut pieces = vec![model.forward(&tokens(&ids[..5])?, &mut cache)?];
    for id in &ids[5..] {
        pieces.push(model.forward(&tokens(&[*id])?, &mut cache)?);
    }
    close(&Tensor::cat(&pieces, 1)?, &numbers(&whole), 1e-4);
    Ok(())
}

#[test]
fn normalises_before_the_head() -> Result<()> {
    // rms_norm makes the size of the embeddings irrelevant.
    let (model, weights) = small_model();
    let before = model.forward(&tokens(&[1, 2])?, &mut KvCache::new())?;
    let largest = before.abs()?.max_all()?.to_scalar::<f32>()?;
    // 16 numbers with a mean square of 1, times weights of at most 0.3.
    assert!(
        largest <= 16.0 * 0.3 + 1e-3,
        "scores of {largest} are too large"
    );
    {
        let map = weights.data().lock().unwrap();
        let embedding = &map["embedding.weight"];
        embedding.set(&(embedding.as_tensor() * 100.0)?)?;
    }
    let after = model.forward(&tokens(&[1, 2])?, &mut KvCache::new())?;
    close(&after, &numbers(&before), 0.05);
    Ok(())
}

#[test]
fn saves_and_loads() -> Result<()> {
    let (model, weights) = small_model();
    let folder = std::env::temp_dir().join(format!("modern-gpt-{}", std::process::id()));
    checkpoint::save(&folder, &model.config, &weights).unwrap();
    let loaded = checkpoint::load(&folder, &Device::Cpu);
    std::fs::remove_dir_all(&folder)?;
    let (loaded, _) = loaded.unwrap();
    let input = tokens(&[1, 2, 3])?;
    let expected = numbers(&model.forward(&input, &mut KvCache::new())?);
    assert_eq!(
        numbers(&loaded.forward(&input, &mut KvCache::new())?),
        expected
    );
    Ok(())
}

#[test]
fn matches_another_implementation() -> Result<()> {
    // Worked out separately in Python. If only this test fails, look for a
    // missing rms_norm.
    let (model, _) = small_model();
    let scores = model.forward(&tokens(&[3, 1, 4, 1])?, &mut KvCache::new())?;
    let last = scores.narrow(1, 3, 1)?.narrow(2, 0, 4)?;
    close(&last, &[0.7519, 0.819, 0.8816, 0.9398], 3e-3);
    Ok(())
}
