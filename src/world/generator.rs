/*
          * Copyright (c) 2026 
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
use noise::{NoiseFn, Perlin};

//? Depends: Standard Rust

//? Depends: Internal Source
use crate::prelude::*;




///# Generator *trait*
/// A trait that unites all Generators to one clan.
pub trait Generator {
          fn get_raiseness(&self, position: Vec2) -> f32;
}




///# Perlin Noise Generator
/// A generator type that generates values given the points.
/// 
///### Implements:
/// - Generator *trait*
pub struct PerlinNoiseGenerator {
          noise: Perlin,
          frequency: f64,
          amplitude: f32
} impl PerlinNoiseGenerator {
          pub fn new(
                    seed_needed_for_growing_stuff_in_the_generator: u32,
                    frequency: f64,
                    amplitude: f32,
          ) -> Self {
                    Self { 
                              noise: Perlin::new(seed_needed_for_growing_stuff_in_the_generator),
                              frequency,
                              amplitude
                    }
          }
}


//* Funtional Methods  */
impl Generator for PerlinNoiseGenerator {
          fn get_raiseness(&self, position: Vec2) -> f32 {
                    let value = self.noise.get([
                              position.x as f64 * self.frequency,
                              position.y as f64 * self.frequency,
                    ]);

                    value as f32 * self.amplitude
          }
}