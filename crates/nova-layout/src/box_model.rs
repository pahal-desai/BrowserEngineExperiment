//! Box model types.

use nova_core::{EdgeSizes, NodeId, Rect};
use nova_style::ComputedStyle;

/// The type of a layout box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BoxType {
    /// A block-level box.
    Block,
    /// An inline-level box.
    Inline,
    /// An anonymous block box (wraps inline content in block context).
    AnonymousBlock,
}

/// A layout box with computed dimensions and position.
#[derive(Debug, Clone)]
pub struct LayoutBox {
    /// The DOM node this box corresponds to (None for anonymous boxes).
    pub node_id: Option<NodeId>,
    /// The box type.
    pub box_type: BoxType,
    /// The content area rectangle (position + dimensions).
    pub content: Rect,
    /// Padding edges.
    pub padding: EdgeSizes,
    /// Border edges.
    pub border: EdgeSizes,
    /// Margin edges.
    pub margin: EdgeSizes,
    /// Child boxes.
    pub children: Vec<LayoutBox>,
    /// Text content (for inline text boxes).
    pub text: Option<String>,
    /// The computed style for this box.
    pub style: ComputedStyle,
}

impl LayoutBox {
    pub fn new(box_type: BoxType, node_id: Option<NodeId>, style: ComputedStyle) -> Self {
        Self {
            node_id,
            box_type,
            content: Rect::default(),
            padding: EdgeSizes::default(),
            border: EdgeSizes::default(),
            margin: EdgeSizes::default(),
            children: Vec::new(),
            text: None,
            style,
        }
    }

    /// The padding box rectangle.
    pub fn padding_box(&self) -> Rect {
        Rect::new(
            self.content.x() - self.padding.left,
            self.content.y() - self.padding.top,
            self.content.width() + self.padding.horizontal(),
            self.content.height() + self.padding.vertical(),
        )
    }

    /// The border box rectangle.
    pub fn border_box(&self) -> Rect {
        let padding = self.padding_box();
        Rect::new(
            padding.x() - self.border.left,
            padding.y() - self.border.top,
            padding.width() + self.border.horizontal(),
            padding.height() + self.border.vertical(),
        )
    }

    /// The margin box rectangle.
    pub fn margin_box(&self) -> Rect {
        let border = self.border_box();
        Rect::new(
            border.x() - self.margin.left,
            border.y() - self.margin.top,
            border.width() + self.margin.horizontal(),
            border.height() + self.margin.vertical(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_box_dimensions() {
        let mut b = LayoutBox::new(BoxType::Block, None, ComputedStyle::default());
        b.content = Rect::new(10.0, 10.0, 100.0, 50.0);
        b.padding = EdgeSizes::uniform(5.0);
        b.border = EdgeSizes::uniform(1.0);
        b.margin = EdgeSizes::uniform(10.0);

        let padding_box = b.padding_box();
        assert_eq!(padding_box.width(), 110.0); // 100 + 5 + 5
        assert_eq!(padding_box.height(), 60.0);  // 50 + 5 + 5

        let border_box = b.border_box();
        assert_eq!(border_box.width(), 112.0); // 110 + 1 + 1
        assert_eq!(border_box.height(), 62.0);  // 60 + 1 + 1

        let margin_box = b.margin_box();
        assert_eq!(margin_box.width(), 132.0); // 112 + 10 + 10
        assert_eq!(margin_box.height(), 82.0);  // 62 + 10 + 10
    }
}
