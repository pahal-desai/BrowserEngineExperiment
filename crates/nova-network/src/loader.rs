//! Resource loader.
//!
//! Currently supports loading files from the local filesystem.
//! HTTP(S) support will be added in a future milestone.

use crate::url::Url;
use std::fs;
use std::io;
use std::path::Path;

/// Error types for resource loading.
#[derive(Debug)]
pub enum ResourceError {
    /// The URL scheme is not supported.
    UnsupportedScheme(String),
    /// The file was not found.
    NotFound(String),
    /// An I/O error occurred.
    Io(io::Error),
    /// The URL could not be parsed.
    InvalidUrl(String),
}

impl std::fmt::Display for ResourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResourceError::UnsupportedScheme(s) => write!(f, "Unsupported scheme: {s}"),
            ResourceError::NotFound(p) => write!(f, "File not found: {p}"),
            ResourceError::Io(e) => write!(f, "I/O error: {e}"),
            ResourceError::InvalidUrl(u) => write!(f, "Invalid URL: {u}"),
        }
    }
}

impl std::error::Error for ResourceError {}

impl From<io::Error> for ResourceError {
    fn from(e: io::Error) -> Self {
        ResourceError::Io(e)
    }
}

/// Load a resource from a URL string.
/// Returns the content as bytes.
pub fn load_resource(url_str: &str) -> Result<Vec<u8>, ResourceError> {
    let url = Url::parse(url_str).map_err(ResourceError::InvalidUrl)?;

    match url.scheme.as_str() {
        "file" => load_file(&url.path),
        scheme => Err(ResourceError::UnsupportedScheme(scheme.to_string())),
    }
}

/// Load a file from the local filesystem.
fn load_file(path: &str) -> Result<Vec<u8>, ResourceError> {
    let path = Path::new(path);
    if !path.exists() {
        return Err(ResourceError::NotFound(path.display().to_string()));
    }
    Ok(fs::read(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_load_file() {
        // Create a temp file
        let dir = std::env::temp_dir();
        let file_path = dir.join("nova_test_load.html");
        let mut f = fs::File::create(&file_path).unwrap();
        f.write_all(b"<html><body>Test</body></html>").unwrap();

        let url = format!("file://{}", file_path.display());
        let content = load_resource(&url).unwrap();
        assert_eq!(content, b"<html><body>Test</body></html>");

        // Cleanup
        fs::remove_file(file_path).ok();
    }

    #[test]
    fn test_load_nonexistent() {
        let result = load_resource("file:///nonexistent/file.html");
        assert!(result.is_err());
    }

    #[test]
    fn test_unsupported_scheme() {
        let result = load_resource("ftp://example.com/file");
        assert!(matches!(result, Err(ResourceError::UnsupportedScheme(_))));
    }
}
