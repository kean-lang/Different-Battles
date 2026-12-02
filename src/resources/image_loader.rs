/*
    * Copyright (c) 2026 Different Battles
    *
    * This source code is licensed for personal and educational use unless
    * otherwise stated by the project owner. All rights reserved.
    *
    * Usage:
    * - You may view, modify, and run this code for personal or non-commercial
    *   development purposes.
    * - Redistribution or commercial use requires explicit permission from the
    *   copyright holder.
*/

//? Depends: External Source
use image::ImageReader;

//? Depends: Standard Rust

//? Depends: Internal Source
use crate::prelude::{Result, Context};




pub fn load_rgba8<const N: usize>(path: &str) -> Result<[u8; N]> {
          let image = ImageReader::open(path)
                    .with_context(|| format!("Failed to open image: {path}"))?
                    .decode()
                    .with_context(|| format!("Failed to decode image: {path}"))?
                    .to_rgba8()
                    .into_raw();

          image.try_into()
                    .map_err(|image: Vec<u8>| {
                              anyhow::anyhow!(
                                        "Invalid image size: expected {N} bytes, got {}",
                                        image.len()
                              )
                    }
          )
}