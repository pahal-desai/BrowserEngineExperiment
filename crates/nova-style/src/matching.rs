//! Style matching: apply CSS rules to DOM nodes.

use crate::computed::{ComputedStyle, Display};
use nova_core::NodeId;
use nova_css::parser::{Rule, Stylesheet};
use nova_css::selector::Selector;
use nova_css::value::CssValue;
use nova_dom::node::NodeType;
use nova_dom::DomTree;
use std::collections::HashMap;

/// A styled DOM tree: maps NodeId → ComputedStyle.
pub type StyleMap = HashMap<NodeId, ComputedStyle>;

/// Compute styles for all elements in the DOM tree.
pub fn style_tree(dom: &DomTree, stylesheet: &Stylesheet) -> StyleMap {
    let mut styles = HashMap::new();

    for id in dom.walk() {
        let node = match dom.get(id) {
            Some(n) => n,
            None => continue,
        };

        match &node.node_type {
            NodeType::Element(data) => {
                let mut style = ComputedStyle::default_for_element(&data.tag_name);

                // Collect matching rules with their specificity
                let mut matched_decls: Vec<_> = Vec::new();

                for rule in &stylesheet.rules {
                    for selector in &rule.selectors {
                        if selector_matches(selector, data) {
                            let spec = selector.specificity();
                            for decl in &rule.declarations {
                                matched_decls.push((spec, decl));
                            }
                        }
                    }
                }

                // Sort by specificity (lower first, so later ones override)
                matched_decls.sort_by_key(|(spec, _)| *spec);

                // Apply declarations
                for (_, decl) in &matched_decls {
                    apply_declaration(&mut style, &decl.property, &decl.value);
                }

                // Inherit inheritable properties from parent
                if let Some(parent_id) = node.parent {
                    if let Some(parent_style) = styles.get(&parent_id) {
                        inherit_style(&mut style, parent_style);
                    }
                }

                styles.insert(id, style);
            }
            NodeType::Text(_) => {
                // Text nodes inherit style from parent
                let mut style = ComputedStyle::default();
                style.display = Display::Inline;

                if let Some(parent_id) = node.parent {
                    if let Some(parent_style) = styles.get(&parent_id) {
                        style.color = parent_style.color;
                        style.font_size = parent_style.font_size;
                    }
                }

                styles.insert(id, style);
            }
            NodeType::Document => {
                styles.insert(id, ComputedStyle::default());
            }
            NodeType::Comment(_) => {}
        }
    }

    styles
}

/// Check if a selector matches an element.
fn selector_matches(selector: &Selector, element: &nova_dom::ElementData) -> bool {
    match selector {
        Selector::Simple(simple) => {
            let classes: Vec<&str> = element.classes().collect();
            simple.matches(
                &element.tag_name,
                element.id(),
                &classes,
            )
        }
    }
}

