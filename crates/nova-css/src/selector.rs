//! CSS selector types and specificity.

/// A CSS selector.
#[derive(Debug, Clone, PartialEq)]
pub enum Selector {
    Simple(SimpleSelector),
}

/// A simple selector: type, id, class, universal.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SimpleSelector {
    /// Element type selector (e.g., "div", "p").
    pub tag_name: Option<String>,
    /// ID selector (e.g., "#main").
    pub id: Option<String>,
    /// Class selectors (e.g., ".container", ".wide").
    pub classes: Vec<String>,
}

/// Specificity as (id_count, class_count, type_count).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Specificity(pub u32, pub u32, pub u32);

impl Selector {
    pub fn specificity(&self) -> Specificity {
        match self {
            Selector::Simple(simple) => simple.specificity(),
        }
    }
}

impl SimpleSelector {
    pub fn specificity(&self) -> Specificity {
        let id_count = if self.id.is_some() { 1 } else { 0 };
        let class_count = self.classes.len() as u32;
        let type_count = if self.tag_name.is_some() { 1 } else { 0 };
        Specificity(id_count, class_count, type_count)
    }

    /// Check if this selector matches a given element.
    pub fn matches(&self, tag_name: &str, id: Option<&str>, classes: &[&str]) -> bool {
        // Check tag name
        if let Some(ref sel_tag) = self.tag_name {
            if sel_tag != tag_name {
                return false;
            }
        }

        // Check id
        if let Some(ref sel_id) = self.id {
            match id {
                Some(elem_id) if elem_id == sel_id => {}
                _ => return false,
            }
        }

        // Check classes — all selector classes must be present
        for sel_class in &self.classes {
            if !classes.contains(&sel_class.as_str()) {
                return false;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_specificity_ordering() {
        // ID > class > type
        let id_sel = Specificity(1, 0, 0);
        let class_sel = Specificity(0, 1, 0);
        let type_sel = Specificity(0, 0, 1);

        assert!(id_sel > class_sel);
        assert!(class_sel > type_sel);
    }

    #[test]
    fn test_simple_selector_matches() {
        let sel = SimpleSelector {
            tag_name: Some("div".to_string()),
            id: None,
            classes: vec!["container".to_string()],
        };

        assert!(sel.matches("div", None, &["container", "wide"]));
        assert!(!sel.matches("p", None, &["container"]));
        assert!(!sel.matches("div", None, &["wide"]));
    }

    #[test]
    fn test_universal_selector() {
        let sel = SimpleSelector::default();
        assert!(sel.matches("div", None, &[]));
        assert!(sel.matches("p", Some("test"), &["foo"]));
    }

    #[test]
    fn test_id_selector() {
        let sel = SimpleSelector {
            tag_name: None,
            id: Some("main".to_string()),
            classes: vec![],
        };

        assert!(sel.matches("div", Some("main"), &[]));
        assert!(!sel.matches("div", Some("other"), &[]));
        assert!(!sel.matches("div", None, &[]));
    }
}
