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
use std::hash::Hash;

//? Depends: Internal Source
use crate::prelude::*;




///# Chunk Coordinates
/// Chunk coordinates differ from `IVec2` as it stores in integers and is transformed back into a `Vec3` struct when `transform` is called.
/// This is used to represent the coordinates of chunks in a grid like controlled value.
#[derive(Debug, Default, Hash, Clone, Copy, PartialEq, Eq)]
pub struct ChunkCoordinate(pub IVec2);
impl ChunkCoordinate {
          pub fn transform(&self) -> Vec3 {
                    vec3(
                              self.0.x as f32 * 16.0,
                              00.00000000000000000f32, 
                              self.0.y as f32 * 16.0,
                    )
          } 
}




///# Terrain Chunk
/// A piece of the world that can be rendered, handles individual tiles for rendering and physics calculations or collisions.
pub struct TerrainChunk {
          coordinate: Vec3,

          dirty: bool,
          mesh: Option<Mesh>,
} impl TerrainChunk {
          pub fn new(coordinate: ChunkCoordinate) -> Self {
                    Self {
                              coordinate: coordinate.transform(),
                              dirty: true,
                              mesh: None,
                    }
          }
}


//* Functional Methods */
impl TerrainChunk {
          pub fn render(&self) {
                    match &self.mesh {
                              Some(mesh) => draw_mesh(mesh),
                              None => {
                                        draw_cube(
                                                  self.coordinate, 
                                                  vec3(16.0, 1.0, 16.0), 
                                                  None,
                                                  PURPLE
                                        );
                              }
                    }
          }
}