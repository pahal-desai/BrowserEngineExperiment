//! # Nova Network
//!
//! Resource loading and URL handling for the Nova browser engine.
//! Currently supports `file://` URLs and local file paths for HTML loading.

pub mod loader;
pub mod url;

pub use loader::{load_resource, IntoUrl, ResourceError};
pub use url::Url;
