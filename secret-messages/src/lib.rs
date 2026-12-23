#![allow(non_upper_case_globals)]

pub mod model;

#[cfg(target_arch = "wasm32")]
mod plugin;