/// Apply a CSS declaration to a computed style.
fn apply_declaration(style: &mut ComputedStyle, property: &str, value: &CssValue) {
    let font_size = style.font_size;

    match property {
        "display" => {
            if let CssValue::Keyword(kw) = value {
                style.display = match kw.as_str() {
                    "block" => Display::Block,
                    "inline" => Display::Inline,
                    "none" => Display::None,
                    _ => style.display,
                };
            }
        }
        "width" => {
            if let Some(px) = value.to_px(font_size) {
                style.width = Some(px);
            } else if let CssValue::Keyword(kw) = value {
                if kw == "auto" {
                    style.width = None;
                }
            }
        }
        "height" => {
            if let Some(px) = value.to_px(font_size) {
                style.height = Some(px);
            } else if let CssValue::Keyword(kw) = value {
                if kw == "auto" {
                    style.height = None;
                }
            }
        }
        "margin" => {
            if let Some(px) = value.to_px(font_size) {
                style.margin_top = px;
                style.margin_right = px;
                style.margin_bottom = px;
                style.margin_left = px;
            }
        }
        "margin-top" => {
            if let Some(px) = value.to_px(font_size) {
                style.margin_top = px;
            }
        }
        "margin-right" => {
            if let Some(px) = value.to_px(font_size) {
                style.margin_right = px;
            }
        }
        "margin-bottom" => {
            if let Some(px) = value.to_px(font_size) {
                style.margin_bottom = px;
            }
        }
        "margin-left" => {
            if let Some(px) = value.to_px(font_size) {
                style.margin_left = px;
            }
        }
        "padding" => {
            if let Some(px) = value.to_px(font_size) {
                style.padding_top = px;
                style.padding_right = px;
                style.padding_bottom = px;
                style.padding_left = px;
            }
        }
        "padding-top" => {
            if let Some(px) = value.to_px(font_size) {
                style.padding_top = px;
            }
        }
        "padding-right" => {
            if let Some(px) = value.to_px(font_size) {
                style.padding_right = px;
            }
        }
        "padding-bottom" => {
            if let Some(px) = value.to_px(font_size) {
                style.padding_bottom = px;
            }
        }
        "padding-left" => {
            if let Some(px) = value.to_px(font_size) {
                style.padding_left = px;
            }
        }
        "border-width" => {
            if let Some(px) = value.to_px(font_size) {
                style.border_top_width = px;
                style.border_right_width = px;
                style.border_bottom_width = px;
                style.border_left_width = px;
            }
        }
        "border-color" => {
            if let Some(color) = value.to_color() {
                style.border_color = color;
            }
        }
        "color" => {
            if let Some(color) = value.to_color() {
                style.color = color;
            }
        }
        "background-color" | "background" => {
            if let Some(color) = value.to_color() {
                style.background_color = color;
            }
        }
        "font-size" => {
            if let Some(px) = value.to_px(font_size) {
                style.font_size = px;
            }
        }
        _ => {} // Unknown property — silently ignored
    }
}

/// Inherit inheritable properties from parent.
fn inherit_style(child: &mut ComputedStyle, parent: &ComputedStyle) {
    // color and font-size are inherited in CSS
    // Only inherit if child hasn't set them explicitly
    // For now, we always inherit color and font-size from parent
    // A more complete implementation would track which properties were explicitly set
    if child.color == ComputedStyle::default().color {
        child.color = parent.color;
    }
    if child.font_size == ComputedStyle::default().font_size {
        child.font_size = parent.font_size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova_css::parser::parse_css;
    use nova_html::parse_html;

    #[test]
    fn test_basic_style_resolution() {
        let dom = parse_html("<div><p>Hello</p></div>");
        let css = parse_css("p { color: red; }");
        let styles = style_tree(&dom, &css);

        // Find the <p> element
        let p_id = dom.find_element_by_tag("p").unwrap();
        let style = styles.get(&p_id).unwrap();
        assert_eq!(style.color, nova_core::Color::RED);
    }

    #[test]
    fn test_id_selector_style() {
        let dom = parse_html(r#"<div id="main">text</div>"#);
        let css = parse_css("#main { width: 500px; background-color: blue; }");
        let styles = style_tree(&dom, &css);

        let div_id = dom.find_element_by_tag("div").unwrap();
        let style = styles.get(&div_id).unwrap();
        assert_eq!(style.width, Some(500.0));
        assert_eq!(style.background_color, nova_core::Color::BLUE);
    }

    #[test]
    fn test_display_none() {
        let dom = parse_html("<div><span>hidden</span></div>");
        let css = parse_css("span { display: none; }");
        let styles = style_tree(&dom, &css);

        let span_id = dom.find_element_by_tag("span").unwrap();
        let style = styles.get(&span_id).unwrap();
        assert_eq!(style.display, Display::None);
    }

    #[test]
    fn test_default_block_display() {
        let dom = parse_html("<div>content</div>");
        let css = parse_css("");
        let styles = style_tree(&dom, &css);

        let div_id = dom.find_element_by_tag("div").unwrap();
        let style = styles.get(&div_id).unwrap();
        assert_eq!(style.display, Display::Block);
    }
}
