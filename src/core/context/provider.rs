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
use super::{CameraController, InputListener};




#[derive(Debug)]
pub struct ComponentContext {
          pub input: InputListener
}
#[derive(Debug)]
pub struct ControllerContext {
          pub camera: CameraController
}




#[derive(Debug)]
pub struct ContextProvider {
          pub components: ComponentContext,
          pub controllers: ControllerContext
} impl ContextProvider {
          pub fn new(components: ComponentContext, controllers: ControllerContext) -> Self {
                    Self {
                              components,
                              controllers
                    }
          }
}


impl ContextProvider {
          pub fn deconstruct_mut(&mut self) -> (&mut CameraController, &mut InputListener) {
                    (
                              &mut self.controllers.camera,
                              &mut self.components.input,
                    )
          }
}