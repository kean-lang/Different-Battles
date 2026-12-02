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
use miniquad::window::{set_window_position, set_window_size, screen_size};

//? Depends: Standard Rust

//? Depends: Internal Source




pub fn center_window() {
          let (display_width, display_height) = screen_size();
          let display_width = display_width as u32;
          let display_height = display_height as u32;

          //? Make the sizing is half of the screen
          let new_window_width = display_width / 2;
          let new_window_height = display_height / 2;

          //? Make sure the position is at the center
          let new_window_x = (display_width - new_window_width) / 2;
          let new_window_y = (display_height - new_window_height) / 2;

          //* Now apply both values */
          set_window_position(new_window_x, new_window_y);
          set_window_size(new_window_width, new_window_height);
}