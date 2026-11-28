//! CSS parser.
//!
//! Parses CSS text into a stylesheet containing rules with selectors
//! and declarations.

use crate::selector::{Selector, SimpleSelector};
use crate::value::{CssValue, Unit};
use nova_core::Color;

/// A CSS stylesheet containing rules.
#[derive(Debug, Clone)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
}

/// A CSS rule: selectors + declarations.
#[derive(Debug, Clone)]
pub struct Rule {
    pub selectors: Vec<Selector>,
    pub declarations: Vec<Declaration>,
}

/// A CSS declaration: property name + value.
#[derive(Debug, Clone)]
pub struct Declaration {
    pub property: String,
    pub value: CssValue,
}

/// CSS parser state.
struct Parser {
    input: Vec<char>,
    pos: usize,
}

/// Parse a CSS string into a Stylesheet.
pub fn parse_css(css: &str) -> Stylesheet {
    let mut parser = Parser {
        input: css.chars().collect(),
        pos: 0,
    };
    Stylesheet {
        rules: parser.parse_rules(),
    }
}

impl Parser {
    fn current_char(&self) -> char {
        self.input.get(self.pos).copied().unwrap_or('\0')
    }

    fn advance(&mut self) -> char {
        let c = self.current_char();
        self.pos += 1;
        c
    }

