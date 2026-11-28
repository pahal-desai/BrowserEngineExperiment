//! DOM tree backed by an arena allocator.

use crate::node::{ElementData, Node, NodeType};
use nova_core::NodeId;
use std::collections::HashMap;

/// Arena-based DOM tree.
///
/// Nodes are stored in a Vec and referenced by NodeId (index).
/// This avoids pointer-based trees and is cache-friendly.
#[derive(Debug)]
pub struct DomTree {
    nodes: Vec<Node>,
}

impl DomTree {
    /// Create a new DOM tree with a Document root node.
    pub fn new() -> Self {
        let root = Node::new(NodeType::Document);
        Self { nodes: vec![root] }
    }

    /// Returns the root node id (always 0).
    pub fn root_id(&self) -> NodeId {
        NodeId::new(0)
    }

    /// Get a reference to a node by id.
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.index())
    }

    /// Get a mutable reference to a node by id.
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(id.index())
    }

    /// Total number of nodes in the tree.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns true if the tree has only the root.
    pub fn is_empty(&self) -> bool {
        self.nodes.len() <= 1
    }

    /// Create a new element node and add it as a child of `parent`.
    pub fn create_element(
        &mut self,
        parent: NodeId,
        tag_name: &str,
        attributes: HashMap<String, String>,
    ) -> NodeId {
        let id = NodeId::new(self.nodes.len());
        let mut node = Node::new(NodeType::Element(ElementData::new(
            tag_name.to_lowercase(),
            attributes,
        )));
        node.parent = Some(parent);
        self.nodes.push(node);

        // Add as child of parent
        if let Some(parent_node) = self.nodes.get_mut(parent.index()) {
            parent_node.children.push(id);
        }

        id
    }

    /// Create a new text node and add it as a child of `parent`.
    pub fn create_text(&mut self, parent: NodeId, text: &str) -> NodeId {
        let id = NodeId::new(self.nodes.len());
        let mut node = Node::new(NodeType::Text(text.to_string()));
        node.parent = Some(parent);
        self.nodes.push(node);

        if let Some(parent_node) = self.nodes.get_mut(parent.index()) {
            parent_node.children.push(id);
        }

        id
    }

    /// Create a comment node and add it as a child of `parent`.
    pub fn create_comment(&mut self, parent: NodeId, text: &str) -> NodeId {
        let id = NodeId::new(self.nodes.len());
        let mut node = Node::new(NodeType::Comment(text.to_string()));
        node.parent = Some(parent);
        self.nodes.push(node);

        if let Some(parent_node) = self.nodes.get_mut(parent.index()) {
            parent_node.children.push(id);
        }

        id
    }

    /// Get children of a node.
    pub fn children(&self, id: NodeId) -> &[NodeId] {
        self.get(id)
            .map(|n| n.children.as_slice())
            .unwrap_or(&[])
    }

    /// Get parent of a node.
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.get(id).and_then(|n| n.parent)
    }

    /// Iterate over all nodes in document order (pre-order DFS).
    pub fn walk(&self) -> Vec<NodeId> {
        let mut result = Vec::new();
        let mut stack = vec![self.root_id()];
        while let Some(id) = stack.pop() {
            result.push(id);
            if let Some(node) = self.get(id) {
                // Push children in reverse so leftmost is processed first
                for child in node.children.iter().rev() {
                    stack.push(*child);
                }
            }
        }
        result
    }

    /// Find the first element with a given tag name.
    pub fn find_element_by_tag(&self, tag_name: &str) -> Option<NodeId> {
        for id in self.walk() {
            if let Some(node) = self.get(id) {
                if let Some(data) = node.element_data() {
                    if data.tag_name == tag_name {
                        return Some(id);
                    }
                }
            }
        }
        None
    }
}

impl Default for DomTree {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_tree() {
        let mut tree = DomTree::new();
        let root = tree.root_id();

        let html = tree.create_element(root, "html", HashMap::new());
        let body = tree.create_element(html, "body", HashMap::new());
        let p = tree.create_element(body, "p", HashMap::new());
        let text = tree.create_text(p, "Hello, Nova!");

        assert_eq!(tree.len(), 5); // Document + html + body + p + text
        assert_eq!(tree.children(root).len(), 1);
        assert_eq!(tree.children(html).len(), 1);
        assert_eq!(tree.children(body).len(), 1);
        assert_eq!(tree.children(p).len(), 1);

        assert_eq!(tree.parent(text), Some(p));
        assert_eq!(tree.parent(p), Some(body));
        assert_eq!(tree.parent(body), Some(html));

        let text_node = tree.get(text).unwrap();
        assert_eq!(text_node.text_content(), Some("Hello, Nova!"));
    }

    #[test]
    fn test_walk_order() {
        let mut tree = DomTree::new();
        let root = tree.root_id();
        let html = tree.create_element(root, "html", HashMap::new());
        let head = tree.create_element(html, "head", HashMap::new());
        let body = tree.create_element(html, "body", HashMap::new());
        let _title = tree.create_text(head, "Title");
        let _p = tree.create_element(body, "p", HashMap::new());

        let walk = tree.walk();
        // Should be: Document, html, head, "Title", body, p
        assert_eq!(walk.len(), 6);
        assert_eq!(walk[0], root);
        assert_eq!(walk[1], html);
        assert_eq!(walk[2], head);
    }

    #[test]
    fn test_find_element() {
        let mut tree = DomTree::new();
        let root = tree.root_id();
        let html = tree.create_element(root, "html", HashMap::new());
        let body = tree.create_element(html, "body", HashMap::new());
        let _div = tree.create_element(body, "div", HashMap::new());

        assert_eq!(tree.find_element_by_tag("body"), Some(body));
        assert_eq!(tree.find_element_by_tag("span"), None);
    }
}
