//! Simple URL parser.

use crate::loader::ResourceError;
use std::fmt;

/// A parsed URL.
#[derive(Debug, Clone, PartialEq)]
pub struct Url {
    pub scheme: String,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

impl Url {
    /// Parse a URL string or local file path.
    pub fn parse(input: &str) -> Result<Self, ResourceError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(ResourceError::InvalidUrl("URL cannot be empty".to_string()));
        }
        if input.contains('\0') {
            return Err(ResourceError::InvalidUrl(
                "URL cannot contain null bytes".to_string(),
            ));
        }

        // Check for explicit `scheme://...`
        if let Some(pos) = input.find("://") {
            let scheme_raw = &input[..pos];
            if !is_valid_scheme(scheme_raw) {
                return Err(ResourceError::InvalidUrl(format!(
                    "Invalid URL scheme in: {input}"
                )));
            }

            let scheme = scheme_raw.to_ascii_lowercase();
            let rest = &input[pos + 3..];

            if scheme == "file" {
                return parse_file_url(rest);
            }

            return parse_hierarchical_url(scheme, rest, input);
        }

        // Check for non-`://` scheme URIs like `about:blank` or `data:text/html,hi`
        if !input.starts_with('/') && !input.starts_with('.') {
            let first_sep = input.find(['/', '\\']).unwrap_or(input.len());
            if let Some(colon_pos) = input[..first_sep].find(':') {
                let prefix = &input[..colon_pos];
                if prefix.len() >= 2 && is_valid_scheme(prefix) {
                    return Ok(Self {
                        scheme: prefix.to_ascii_lowercase(),
                        host: None,
                        port: None,
                        path: input[colon_pos + 1..].to_string(),
                        query: None,
                        fragment: None,
                    });
                }
            }
        }

        // Treat as a bare local filesystem path, preserving literal characters.
        Ok(Self {
            scheme: "file".to_string(),
            host: None,
            port: None,
            path: input.to_string(),
            query: None,
            fragment: None,
        })
    }
}

impl fmt::Display for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.scheme == "file" && self.host.is_none() && !self.path.starts_with('/') {
            write!(f, "{}", self.path)?;
        } else if self.scheme != "file" && self.host.is_none() {
            write!(f, "{}:{}", self.scheme, self.path)?;
        } else {
            write!(f, "{}://", self.scheme)?;

            if let Some(ref host) = self.host {
                write!(f, "{host}")?;
                if let Some(port) = self.port {
                    write!(f, ":{port}")?;
                }
            }

            write!(f, "{}", self.path)?;
        }

        if let Some(ref query) = self.query {
            write!(f, "?{query}")?;
        }

        if let Some(ref fragment) = self.fragment {
            write!(f, "#{fragment}")?;
        }

        Ok(())
    }
}

fn is_valid_scheme(s: &str) -> bool {
    let mut bytes = s.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() {
        return false;
    }
    bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
}

fn parse_file_url(rest: &str) -> Result<Url, ResourceError> {
    // Strip fragment first, then query (so `?` inside `#fragment` stays in fragment).
    let (rest, fragment) = match rest.find('#') {
        Some(pos) => (&rest[..pos], Some(rest[pos + 1..].to_string())),
        None => (rest, None),
    };

    let (rest, query) = match rest.find('?') {
        Some(pos) => (&rest[..pos], Some(rest[pos + 1..].to_string())),
        None => (rest, None),
    };

    if rest.is_empty() {
        return Err(ResourceError::InvalidUrl(
            "Invalid file URL: missing path".to_string(),
        ));
    }

    let (host, raw_path) = if rest.starts_with('/') {
        (None, rest)
    } else if rest.len() >= 9
        && rest[..9].eq_ignore_ascii_case("localhost")
        && (rest.len() == 9 || rest.as_bytes()[9] == b'/')
    {
        let raw_path = if rest.len() == 9 { "/" } else { &rest[9..] };
        (Some("localhost".to_string()), raw_path)
    } else {
        let (host_part, path_part) = match rest.find('/') {
            Some(pos) => (&rest[..pos], &rest[pos..]),
            None => (rest, "/"),
        };
        (Some(host_part.to_string()), path_part)
    };

    let path = percent_decode(raw_path)?;

    Ok(Url {
        scheme: "file".to_string(),
        host,
        port: None,
        path,
        query,
        fragment,
    })
}

fn parse_hierarchical_url(
    scheme: String,
    rest: &str,
    full_input: &str,
) -> Result<Url, ResourceError> {
    let (rest, fragment) = match rest.find('#') {
        Some(pos) => (&rest[..pos], Some(rest[pos + 1..].to_string())),
        None => (rest, None),
    };

    let (rest, query) = match rest.find('?') {
        Some(pos) => (&rest[..pos], Some(rest[pos + 1..].to_string())),
        None => (rest, None),
    };

    let (host_port, path) = match rest.find('/') {
        Some(pos) => (&rest[..pos], rest[pos..].to_string()),
        None => (rest, "/".to_string()),
    };

    if host_port.is_empty() {
        return Err(ResourceError::InvalidUrl(format!(
            "Invalid URL: missing host in {full_input}"
        )));
    }

    let (host, port) = parse_host_port(host_port, full_input)?;

    Ok(Url {
        scheme,
        host,
        port,
        path,
        query,
        fragment,
    })
}

