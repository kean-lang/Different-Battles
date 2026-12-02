//!# Terrain
#![doc = include_str!("docs.md")]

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

//? Depends: Standard Rust

//? Depends: Internal Source
use super::consts;
use super::{PerlinNoiseGenerator, Generator};




//? Export: Module Source Import
mod manager;
mod chunk;

//? Export: Named Use Export
pub use manager::TerrainManager;
pub use chunk::{TerrainChunk, ChunkCoordinate};