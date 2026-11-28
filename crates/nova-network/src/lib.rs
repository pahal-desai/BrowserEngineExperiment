//! # Nova Network
//!
//! Resource loading and URL handling for the Nova browser engine.
//! Currently supports file:// URLs for local HTML loading.

pub mod loader;
pub mod url;

pub use loader::{load_resource, ResourceError};
pub use url::Url;
