//! Node identifiers for the DOM tree.

/// A unique identifier for a DOM node, used as an index into the node arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

impl NodeId {
    /// Create a new NodeId.
    pub fn new(index: usize) -> Self {
        Self(index)
    }

    /// Get the underlying index.
    pub fn index(self) -> usize {
        self.0
    }
}

impl From<usize> for NodeId {
    fn from(index: usize) -> Self {
        Self(index)
    }
}

impl From<NodeId> for usize {
    fn from(id: NodeId) -> Self {
        id.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_node_id_new_and_index() {
        let id0 = NodeId::new(0);
        let id42 = NodeId::new(42);
        assert_eq!(id0.index(), 0);
        assert_eq!(id42.index(), 42);
        assert_eq!(NodeId(7).index(), 7);
    }

    #[test]
    fn test_node_id_from_conversions() {
        let id = NodeId::from(15usize);
        assert_eq!(id, NodeId::new(15));

        let raw: usize = id.into();
        assert_eq!(raw, 15);
        assert_eq!(usize::from(NodeId(99)), 99);
    }

    #[test]
    fn test_node_id_copy_eq_and_hash() {
        let a = NodeId::new(3);
        let b = a; // Copy
        let c = NodeId::new(4);
        assert_eq!(a, b);
        assert_ne!(a, c);

        let mut set = HashSet::new();
        set.insert(a);
        set.insert(b);
        set.insert(c);
        assert_eq!(set.len(), 2);
        assert!(set.contains(&NodeId(3)));
    }
}
