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
use macroquad::camera::Camera3D;
use macroquad::input::mouse_wheel;

//? Depends: Standard Rust

//? Depends: Internal Source
use super::{InputListener, InputAction};
use crate::prelude::*;




///# Camera Controller
/// Controls the camera and listens for input actions and things.
#[derive(Debug)]
pub struct CameraController {
          context: Camera3D,
          move_speed: f32,
          min_zoom: f32,
          max_zoom: f32,
          zoom_speed: f32,
} impl CameraController {
          pub fn new(position: Vec3, target: Vec3, min_zoom: f32, max_zoom: f32, zoom_speed: f32, move_speed: f32) -> Self {
                    Self {
                              context: Camera3D {
                                        position,
                                        target,
                                        up: vec3(0.0, 1.0, 0.0),
                                        ..Default::default()
                              },
                              move_speed,
                              min_zoom,
                              max_zoom,
                              zoom_speed
                    }
          }
}


impl CameraController {
          pub fn move_camera(&mut self, offset: Vec3) {
                    self.context.position = self.context.position + offset;
                    self.context.target = self.context.target + offset;
          }

          pub fn update(&mut self, listener: &InputListener) {
                    let ss = self.move_speed;

                    if listener.held.contains(&InputAction::CameraForward) {
                              self.move_camera(vec3(-ss, 0.0, -ss));
                    }
                    if listener.held.contains(&InputAction::CameraBackward) {
                              self.move_camera(vec3(ss, 0.0, ss));
                    }
                    if listener.held.contains(&InputAction::CameraLeft) {
                              self.move_camera(vec3(-ss, 0.0, ss));
                    }
                    if listener.held.contains(&InputAction::CameraRight) {
                              self.move_camera(vec3(ss, 0.0, -ss));
                    }

                    let (_, wheel_y) = mouse_wheel();

                    let direction = (self.context.position - self.context.target).normalize();
                    let distance = self.context.position.distance(self.context.target);
                    let new_distance = 
                              (distance - wheel_y * self.zoom_speed).clamp(self.min_zoom, self.max_zoom);
                    
                    self.context.position = self.context.target + direction * new_distance;
          }


          #[inline]
          pub fn context(&self) -> &Camera3D {
                    &self.context
          }
}