//! HTML tree builder.
//!
//! Takes tokens from the tokenizer and builds a DOM tree.
//! This is a simplified tree builder — it doesn't implement the full
//! HTML5 insertion modes, but handles common well-formed HTML.

use crate::tokenizer::{Token, Tokenizer};
use nova_core::NodeId;
use nova_dom::DomTree;

/// Void elements that cannot have children.
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link",
    "meta", "param", "source", "track", "wbr",
];

fn is_void_element(tag_name: &str) -> bool {
    VOID_ELEMENTS.contains(&tag_name)
}

/// Parse an HTML string into a DOM tree.
pub fn parse_html(html: &str) -> DomTree {
    let mut tokenizer = Tokenizer::new(html);
    let tokens = tokenizer.tokenize();

    let mut tree = DomTree::new();
    let root = tree.root_id();

    // Stack of open element IDs — current insertion point is the top.
    let mut open_elements: Vec<NodeId> = vec![root];

    for token in tokens {
        match token {
            Token::StartTag {
                name,
                attributes,
                self_closing,
            } => {
                let parent = *open_elements.last().unwrap_or(&root);
                let node_id = tree.create_element(parent, &name, attributes);

                if !self_closing && !is_void_element(&name) {
                    open_elements.push(node_id);
                }
            }
            Token::EndTag { name } => {
                // Pop back to the matching open element
                if let Some(pos) = open_elements.iter().rposition(|&id| {
                    tree.get(id)
                        .and_then(|n| n.tag_name())
                        .map(|t| t == name)
                        .unwrap_or(false)
                }) {
                    open_elements.truncate(pos);
                }
                // If no matching element found, ignore the end tag (error recovery)
            }
            Token::Text(text) => {
                // Skip whitespace-only text nodes at the top level
                if !text.trim().is_empty() {
                    let parent = *open_elements.last().unwrap_or(&root);
                    tree.create_text(parent, &text);
                }
            }
            Token::Comment(text) => {
                let parent = *open_elements.last().unwrap_or(&root);
                tree.create_comment(parent, &text);
            }
            Token::Doctype(_) => {
                // Acknowledged but not stored as a node for now
            }
            Token::Eof => break,
        }
    }

    tree
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_html() {
        let tree = parse_html("<html><body><p>Hello</p></body></html>");
        let root = tree.root_id();

        // Root should have one child: <html>
        assert_eq!(tree.children(root).len(), 1);

        let html_id = tree.children(root)[0];
        let html_node = tree.get(html_id).unwrap();
        assert_eq!(html_node.tag_name(), Some("html"));

        // <html> has <body>
        assert_eq!(tree.children(html_id).len(), 1);
        let body_id = tree.children(html_id)[0];

        // <body> has <p>
        assert_eq!(tree.children(body_id).len(), 1);
        let p_id = tree.children(body_id)[0];

        // <p> has text
        assert_eq!(tree.children(p_id).len(), 1);
        let text_id = tree.children(p_id)[0];
        let text_node = tree.get(text_id).unwrap();
        assert_eq!(text_node.text_content(), Some("Hello"));
    }

    #[test]
    fn test_parse_with_attributes() {
        let tree = parse_html(r#"<div id="main" class="container">text</div>"#);
        let root = tree.root_id();
        let div_id = tree.children(root)[0];
        let div_node = tree.get(div_id).unwrap();
        let data = div_node.element_data().unwrap();
        assert_eq!(data.id(), Some("main"));
        let classes: Vec<&str> = data.classes().collect();
        assert_eq!(classes, vec!["container"]);
    }

    #[test]
    fn test_parse_void_elements() {
        let tree = parse_html("<p>Hello<br>World</p>");
        let root = tree.root_id();
        let p_id = tree.children(root)[0];
        // <p> should have: text "Hello", <br>, text "World"
        assert_eq!(tree.children(p_id).len(), 3);
    }

    #[test]
    fn test_parse_nested() {
        let html = r#"<html>
<head><title>Test Page</title></head>
<body>
<div id="content">
<h1>Welcome</h1>
<p>First paragraph</p>
<p>Second paragraph</p>
</div>
</body>
</html>"#;
        let tree = parse_html(html);
        let body = tree.find_element_by_tag("body").unwrap();
        let div = tree.children(body).iter()
            .find(|&&id| tree.get(id).unwrap().tag_name() == Some("div"))
            .copied()
            .unwrap();

        // div should contain h1 and two p elements
        let element_children: Vec<_> = tree.children(div)
            .iter()
            .filter(|&&id| tree.get(id).unwrap().is_element())
            .collect();
        assert_eq!(element_children.len(), 3); // h1, p, p
    }
}