fn parse_host_port(
    host_port: &str,
    full_input: &str,
) -> Result<(Option<String>, Option<u16>), ResourceError> {
    if host_port.starts_with('[') {
        let Some(close_idx) = host_port.find(']') else {
            return Err(ResourceError::InvalidUrl(format!(
                "Invalid IPv6 host in URL: {full_input}"
            )));
        };
        let host_part = &host_port[..=close_idx];
        let after = &host_port[close_idx + 1..];
        if after.is_empty() {
            return Ok((Some(host_part.to_string()), None));
        }
        let Some(port_str) = after.strip_prefix(':') else {
            return Err(ResourceError::InvalidUrl(format!(
                "Invalid host/port in URL: {full_input}"
            )));
        };
        if port_str.is_empty() {
            return Err(ResourceError::InvalidUrl(format!(
                "Empty port in URL: {full_input}"
            )));
        }
        let port = port_str.parse::<u16>().map_err(|_| {
            ResourceError::InvalidUrl(format!("Invalid port '{port_str}' in URL: {full_input}"))
        })?;
        return Ok((Some(host_part.to_string()), Some(port)));
    }

    if let Some((h, port_str)) = host_port.rsplit_once(':') {
        if h.is_empty() || h.contains(':') || port_str.is_empty() {
            return Err(ResourceError::InvalidUrl(format!(
                "Invalid host or port in URL: {full_input}"
            )));
        }
        let port = port_str.parse::<u16>().map_err(|_| {
            ResourceError::InvalidUrl(format!("Invalid port '{port_str}' in URL: {full_input}"))
        })?;
        Ok((Some(h.to_string()), Some(port)))
    } else {
        Ok((Some(host_port.to_string()), None))
    }
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn percent_decode(input: &str) -> Result<String, ResourceError> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                let decoded = (hi << 4) | lo;
                if decoded == 0 {
                    return Err(ResourceError::InvalidUrl(
                        "Percent-encoded null byte (%00) is not allowed".to_string(),
                    ));
                }
                out.push(decoded);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }

    String::from_utf8(out).map_err(|_| {
        ResourceError::InvalidUrl(format!(
            "Invalid UTF-8 sequence in percent-encoded path: {input}"
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_file_url() {
        let url = Url::parse("file:///home/user/page.html").unwrap();
        assert_eq!(url.scheme, "file");
        assert_eq!(url.host, None);
        assert_eq!(url.path, "/home/user/page.html");
    }

    #[test]
    fn test_parse_http_url() {
        let url = Url::parse("http://example.com/page.html").unwrap();
        assert_eq!(url.scheme, "http");
        assert_eq!(url.host, Some("example.com".to_string()));
        assert_eq!(url.path, "/page.html");
    }

    #[test]
    fn test_parse_with_port() {
        let url = Url::parse("http://localhost:8080/index.html").unwrap();
        assert_eq!(url.host, Some("localhost".to_string()));
        assert_eq!(url.port, Some(8080));
    }

    #[test]
    fn test_parse_with_query_and_fragment() {
        let url = Url::parse("http://example.com/page?q=test#section").unwrap();
        assert_eq!(url.query, Some("q=test".to_string()));
        assert_eq!(url.fragment, Some("section".to_string()));
    }

    #[test]
    fn test_parse_bare_path() {
        let url = Url::parse("/home/user/page.html").unwrap();
        assert_eq!(url.scheme, "file");
        assert_eq!(url.path, "/home/user/page.html");
    }

    #[test]
    fn test_parse_relative_path() {
        let url = Url::parse("./page.html").unwrap();
        assert_eq!(url.scheme, "file");
        assert_eq!(url.path, "./page.html");
    }

    #[test]
    fn test_parse_bare_relative_paths() {
        for path in [
            "tests/test_page.html",
            "page.html",
            "../bar.html",
            "dir/sub dir/page.html",
            "tests/100%done.html",
            "dir/a:b.html",
            "notes#1?v=2.html",
        ] {
            let url = Url::parse(path).unwrap();
            assert_eq!(url.scheme, "file");
            assert_eq!(url.host, None);
            assert_eq!(url.path, path);
            assert_eq!(url.query, None);
            assert_eq!(url.fragment, None);
            assert_eq!(url.to_string(), path);
        }
    }

    #[test]
    fn test_parse_file_localhost_and_otherhost() {
        let url = Url::parse("file://localhost/home/user/page.html").unwrap();
        assert_eq!(url.scheme, "file");
        assert_eq!(url.host, Some("localhost".to_string()));
        assert_eq!(url.path, "/home/user/page.html");
        assert_eq!(url.to_string(), "file://localhost/home/user/page.html");

        let upper = Url::parse("file://LOCALHOST/home/user/page.html").unwrap();
        assert_eq!(upper.host, Some("localhost".to_string()));
        assert_eq!(upper.path, "/home/user/page.html");

        let bare_local = Url::parse("file://localhost").unwrap();
        assert_eq!(bare_local.host, Some("localhost".to_string()));
        assert_eq!(bare_local.path, "/");

        let remote = Url::parse("file://otherhost/etc/passwd").unwrap();
        assert_eq!(remote.scheme, "file");
        assert_eq!(remote.host, Some("otherhost".to_string()));
        assert_eq!(remote.path, "/etc/passwd");
    }

    #[test]
    fn test_parse_file_query_fragment_and_percent_decoding() {
        let url = Url::parse("file:///tmp/my%20dir/caf%C3%A9%2520+c++.html?v=1#top").unwrap();
        assert_eq!(url.scheme, "file");
        assert_eq!(url.host, None);
        assert_eq!(url.path, "/tmp/my dir/café%20+c++.html");
        assert_eq!(url.query, Some("v=1".to_string()));
        assert_eq!(url.fragment, Some("top".to_string()));

        // `?` inside fragment stays in fragment
        let url2 = Url::parse("file:///tmp/page.html#sec?x=1").unwrap();
        assert_eq!(url2.path, "/tmp/page.html");
        assert_eq!(url2.query, None);
        assert_eq!(url2.fragment, Some("sec?x=1".to_string()));
    }

    #[test]
    fn test_parse_malformed_percent_no_panic_and_reject_null_invalid_utf8() {
        let trailing = Url::parse("file:///tmp/100%").unwrap();
        assert_eq!(trailing.path, "/tmp/100%");

        let short = Url::parse("file:///tmp/%2").unwrap();
        assert_eq!(short.path, "/tmp/%2");

        let bad_hex = Url::parse("file:///tmp/%ZZ").unwrap();
        assert_eq!(bad_hex.path, "/tmp/%ZZ");

        let null_byte = Url::parse("file:///tmp/bad%00file.html");
        assert!(matches!(null_byte, Err(ResourceError::InvalidUrl(_))));

        let bad_utf8 = Url::parse("file:///tmp/%FF.html");
        assert!(matches!(bad_utf8, Err(ResourceError::InvalidUrl(_))));
    }

    #[test]
    fn test_parse_non_hierarchical_schemes() {
        let about = Url::parse("about:blank").unwrap();
        assert_eq!(about.scheme, "about");
        assert_eq!(about.host, None);
        assert_eq!(about.path, "blank");
        assert_eq!(about.to_string(), "about:blank");

        let data = Url::parse("data:text/html,<h1>Hi</h1>").unwrap();
        assert_eq!(data.scheme, "data");
        assert_eq!(data.host, None);
        assert_eq!(data.path, "text/html,<h1>Hi</h1>");

        let js = Url::parse("javascript:void(0)").unwrap();
        assert_eq!(js.scheme, "javascript");
        assert_eq!(js.path, "void(0)");
    }

    #[test]
    fn test_parse_http_edge_cases_and_invalid_inputs() {
        // First `#` begins fragment
        let url = Url::parse("http://example.com/p#frag#extra").unwrap();
        assert_eq!(url.path, "/p");
        assert_eq!(url.fragment, Some("frag#extra".to_string()));

        // Display round-trip
        let full = Url::parse("https://example.com:8443/a/b?x=1#y").unwrap();
        assert_eq!(format!("{full}"), "https://example.com:8443/a/b?x=1#y");
        assert_eq!(full.to_string(), "https://example.com:8443/a/b?x=1#y");

        // IPv6 host with and without port
        let ipv6 = Url::parse("http://[::1]:8080/status").unwrap();
        assert_eq!(ipv6.host, Some("[::1]".to_string()));
        assert_eq!(ipv6.port, Some(8080));
        assert_eq!(ipv6.path, "/status");
        assert_eq!(ipv6.to_string(), "http://[::1]:8080/status");

        let ipv6_no_port = Url::parse("http://[::1]/").unwrap();
        assert_eq!(ipv6_no_port.host, Some("[::1]".to_string()));
        assert_eq!(ipv6_no_port.port, None);

        for bad in [
            "",
            "   ",
            "file://",
            "file://#frag",
            "http://",
            "http:///path",
            "://foo",
            "123://foo",
            "bad scheme://foo",
            "http://example.com:abc/path",
            "http://example.com:99999/path",
            "http://example.com:/path",
            "http://:8080/path",
            "http://[::1/path",
            "http://[::1]extra/path",
            "http://[::1]:/path",
            "file:///a\0b",
        ] {
            assert!(
                matches!(Url::parse(bad), Err(ResourceError::InvalidUrl(_))),
                "expected InvalidUrl for {bad:?}"
            );
        }
    }
}
