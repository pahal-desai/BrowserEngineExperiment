//! Layout algorithm.
//!
//! Builds a layout tree from a styled DOM and computes positions
//! and dimensions for each box using block formatting context.

use crate::box_model::{BoxType, LayoutBox};
use nova_core::{EdgeSizes, NodeId, Rect};
use nova_dom::node::NodeType;
use nova_dom::DomTree;
use nova_style::matching::StyleMap;
use nova_style::{ComputedStyle, Display};

/// Build and lay out the box tree from a styled DOM.
pub fn layout_tree(
    dom: &DomTree,
    styles: &StyleMap,
    viewport_width: f32,
    _viewport_height: f32,
) -> LayoutBox {
    // Build the box tree
    let root_id = dom.root_id();
    let mut root_box = build_box_tree(dom, styles, root_id);

    // Layout from the root with the viewport as the containing block
    root_box.content = Rect::new(0.0, 0.0, viewport_width, 0.0);
    layout_block(&mut root_box);

    root_box
}

/// Recursively build the box tree from DOM + styles.
fn build_box_tree(dom: &DomTree, styles: &StyleMap, node_id: NodeId) -> LayoutBox {
    let node = match dom.get(node_id) {
        Some(n) => n,
        None => return LayoutBox::new(BoxType::Block, None, ComputedStyle::default()),
    };

    let style = styles
        .get(&node_id)
        .cloned()
        .unwrap_or_default();

    // Skip display:none elements
    if style.display == Display::None {
        let mut b = LayoutBox::new(BoxType::Block, Some(node_id), style);
        b.content = Rect::default();
        return b;
    }

    let box_type = match &node.node_type {
        NodeType::Document => BoxType::Block,
        NodeType::Element(_) => match style.display {
            Display::Block => BoxType::Block,
            Display::Inline => BoxType::Inline,
            Display::None => BoxType::Block,
        },
        NodeType::Text(text) => {
            let mut b = LayoutBox::new(BoxType::Inline, Some(node_id), style);
            b.text = Some(text.clone());
            return b;
        }
        NodeType::Comment(_) => return LayoutBox::new(BoxType::Block, None, style),
    };

    let mut layout_box = LayoutBox::new(box_type, Some(node_id), style);

    for &child_id in dom.children(node_id) {
        let child_node = match dom.get(child_id) {
            Some(n) => n,
            None => continue,
        };

        let child_style = styles.get(&child_id).cloned().unwrap_or_default();
        if child_style.display == Display::None {
            continue;
        }

        let child_box = build_box_tree(dom, styles, child_id);

        // If we're a block container and encounter inline content,
        // wrap it in an anonymous block (simplified)
        match (&child_node.node_type, box_type) {
            (NodeType::Comment(_), _) => continue,
            _ => {
                layout_box.children.push(child_box);
            }
        }
    }

    layout_box
}

/// Perform block layout on a box and its children.
fn layout_block(layout_box: &mut LayoutBox) {
    // Calculate width
    calculate_block_width(layout_box);

    // Apply padding, border, margin from style
    apply_box_model(layout_box);

    // Layout children
    layout_block_children(layout_box);

    // Calculate height
    calculate_block_height(layout_box);
}

/// Calculate the width of a block box.
fn calculate_block_width(layout_box: &mut LayoutBox) {
    let style = &layout_box.style;
    let containing_width = layout_box.content.width();

    // If width is explicitly set, use it
    if let Some(w) = style.width {
        layout_box.content.size.width = w;
    } else {
        // Auto width: fill available space minus margins/padding/border
        let h_margin = style.margin_left + style.margin_right;
        let h_padding = style.padding_left + style.padding_right;
        let h_border = style.border_left_width + style.border_right_width;
        let available = containing_width - h_margin - h_padding - h_border;
        layout_box.content.size.width = available.max(0.0);
    }
}

