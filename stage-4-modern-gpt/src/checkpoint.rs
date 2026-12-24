//! Saving and loading models. Nothing to fill in here.
//!
//! A checkpoint is a folder with the settings as JSON and the weights in the
//! safetensors format, which most machine learning tools can read.

use std::error::Error;
use std::fs;
use std::path::Path;

use candle_core::{DType, Device};
use candle_nn::{VarBuilder, VarMap};

use crate::{Gpt, GptConfig};

/// Make a new model, along with the map that holds its weights.
pub fn create(config: GptConfig, device: &Device) -> candle_core::Result<(Gpt, VarMap)> {
    let weights = VarMap::new();
    let builder = VarBuilder::from_varmap(&weights, DType::F32, device);
    Ok((Gpt::new(config, builder)?, weights))
}

pub fn save(folder: &Path, config: &GptConfig, weights: &VarMap) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    fs::write(
        folder.join("config.json"),
        serde_json::to_string_pretty(config)?,
    )?;
    weights.save(folder.join("weights.safetensors"))?;
    Ok(())
}

pub fn load(folder: &Path, device: &Device) -> Result<(Gpt, VarMap), Box<dyn Error>> {
    let config = serde_json::from_str(&fs::read_to_string(folder.join("config.json"))?)?;
    let (model, mut weights) = create(config, device)?;
    weights.load(folder.join("weights.safetensors"))?;
    Ok((model, weights))
}
