//! # Nova Core
//!
//! Shared types, geometry primitives, colors, and utilities used across
//! all Nova browser engine crates.

pub mod color;
pub mod geometry;
pub mod id;

pub use color::Color;
pub use geometry::{EdgeSizes, Point, Rect, Size};
pub use id::NodeId;
