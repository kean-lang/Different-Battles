/*
          * Copyright (c) 2026 misskonasiya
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
use macroquad::input::{KeyCode, is_key_down};

//? Depends: Standard Rust
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

//? Depends: Internal Source




///# Input Action Enumeration
/// An enum that presents what an input bind can be tied to.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InputAction {
          /// I don't know why you would want this
          #[default]
          Nothing,

          CameraForward,
          CameraBackward,
          CameraLeft,
          CameraRight,

          Stop,
} ////!                             ------- enum InputAction




///# Input Listener and Bind Action Tier
/// Listens for input events and apply some effects.
/// 
/// Stores a mapping through a `HashMap` of two `HashSets`.
#[derive(Debug, Default)]
pub struct InputListener {
          mapping: HashMap<KeyCode, HashSet<InputAction>>,
          
          pub pressed: HashSet<InputAction>,
          pub held: HashSet<InputAction>,
          pub released: HashSet<InputAction>,
} impl InputListener {
          pub fn new() -> Self {
                    InputListener::default()
          }
}


impl InputListener {
          pub fn bind(&mut self, key: KeyCode, action: InputAction) {
                    self.mapping
                              .entry(key)
                              .or_default()
                              .insert(action);
          }
          pub fn bind_many(&mut self, keys: &[KeyCode], action: InputAction) {
                    for &key in keys {          
                              self.mapping
                                        .entry(key)
                                        .or_default()
                                        .insert(action);
                    }
          }

          pub fn unbind(&mut self, key: KeyCode, action: InputAction) {
                    if let Some(actions) = self.mapping.get_mut(&key) {
                              actions.remove(&action);

                              if actions.is_empty() {
                                        self.mapping.remove(&key);
                              }
                    }
          }

          pub fn update(&mut self) {
                    let mut current: HashSet<InputAction> = HashSet::new();

                    for (keycode, actions) in &self.mapping {
                              if is_key_down(*keycode) {
                                        current.extend(actions.iter().copied());
                              }
                    }


                    self.pressed = current
                              .difference(&self.held)
                              .copied()
                              .collect();

                    self.released = self.released
                              .difference(&self.held)
                              .copied()
                              .collect();

                    self.held = current;
          }
}