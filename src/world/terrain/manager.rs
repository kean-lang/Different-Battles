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
use std::collections::HashMap;

//? Depends: Internal Source
use super::{TerrainChunk, Generator, ChunkCoordinate};
use crate::prelude::*;




///# Terrain Manager
/// Manages chunks and updates them, responsible for generating too!
pub struct TerrainManager<'a> {
          raise_generator: &'a dyn Generator,
          pub chunks: HashMap<ChunkCoordinate, TerrainChunk>,
} impl<'a> TerrainManager<'a> {
          ///# `new` Manager
          /// The manager needs a generator that implements the `Generator` *trait*.
          pub fn new(generator: &'a dyn Generator) -> Self {
                    Self {
                              raise_generator: generator,
                              chunks: HashMap::new()
                    }
          }
}


//* Functional Methods */
impl<'a> TerrainManager<'a> {
          ///# Render
          /// Update the render tick for this object!
          pub fn render(&self) {
                    for chunk in self.chunks.values().into_iter() {
                              chunk.render();
                    }
          }


          ///# Generate a Chunk
          /// Generates a chunk given by the coordinates, returns a `bool` wrapped in a `Result`.
          /// It returns a `Result` as maybe memory or a problem with generation has happened.
          pub fn generate(&mut self, chunk: ChunkCoordinate) -> Result<bool> {
                    if self.chunks.contains_key(&chunk) {
                              Err
                    }
          }
}