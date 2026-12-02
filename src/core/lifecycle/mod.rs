//!# Lifecycle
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
use std::cell::RefCell;
use std::rc::Rc;

//? Depends: Internal Source
use super::context::{ContextProvider, ControllerContext, ComponentContext};
use super::components::{InputListener, InputAction};
use crate::world::{TerrainChunk, ChunkCoordinate};
use super::controllers::CameraController;
use crate::utilities;




//? Export: Module Source Import
mod initialize;
mod cleanup;
mod begin;

//? Export: Named Use Export
pub use initialize::initialize;
pub use cleanup::cleanup;
pub use begin::begin;