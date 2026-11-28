//! # Nova Render
//!
//! Display list generation and software rasterization for the Nova browser engine.

pub mod display_list;
pub mod painter;

pub use display_list::{DisplayCommand, DisplayList};
pub use painter::Canvas;
