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

use macroquad::math::ivec2;
//? Depends: External Source
use macroquad::window::{clear_background, next_frame, set_fullscreen};
use macroquad::camera::{set_camera, set_default_camera};
use macroquad::models::draw_grid;
use macroquad::color::{BLACK, RED, BLUE};

//? Depends: Standard Rust

//? Depends: Internal Source
use super::*;




pub async fn begin(context_provider: &Rc<RefCell<ContextProvider>>) {
          //? The screen should be fullscreen at this point
          set_fullscreen(true);


          let mut context = context_provider.borrow_mut();

          let (
                    camera,
                    input_listener
          ) = context.deconstruct_mut();


          let chunk1 = TerrainChunk::new(ChunkCoordinate(ivec2(0, 0)));

          loop {
                    if input_listener.pressed.contains(&InputAction::Stop) {
                              break;
                    }

                    clear_background(BLACK);

                    input_listener.update();
                    camera.update(&input_listener);

                    set_camera(camera.context());


                    chunk1.render();    


                    draw_grid(255, 1.0, RED, BLUE);


                    set_default_camera();

                    next_frame().await;
          }
}