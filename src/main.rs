//! Wellow!!!
//! This project is just a weird idea I had that I wanted to bring into life, I don't plan on sacrificing myself for this though.
//! This is targeted to be open source; just the client side of course. I always dreamed of letting allot of players play cool games on thier phone without any lag.
//! And I dreamed of optimizing this to the max by the time I would release this.
//! 
//! Kayan (2026)

//* * All Lints and static type checking and weird magic are here.
//* All of these are pulled from the mighty StackOverflow users. May god bless them for having problems

#![warn(
          clippy::all,
          clippy::pedantic,
          clippy::nursery,

          rust_2018_idioms,
          unused_imports,
          unused_variables,
          unused_mut,
          dead_code,
          unreachable_code,
          unreachable_patterns,
)]

#![deny(
          unsafe_op_in_unsafe_fn,
          invalid_reference_casting,
          invalid_atomic_ordering,
          arithmetic_overflow,
          overflowing_literals,
          unconditional_panic,
          clippy::unwrap_or_default
)]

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

//? Depends: Internal Source
use different_battles::core::lifecycle;
use different_battles::core::configurations::window;




#[macroquad::main(window)]
pub async fn main() {
          let context_provider = lifecycle::initialize().await;
          lifecycle::begin(&context_provider).await;
          lifecycle::cleanup(context_provider);
}