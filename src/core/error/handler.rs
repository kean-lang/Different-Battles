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
use tinyfiledialogs::MessageBoxIcon;

//? Depends: Standard Rust
use std::fmt::Display;

//? Depends: Internal Source




pub struct ErrorHandler;
impl ErrorHandler {
          pub fn catch(error: impl Display) {
                    tinyfiledialogs::message_box_ok(
                              "Error", 
                              &error.to_string(), 
                              MessageBoxIcon::Error
                    );
          }

          pub fn crash(error: impl Display) {
                    tinyfiledialogs::message_box_ok(
                              "Intentional Crash", 
                              &error.to_string(), 
                              MessageBoxIcon::Error
                    );
                    panic!()
          }
}