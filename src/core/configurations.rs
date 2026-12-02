//!# Configurations
//!### `Configuration` set for core functionalities.
//! A module that stores the sources for all core configurations the system needs to function and work in the most proper way.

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
use macroquad::window::Conf;
use miniquad::conf::Icon;

//? Depends: Standard Rust

//? Depends: Internal Source
use crate::resources::image::load_rgba8;




pub fn window() -> Conf {
          Conf {
                    window_title: String::from("Different Battles"),
                    window_resizable: false,
                    window_height: 1,
                    window_width: 1,
                    fullscreen: true,
                    icon: Some(Icon {
                              small: load_rgba8("assets/images/logo/logo_16x16.png")
                                        .unwrap(), //? Why unwrap? Becuase a logo is an asset that needs to be untouched and handled
                                        //? by the dev carefully
                                        
                              medium: load_rgba8("assets/images/logo/logo_32x32.png")
                                        .unwrap(), //? Why unwrap? Becuase a logo is an asset that needs to be untouched and handled
                                        //? by the dev carefully
                                        
                              big: load_rgba8("assets/images/logo/logo_64x64.png")
                                        .unwrap()  //? Why unwrap? Becuase a logo is an asset that needs to be untouched and handled
                                        //? by the dev carefully
                    }),
                    ..Default::default()
          }
}