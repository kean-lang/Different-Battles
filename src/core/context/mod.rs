//!# Context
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
use super::components::InputListener;
use super::controllers::CameraController;




//? Export: Module Source Import
mod provider;

//? Export: Named Use Export
pub use provider::{ContextProvider, ComponentContext, ControllerContext};