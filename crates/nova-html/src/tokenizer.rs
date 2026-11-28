//! HTML tokenizer.
//!
//! Converts an HTML string into a stream of tokens. This is a simplified
//! tokenizer that handles common HTML patterns, not the full HTML5 spec
//! state machine (which will be expanded in future milestones).

use std::collections::HashMap;

/// A token produced by the HTML tokenizer.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// A DOCTYPE token.
    Doctype(String),
    /// An opening tag with tag name and attributes.
    StartTag {
        name: String,
        attributes: HashMap<String, String>,
        self_closing: bool,
    },
    /// A closing tag.
    EndTag {
        name: String,
    },
    /// Text content.
    Text(String),
    /// A comment.
    Comment(String),
    /// End of file.
    Eof,
}

/// HTML tokenizer that produces tokens from an HTML string.
pub struct Tokenizer {
    input: Vec<char>,
    pos: usize,
}

impl Tokenizer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    /// Tokenize the entire input and return all tokens.
    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token();
            if token == Token::Eof {
                tokens.push(token);
                break;
            }
            tokens.push(token);
        }
        tokens
    }

    /// Get the next token.
    pub fn next_token(&mut self) -> Token {
        if self.pos >= self.input.len() {
            return Token::Eof;
        }

        if self.current_char() == '<' {
            self.consume_tag_or_comment()
        } else {
            self.consume_text()
        }
    }

    fn current_char(&self) -> char {
        self.input[self.pos]
    }

    fn peek_char(&self) -> Option<char> {
        self.input.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> char {
        let c = self.input[self.pos];
        self.pos += 1;
        c
    }

    fn starts_with(&self, s: &str) -> bool {
        let remaining: String = self.input[self.pos..].iter().collect();
        remaining.starts_with(s)
    }

    fn consume_while<F: Fn(char) -> bool>(&mut self, test: F) -> String {
        let mut result = String::new();
        while self.pos < self.input.len() && test(self.current_char()) {
            result.push(self.advance());
        }
        result
    }

    fn skip_whitespace(&mut self) {
        self.consume_while(|c| c.is_ascii_whitespace());
    }

    fn consume_text(&mut self) -> Token {
        let text = self.consume_while(|c| c != '<');
        Token::Text(text)
    }

    fn consume_tag_or_comment(&mut self) -> Token {
        assert_eq!(self.advance(), '<');

        // Check for comment
        if self.starts_with("!--") {
            return self.consume_comment();
        }

        // Check for DOCTYPE
        if self.starts_with("!DOCTYPE") || self.starts_with("!doctype") {
            return self.consume_doctype();
        }

        // Check for end tag
        if self.pos < self.input.len() && self.current_char() == '/' {
            self.advance(); // consume '/'
            let name = self.consume_tag_name();
            self.skip_whitespace();
            if self.pos < self.input.len() && self.current_char() == '>' {
                self.advance();
            }
            return Token::EndTag { name };
        }

        // Start tag
        let name = self.consume_tag_name();
        let attributes = self.consume_attributes();

        let self_closing = if self.pos < self.input.len() && self.current_char() == '/' {
            self.advance();
            true
        } else {
            false
        };

        if self.pos < self.input.len() && self.current_char() == '>' {
            self.advance();
        }

        Token::StartTag {
            name,
            attributes,
            self_closing,
        }
    }

    fn consume_comment(&mut self) -> Token {
        // Skip "!--"
        self.advance(); // !
        self.advance(); // -
        self.advance(); // -

        let mut comment = String::new();
        loop {
            if self.pos >= self.input.len() {
                break;
            }
            if self.starts_with("-->") {
                self.advance(); // -
                self.advance(); // -
                self.advance(); // >
                break;
            }
            comment.push(self.advance());
        }
        Token::Comment(comment)
    }

    fn consume_doctype(&mut self) -> Token {
        // Skip "!DOCTYPE" or "!doctype"
        self.consume_while(|c| c != '>');
        if self.pos < self.input.len() {
            self.advance(); // >
        }
        Token::Doctype("html".to_string())
    }

    fn consume_tag_name(&mut self) -> String {
        self.consume_while(|c| c.is_alphanumeric() || c == '-' || c == '_')
            .to_lowercase()
    }

    fn consume_attributes(&mut self) -> HashMap<String, String> {
        let mut attrs = HashMap::new();
        loop {
            self.skip_whitespace();
            if self.pos >= self.input.len() {
                break;
            }
            let c = self.current_char();
            if c == '>' || c == '/' {
                break;
            }
            let (name, value) = self.consume_attribute();
            if !name.is_empty() {
                attrs.insert(name, value);
            }
        }
        attrs
    }

    fn consume_attribute(&mut self) -> (String, String) {
        let name = self.consume_while(|c| {
            c.is_alphanumeric() || c == '-' || c == '_' || c == ':'
        }).to_lowercase();

        self.skip_whitespace();

        if self.pos < self.input.len() && self.current_char() == '=' {
            self.advance(); // =
            self.skip_whitespace();
            let value = self.consume_attribute_value();
            (name, value)
        } else {
            (name, String::new())
        }
    }

    fn consume_attribute_value(&mut self) -> String {
        if self.pos >= self.input.len() {
            return String::new();
        }

        let quote = self.current_char();
        if quote == '"' || quote == '\'' {
            self.advance(); // opening quote
            let value = self.consume_while(|c| c != quote);
            if self.pos < self.input.len() {
                self.advance(); // closing quote
            }
            value
        } else {
            // Unquoted attribute value
            self.consume_while(|c| !c.is_ascii_whitespace() && c != '>' && c != '/')
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_simple_element() {
        let mut tokenizer = Tokenizer::new("<p>Hello</p>");
        let tokens = tokenizer.tokenize();
        assert_eq!(tokens.len(), 4); // StartTag, Text, EndTag, Eof
        assert!(matches!(&tokens[0], Token::StartTag { name, .. } if name == "p"));
        assert_eq!(tokens[1], Token::Text("Hello".to_string()));
        assert!(matches!(&tokens[2], Token::EndTag { name } if name == "p"));
        assert_eq!(tokens[3], Token::Eof);
    }

    #[test]
    fn test_tokenize_attributes() {
        let mut tokenizer = Tokenizer::new(r#"<div id="main" class="container">"#);
        let tokens = tokenizer.tokenize();
        match &tokens[0] {
            Token::StartTag { name, attributes, .. } => {
                assert_eq!(name, "div");
                assert_eq!(attributes.get("id").unwrap(), "main");
                assert_eq!(attributes.get("class").unwrap(), "container");
            }
            _ => panic!("Expected StartTag"),
        }
    }

    #[test]
    fn test_tokenize_self_closing() {
        let mut tokenizer = Tokenizer::new("<br/>");
        let tokens = tokenizer.tokenize();
        match &tokens[0] {
            Token::StartTag { name, self_closing, .. } => {
                assert_eq!(name, "br");
                assert!(self_closing);
            }
            _ => panic!("Expected StartTag"),
        }
    }

    #[test]
    fn test_tokenize_comment() {
        let mut tokenizer = Tokenizer::new("<!-- comment -->");
        let tokens = tokenizer.tokenize();
        assert_eq!(tokens[0], Token::Comment(" comment ".to_string()));
    }

    #[test]
    fn test_tokenize_doctype() {
        let mut tokenizer = Tokenizer::new("<!DOCTYPE html><html>");
        let tokens = tokenizer.tokenize();
        assert!(matches!(&tokens[0], Token::Doctype(_)));
        assert!(matches!(&tokens[1], Token::StartTag { name, .. } if name == "html"));
    }

    #[test]
    fn test_tokenize_nested_elements() {
        let mut tokenizer = Tokenizer::new("<div><p>text</p></div>");
        let tokens = tokenizer.tokenize();
        assert_eq!(tokens.len(), 6); // div open, p open, text, p close, div close, eof
    }

    #[test]
    fn test_tokenize_full_document() {
        let html = r#"<!DOCTYPE html>
<html>
<head><title>Test</title></head>
<body>
<h1>Hello</h1>
<p class="intro">World</p>
</body>
</html>"#;
        let mut tokenizer = Tokenizer::new(html);
        let tokens = tokenizer.tokenize();
        // Should not panic and should end with Eof
        assert!(matches!(tokens.last(), Some(Token::Eof)));
        assert!(tokens.len() > 10);
    }
}
