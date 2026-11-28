//! # Nova HTML
//!
//! HTML tokenizer and tree builder for the Nova browser engine.
//! Implements a simplified HTML parser that handles common HTML patterns.

pub mod tokenizer;
pub mod tree_builder;

pub use tokenizer::{Token, Tokenizer};
pub use tree_builder::parse_html;
