//! # Nova DOM
//!
//! DOM node types and tree structure for the Nova browser engine.
//! Implements a simplified version of the DOM specification.

pub mod node;
pub mod tree;

pub use node::{ElementData, Node, NodeType};
pub use tree::DomTree;
