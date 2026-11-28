//! Simple URL parser.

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
    /// Parse a URL string.
    pub fn parse(input: &str) -> Result<Self, String> {
        let input = input.trim();

        // Check for scheme
        let (scheme, rest) = if let Some(pos) = input.find("://") {
            (input[..pos].to_lowercase(), &input[pos + 3..])
        } else if input.starts_with('/') || input.starts_with('.') {
            // Treat as a file path
            return Ok(Self {
                scheme: "file".to_string(),
                host: None,
                port: None,
                path: input.to_string(),
                query: None,
                fragment: None,
            });
        } else {
            return Err(format!("Invalid URL: {input}"));
        };

        // For file:// URLs
        if scheme == "file" {
            return Ok(Self {
                scheme,
                host: None,
                port: None,
                path: rest.to_string(),
                query: None,
                fragment: None,
            });
        }

        // Split fragment
        let (rest, fragment) = match rest.rfind('#') {
            Some(pos) => (&rest[..pos], Some(rest[pos + 1..].to_string())),
            None => (rest, None),
        };

        // Split query
        let (rest, query) = match rest.find('?') {
            Some(pos) => (&rest[..pos], Some(rest[pos + 1..].to_string())),
            None => (rest, None),
        };

        // Split host and path
        let (host_port, path) = match rest.find('/') {
            Some(pos) => (&rest[..pos], rest[pos..].to_string()),
            None => (rest, "/".to_string()),
        };

        // Split host and port
        let (host, port) = match host_port.rfind(':') {
            Some(pos) => {
                let port_str = &host_port[pos + 1..];
                match port_str.parse::<u16>() {
                    Ok(p) => (Some(host_port[..pos].to_string()), Some(p)),
                    Err(_) => (Some(host_port.to_string()), None),
                }
            }
            None => (Some(host_port.to_string()), None),
        };

        Ok(Self {
            scheme,
            host,
            port,
            path,
            query,
            fragment,
        })
    }

    /// Convert the URL back to a string.
    pub fn to_string(&self) -> String {
        let mut result = format!("{}://", self.scheme);

        if let Some(ref host) = self.host {
            result.push_str(host);
            if let Some(port) = self.port {
                result.push_str(&format!(":{port}"));
            }
        }

        result.push_str(&self.path);

        if let Some(ref query) = self.query {
            result.push('?');
            result.push_str(query);
        }

        if let Some(ref fragment) = self.fragment {
            result.push('#');
            result.push_str(fragment);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_file_url() {
        let url = Url::parse("file:///home/user/page.html").unwrap();
        assert_eq!(url.scheme, "file");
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
}
