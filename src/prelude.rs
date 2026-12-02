//! # Prelude Crate
//! Very much ALWAYS used and non name blocking usages that has been imported too many times to be placed here.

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
pub use macroquad::math::*;
pub use macroquad::color::*;
pub use macroquad::shapes::*;
pub use macroquad::models::*;
pub use macroquad::texture::*;
pub use anyhow::{Ok, Result, Context, anyhow};
pub use thiserror::Error;

//? Depends: Standard Rust

//? Depends: Internal Source