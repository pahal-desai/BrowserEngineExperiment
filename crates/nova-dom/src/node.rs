//! DOM node types.

use std::collections::HashMap;

/// The type of a DOM node.
#[derive(Debug, Clone, PartialEq)]
pub enum NodeType {
    /// The document root.
    Document,
    /// An element node (e.g., `<div>`, `<p>`).
    Element(ElementData),
    /// A text node.
    Text(String),
    /// A comment node.
    Comment(String),
}

/// Data associated with an element node.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementData {
    /// The tag name (lowercase).
    pub tag_name: String,
    /// Element attributes.
    pub attributes: HashMap<String, String>,
}

impl ElementData {
    pub fn new(tag_name: String, attributes: HashMap<String, String>) -> Self {
        Self {
            tag_name,
            attributes,
        }
    }

    /// Get the value of the `id` attribute.
    pub fn id(&self) -> Option<&str> {
        self.attributes.get("id").map(|s| s.as_str())
    }

    /// Get the classes as an iterator.
    pub fn classes(&self) -> impl Iterator<Item = &str> {
        self.attributes
            .get("class")
            .map(|s| s.as_str())
            .unwrap_or("")
            .split_whitespace()
    }
}

/// A DOM node stored in the arena.
#[derive(Debug, Clone)]
pub struct Node {
    /// The node type and associated data.
    pub node_type: NodeType,
    /// Index of the parent node (None for root).
    pub parent: Option<nova_core::NodeId>,
    /// Indices of child nodes.
    pub children: Vec<nova_core::NodeId>,
}

impl Node {
    pub fn new(node_type: NodeType) -> Self {
        Self {
            node_type,
            parent: None,
            children: Vec::new(),
        }
    }

    /// Returns true if this is an element node.
    pub fn is_element(&self) -> bool {
        matches!(self.node_type, NodeType::Element(_))
    }

    /// Returns true if this is a text node.
    pub fn is_text(&self) -> bool {
        matches!(self.node_type, NodeType::Text(_))
    }

    /// Returns the element data, if this is an element.
    pub fn element_data(&self) -> Option<&ElementData> {
        match &self.node_type {
            NodeType::Element(data) => Some(data),
            _ => None,
        }
    }

    /// Returns the text content, if this is a text node.
    pub fn text_content(&self) -> Option<&str> {
        match &self.node_type {
            NodeType::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Returns the tag name, if this is an element.
    pub fn tag_name(&self) -> Option<&str> {
        self.element_data().map(|d| d.tag_name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_element_data() {
        let mut attrs = HashMap::new();
        attrs.insert("id".to_string(), "main".to_string());
        attrs.insert("class".to_string(), "container wide".to_string());
        let elem = ElementData::new("div".to_string(), attrs);

        assert_eq!(elem.id(), Some("main"));
        let classes: Vec<&str> = elem.classes().collect();
        assert_eq!(classes, vec!["container", "wide"]);
    }

    #[test]
    fn test_node_types() {
        let doc = Node::new(NodeType::Document);
        assert!(!doc.is_element());
        assert!(!doc.is_text());

        let text = Node::new(NodeType::Text("hello".to_string()));
        assert!(text.is_text());
        assert_eq!(text.text_content(), Some("hello"));

        let elem = Node::new(NodeType::Element(ElementData::new(
            "p".to_string(),
            HashMap::new(),
        )));
        assert!(elem.is_element());
        assert_eq!(elem.tag_name(), Some("p"));
    }
}
