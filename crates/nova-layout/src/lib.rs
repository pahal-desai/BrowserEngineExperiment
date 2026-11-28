//! # Nova Layout
//!
//! Box generation and layout engine for the Nova browser engine.
//! Implements block formatting context and basic box layout.

pub mod box_model;
pub mod layout;

pub use box_model::{BoxType, LayoutBox};
pub use layout::layout_tree;
