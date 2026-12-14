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

impl std::error::Error for ResourceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ResourceError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for ResourceError {
    fn from(e: io::Error) -> Self {
        ResourceError::Io(e)
    }
}

/// Conversion trait for inputs accepted by [`load_resource`].
pub trait IntoUrl {
    /// Convert this value into a parsed [`Url`].
    fn into_url(self) -> Result<Url, ResourceError>;
}

impl IntoUrl for &str {
    fn into_url(self) -> Result<Url, ResourceError> {
        Url::parse(self)
    }
}

impl IntoUrl for String {
    fn into_url(self) -> Result<Url, ResourceError> {
        Url::parse(&self)
    }
}

impl IntoUrl for &String {
    fn into_url(self) -> Result<Url, ResourceError> {
        Url::parse(self)
    }
}

impl IntoUrl for Url {
    fn into_url(self) -> Result<Url, ResourceError> {
        Ok(self)
    }
}

impl IntoUrl for &Url {
    fn into_url(self) -> Result<Url, ResourceError> {
        Ok(self.clone())
    }
}

/// Load a resource from a URL string or parsed [`Url`].
/// Returns the content as bytes.
pub fn load_resource<U: IntoUrl>(url: U) -> Result<Vec<u8>, ResourceError> {
    let url = url.into_url()?;

    match url.scheme.as_str() {
        "file" => {
            if let Some(ref host) = url.host {
                if !host.eq_ignore_ascii_case("localhost") && !host.is_empty() {
                    return Err(ResourceError::InvalidUrl(format!(
                        "Unsupported host in file URL: {host}"
                    )));
                }
            }
            load_file(&url.path)
        }
        scheme => Err(ResourceError::UnsupportedScheme(scheme.to_string())),
    }
}