    fn eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn consume_while<F: Fn(char) -> bool>(&mut self, test: F) -> String {
        let mut result = String::new();
        while !self.eof() && test(self.current_char()) {
            result.push(self.advance());
        }
        result
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            self.consume_while(|c| c.is_ascii_whitespace());
            if self.pos + 1 < self.input.len()
                && self.current_char() == '/'
                && self.input[self.pos + 1] == '*'
            {
                self.advance(); // /
                self.advance(); // *
                loop {
                    if self.eof() {
                        break;
                    }
                    if self.current_char() == '*'
                        && self.pos + 1 < self.input.len()
                        && self.input[self.pos + 1] == '/'
                    {
                        self.advance(); // *
                        self.advance(); // /
                        break;
                    }
                    self.advance();
                }
            } else {
                break;
            }
        }
    }

    fn parse_rules(&mut self) -> Vec<Rule> {
        let mut rules = Vec::new();
        loop {
            self.skip_whitespace_and_comments();
            if self.eof() {
                break;
            }
            if let Some(rule) = self.parse_rule() {
                rules.push(rule);
            }
        }
        rules
    }

    fn parse_rule(&mut self) -> Option<Rule> {
        let selectors = self.parse_selectors();
        if selectors.is_empty() {
            return None;
        }
        let declarations = self.parse_declaration_block();
        Some(Rule {
            selectors,
            declarations,
        })
    }

    fn parse_selectors(&mut self) -> Vec<Selector> {
        let mut selectors = Vec::new();
        loop {
            self.skip_whitespace_and_comments();
            if self.eof() || self.current_char() == '{' {
                break;
            }
            if let Some(sel) = self.parse_simple_selector() {
                selectors.push(Selector::Simple(sel));
            }
            self.skip_whitespace_and_comments();
            if self.current_char() == ',' {
                self.advance();
            } else {
                break;
            }
        }
        // Sort by specificity (highest first) for cascade ordering
        selectors.sort_by(|a, b| b.specificity().cmp(&a.specificity()));
        selectors
    }

    fn parse_simple_selector(&mut self) -> Option<SimpleSelector> {
        let mut sel = SimpleSelector::default();
        let mut matched = false;

        while !self.eof() {
            match self.current_char() {
                '#' => {
                    self.advance();
                    sel.id = Some(self.parse_identifier());
                    matched = true;
                }
                '.' => {
                    self.advance();
                    sel.classes.push(self.parse_identifier());
                    matched = true;
                }
                '*' => {
                    self.advance();
                    matched = true;
                }
                c if c.is_alphanumeric() || c == '-' || c == '_' => {
                    sel.tag_name = Some(self.parse_identifier().to_lowercase());
                    matched = true;
                }
                _ => break,
            }
        }

        if matched {
            Some(sel)
        } else {
            None
        }
    }

    fn parse_identifier(&mut self) -> String {
        self.consume_while(|c| c.is_alphanumeric() || c == '-' || c == '_')
    }

    fn parse_declaration_block(&mut self) -> Vec<Declaration> {
        self.skip_whitespace_and_comments();
        if self.current_char() != '{' {
            return Vec::new();
        }
        self.advance(); // {

        let mut declarations = Vec::new();
        loop {
            self.skip_whitespace_and_comments();
            if self.eof() || self.current_char() == '}' {
                break;
            }
            if let Some(decl) = self.parse_declaration() {
                declarations.push(decl);
            }
            self.skip_whitespace_and_comments();
            if self.current_char() == ';' {
                self.advance();
            }
        }

        if self.current_char() == '}' {
            self.advance();
        }

        declarations
    }

    fn parse_declaration(&mut self) -> Option<Declaration> {
        let property = self.parse_identifier().to_lowercase();
        if property.is_empty() {
            // Skip until ';' or '}'
            self.consume_while(|c| c != ';' && c != '}');
            return None;
        }

        self.skip_whitespace_and_comments();
        if self.current_char() != ':' {
            return None;
        }
        self.advance(); // :
        self.skip_whitespace_and_comments();

        let value = self.parse_value();

        Some(Declaration { property, value })
    }

    fn parse_value(&mut self) -> CssValue {
        self.skip_whitespace_and_comments();

        if self.eof() {
            return CssValue::Keyword("initial".to_string());
        }

        let c = self.current_char();

        // Color hex value
        if c == '#' {
            self.advance();
            let hex = self.consume_while(|c| c.is_ascii_hexdigit());
            if let Some(color) = Color::from_hex(&format!("#{hex}")) {
                return CssValue::Color(color);
            }
            return CssValue::Keyword(format!("#{hex}"));
        }

        // Number or length
        if c.is_ascii_digit() || c == '.' || c == '-' {
            return self.parse_number_or_length();
        }

        // Keyword or named color
        let ident = self.parse_identifier().to_lowercase();
        if let Some(color) = Color::from_name(&ident) {
            return CssValue::Color(color);
        }
        CssValue::Keyword(ident)
    }

    fn parse_number_or_length(&mut self) -> CssValue {
        let num_str = self.consume_while(|c| c.is_ascii_digit() || c == '.' || c == '-');
        let num: f32 = num_str.parse().unwrap_or(0.0);

        if self.eof() || self.current_char() == ';' || self.current_char() == '}' || self.current_char().is_ascii_whitespace() {
            return if num_str.contains('.') || num == 0.0 {
                CssValue::Number(num)
            } else {
                // Bare number treated as px for legacy compat
                CssValue::Length(num, Unit::Px)
            };
        }

        let unit = self.parse_identifier().to_lowercase();
        match unit.as_str() {
            "px" => CssValue::Length(num, Unit::Px),
            "em" => CssValue::Length(num, Unit::Em),
            "rem" => CssValue::Length(num, Unit::Rem),
            "%" => CssValue::Percentage(num),
            _ => CssValue::Length(num, Unit::Px),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_rule() {
        let css = "p { color: red; }";
        let stylesheet = parse_css(css);
        assert_eq!(stylesheet.rules.len(), 1);

        let rule = &stylesheet.rules[0];
        assert_eq!(rule.selectors.len(), 1);
        assert_eq!(rule.declarations.len(), 1);
        assert_eq!(rule.declarations[0].property, "color");
    }

    #[test]
    fn test_parse_multiple_declarations() {
        let css = "div { width: 100px; height: 50px; background-color: blue; }";
        let stylesheet = parse_css(css);
        let rule = &stylesheet.rules[0];
        assert_eq!(rule.declarations.len(), 3);

        // Check width
        assert_eq!(rule.declarations[0].property, "width");
        assert_eq!(rule.declarations[0].value, CssValue::Length(100.0, Unit::Px));

        // Check height
        assert_eq!(rule.declarations[1].property, "height");
        assert_eq!(rule.declarations[1].value, CssValue::Length(50.0, Unit::Px));
    }

    #[test]
    fn test_parse_id_selector() {
        let css = "#main { margin: 10px; }";
        let stylesheet = parse_css(css);
        let rule = &stylesheet.rules[0];
        match &rule.selectors[0] {
            Selector::Simple(s) => {
                assert_eq!(s.id, Some("main".to_string()));
            }
        }
    }

    #[test]
    fn test_parse_class_selector() {
        let css = ".container { padding: 20px; }";
        let stylesheet = parse_css(css);
        let rule = &stylesheet.rules[0];
        match &rule.selectors[0] {
            Selector::Simple(s) => {
                assert_eq!(s.classes, vec!["container".to_string()]);
            }
        }
    }

    #[test]
    fn test_parse_multiple_rules() {
        let css = "h1 { font-size: 24px; } p { font-size: 16px; }";
        let stylesheet = parse_css(css);
        assert_eq!(stylesheet.rules.len(), 2);
    }

    #[test]
    fn test_parse_hex_color() {
        let css = "div { color: #ff0000; }";
        let stylesheet = parse_css(css);
        let decl = &stylesheet.rules[0].declarations[0];
        assert_eq!(decl.value, CssValue::Color(Color::RED));
    }

    #[test]
    fn test_parse_comments() {
        let css = "/* comment */ p { /* another */ color: red; }";
        let stylesheet = parse_css(css);
        assert_eq!(stylesheet.rules.len(), 1);
    }

    #[test]
    fn test_parse_multiple_selectors() {
        let css = "h1, h2, h3 { color: blue; }";
        let stylesheet = parse_css(css);
        assert_eq!(stylesheet.rules[0].selectors.len(), 3);
    }
}