/// Apply padding, border, and margin from computed style.
fn apply_box_model(layout_box: &mut LayoutBox) {
    let style = &layout_box.style;

    layout_box.padding = EdgeSizes::new(
        style.padding_top,
        style.padding_right,
        style.padding_bottom,
        style.padding_left,
    );

    layout_box.border = EdgeSizes::new(
        style.border_top_width,
        style.border_right_width,
        style.border_bottom_width,
        style.border_left_width,
    );

    layout_box.margin = EdgeSizes::new(
        style.margin_top,
        style.margin_right,
        style.margin_bottom,
        style.margin_left,
    );
}

/// Layout children of a block box.
fn layout_block_children(layout_box: &mut LayoutBox) {
    let content_x = layout_box.content.x() + layout_box.padding.left + layout_box.border.left;
    let mut cursor_y = layout_box.content.y() + layout_box.padding.top + layout_box.border.top;
    let content_width = layout_box.content.width();

    for child in &mut layout_box.children {
        // Set the child's containing block width
        child.content.size.width = content_width;
        child.content.origin.x = content_x;
        child.content.origin.y = cursor_y + child.style.margin_top;

        match child.box_type {
            BoxType::Block | BoxType::AnonymousBlock => {
                layout_block(child);
                cursor_y = child.margin_box().bottom();
            }
            BoxType::Inline => {
                // Simple inline layout: text gets estimated dimensions
                if let Some(ref text) = child.text {
                    let font_size = child.style.font_size;
                    // Approximate: 0.6 * font_size per character width
                    let text_width = text.len() as f32 * font_size * 0.6;
                    let text_width = text_width.min(content_width);
                    child.content.size.width = text_width;
                    child.content.size.height = font_size * 1.2; // line height
                    child.content.origin.x = content_x;
                    child.content.origin.y = cursor_y;
                    cursor_y += child.content.height();
                } else {
                    // Inline element with children
                    child.content.size.width = content_width;
                    layout_block(child);
                    cursor_y = child.margin_box().bottom();
                }
            }
        }
    }
}

/// Calculate the height of a block box.
fn calculate_block_height(layout_box: &mut LayoutBox) {
    // If height is explicitly set, use it
    if let Some(h) = layout_box.style.height {
        layout_box.content.size.height = h;
        return;
    }

    // Auto height: sum of children's margin boxes
    let mut height = 0.0;
    for child in &layout_box.children {
        let child_bottom = child.margin_box().bottom() - layout_box.content.y()
            - layout_box.padding.top - layout_box.border.top;
        if child_bottom > height {
            height = child_bottom;
        }
    }

    // Add padding and border
    height += layout_box.padding.vertical() + layout_box.border.vertical();

    layout_box.content.size.height = height;
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova_css::parse_css;
    use nova_html::parse_html;
    use nova_style::matching::style_tree;

    #[test]
    fn test_basic_layout() {
        let dom = parse_html("<div><p>Hello</p></div>");
        let css = parse_css("div { width: 200px; } p { margin: 10px; }");
        let styles = style_tree(&dom, &css);
        let layout = layout_tree(&dom, &styles, 800.0, 600.0);

        // Root should have content width of 800 (viewport)
        assert_eq!(layout.content.width(), 800.0);

        // Should have children
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_explicit_dimensions() {
        let dom = parse_html("<div>text</div>");
        let css = parse_css("div { width: 300px; height: 100px; }");
        let styles = style_tree(&dom, &css);
        let layout = layout_tree(&dom, &styles, 800.0, 600.0);

        // Find the div box
        let div_box = &layout.children[0];
        assert_eq!(div_box.content.width(), 300.0);
        assert_eq!(div_box.content.height(), 100.0);
    }

    #[test]
    fn test_padding_and_margin() {
        let dom = parse_html("<div>content</div>");
        let css = parse_css("div { width: 200px; padding: 10px; margin: 20px; }");
        let styles = style_tree(&dom, &css);
        let layout = layout_tree(&dom, &styles, 800.0, 600.0);

        let div_box = &layout.children[0];
        assert_eq!(div_box.padding.top, 10.0);
        assert_eq!(div_box.margin.top, 20.0);

        let border_box = div_box.border_box();
        assert_eq!(border_box.width(), 220.0); // 200 + 10 + 10
    }
}
