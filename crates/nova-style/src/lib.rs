//! # Nova Style
//!
//! Style resolution: matching CSS rules to DOM elements, computing
//! cascade/specificity, and resolving final computed values.

pub mod computed;
pub mod matching;

pub use computed::{ComputedStyle, Display};
pub use matching::style_tree;