/// Load a file from the local filesystem.
fn load_file(path_str: &str) -> Result<Vec<u8>, ResourceError> {
    if path_str.is_empty() || path_str.contains('\0') {
        return Err(ResourceError::InvalidUrl("Invalid file path".to_string()));
    }

    let path = Path::new(path_str);
    match fs::metadata(path) {
        Ok(metadata) => {
            if metadata.is_dir() {
                return Err(ResourceError::Io(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Path is a directory: {}", path.display()),
                )));
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(ResourceError::NotFound(path.display().to_string()));
        }
        Err(e) => return Err(ResourceError::Io(e)),
    }

    fs::read(path).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            ResourceError::NotFound(path.display().to_string())
        } else {
            ResourceError::Io(e)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    use std::io::Write;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TempCleanup(PathBuf);

    impl Drop for TempCleanup {
        fn drop(&mut self) {
            if self.0.is_dir() {
                let _ = fs::remove_dir_all(&self.0);
            } else {
                let _ = fs::remove_file(&self.0);
            }
        }
    }

    fn unique_temp_path(name: &str) -> PathBuf {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "nova_net_test_{}_{}_{}",
            std::process::id(),
            id,
            name
        ))
    }

    #[test]
    fn test_load_file() {
        let file_path = unique_temp_path("load.html");
        let _guard = TempCleanup(file_path.clone());
        let mut f = fs::File::create(&file_path).unwrap();
        f.write_all(b"<html><body>Test</body></html>").unwrap();

        let url = format!("file://{}", file_path.display());
        let content = load_resource(&url).unwrap();
        assert_eq!(content, b"<html><body>Test</body></html>");

        // Verify `&str`, `String`, `&Url`, and `Url` via IntoUrl
        assert_eq!(
            load_resource(url.as_str()).unwrap(),
            b"<html><body>Test</body></html>"
        );
        let parsed = Url::parse(&url).unwrap();
        assert_eq!(
            load_resource(&parsed).unwrap(),
            b"<html><body>Test</body></html>"
        );
        assert_eq!(
            load_resource(parsed).unwrap(),
            b"<html><body>Test</body></html>"
        );
        assert_eq!(
            load_resource(url).unwrap(),
            b"<html><body>Test</body></html>"
        );
    }

    #[test]
    fn test_load_file_localhost_and_percent_encoded_with_fragment() {
        let dir_path = unique_temp_path("dir with spaces");
        fs::create_dir_all(&dir_path).unwrap();
        let _guard = TempCleanup(dir_path.clone());

        let file_path = dir_path.join("my page.html");
        let mut f = fs::File::create(&file_path).unwrap();
        f.write_all(b"<p>hello space</p>").unwrap();

        let encoded_dir = dir_path.display().to_string().replace(' ', "%20");
        let url_str = format!("file://localhost{encoded_dir}/my%20page.html?v=1#sec");
        assert_eq!(
            load_resource(url_str.as_str()).unwrap(),
            b"<p>hello space</p>"
        );

        let parsed = Url::parse(&url_str).unwrap();
        assert_eq!(load_resource(&parsed).unwrap(), b"<p>hello space</p>");
    }

    #[test]
    fn test_load_bare_relative_path() {
        let bytes = load_resource("Cargo.toml").unwrap();
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("name = \"nova-network\""));

        let url = Url::parse("src/lib.rs").unwrap();
        let lib_bytes = load_resource(&url).unwrap();
        assert!(!lib_bytes.is_empty());
    }

    #[test]
    fn test_load_nonexistent() {
        let result = load_resource("file:///nonexistent/file.html");
        assert!(matches!(result, Err(ResourceError::NotFound(_))));

        let rel_result = load_resource("nonexistent/missing_page.html");
        assert!(matches!(rel_result, Err(ResourceError::NotFound(_))));
    }

    #[test]
    fn test_load_directory_returns_io_error() {
        let dir_path = unique_temp_path("subdir");
        fs::create_dir_all(&dir_path).unwrap();
        let _guard = TempCleanup(dir_path.clone());

        let url = format!("file://{}", dir_path.display());
        let err = load_resource(url).unwrap_err();
        assert!(matches!(err, ResourceError::Io(_)));
        assert!(err.source().is_some());
        assert!(err.to_string().contains("directory"));

        assert!(matches!(load_resource("."), Err(ResourceError::Io(_))));
    }

    #[test]
    fn test_reject_remote_file_host_and_invalid_urls() {
        let remote = load_resource("file://otherhost/etc/passwd");
        assert!(matches!(remote, Err(ResourceError::InvalidUrl(_))));

        assert!(matches!(
            load_resource(""),
            Err(ResourceError::InvalidUrl(_))
        ));
        assert!(matches!(
            load_resource("file://"),
            Err(ResourceError::InvalidUrl(_))
        ));
    }

    #[test]
    fn test_unsupported_scheme() {
        for url in [
            "ftp://example.com/file",
            "http://example.com/page.html",
            "https://example.com/page.html",
            "about:blank",
            "data:text/html,hi",
        ] {
            let result = load_resource(url);
            assert!(
                matches!(result, Err(ResourceError::UnsupportedScheme(_))),
                "expected UnsupportedScheme for {url}"
            );
        }
    }

    #[test]
    fn test_resource_error_display_and_source() {
        let e1 = ResourceError::UnsupportedScheme("http".to_string());
        assert_eq!(e1.to_string(), "Unsupported scheme: http");
        assert!(e1.source().is_none());

        let e2 = ResourceError::NotFound("a.html".to_string());
        assert_eq!(e2.to_string(), "File not found: a.html");
        assert!(e2.source().is_none());

        let e3 = ResourceError::InvalidUrl("bad".to_string());
        assert_eq!(e3.to_string(), "Invalid URL: bad");
        assert!(e3.source().is_none());

        let e4 = ResourceError::from(io::Error::other("disk"));
        assert!(e4.to_string().contains("disk"));
        assert!(e4.source().is_some());
    }
}
