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
use macroquad::input::KeyCode;

//? Depends: Standard Rust

//? Depends: Internal Source
use crate::prelude::*;
use super::*;



/// ## Initialize
/// ### **_Description:_**
/// Initialization part of the system, prepares resources, attaches components, creates a compiled `ContextProvider`, wraps the
/// created `ContextProvider` in a shell of `Rc` wrapping a `RefCell` for mutability. Also displays a noise loading splash screen.
/// :-)   
/// ### **_Details:_**
/// `Async`: YES,       
/// `Side Effect`: false,     
/// `Unsafe`: false,      
/// `Panics`: false,      
#[must_use]
pub async fn initialize() -> Rc<RefCell<ContextProvider>> {
          //? Ensure the windows position and sizing as at the right values
          utilities::center_window();


          //? Make sure to create system components and controllers
          let camera_controller = CameraController::new(
                    vec3(5.0, 5.0, 5.0), 
                    Vec3::ZERO,
                    2.0,
                    100.0,
                    0.01,
                    0.1
          );
          let mut input_listener = InputListener::new();


          input_listener.bind_many(&[KeyCode::W, KeyCode::Up], InputAction::CameraForward);
          input_listener.bind_many(&[KeyCode::S, KeyCode::Down], InputAction::CameraBackward);
          input_listener.bind_many(&[KeyCode::A, KeyCode::Left], InputAction::CameraLeft);
          input_listener.bind_many(&[KeyCode::D, KeyCode::Right], InputAction::CameraRight);

          input_listener.bind(KeyCode::Escape, InputAction::Stop);


          //? Systematic parts need to be fitted in this struct by this moment before building
          let components = ComponentContext {
                    input: input_listener
          };
          let controllers = ControllerContext { 
                    camera: camera_controller
          };





          Rc::new(
                    RefCell::new(
                              ContextProvider::new(components, controllers)
                    )
          )
}