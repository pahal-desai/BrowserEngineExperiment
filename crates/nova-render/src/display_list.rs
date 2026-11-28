//! Display list: a flat list of drawing commands.

use nova_core::{Color, Rect};
use nova_layout::LayoutBox;
use nova_style::Display;

/// A single drawing command.
#[derive(Debug, Clone)]
pub enum DisplayCommand {
    /// Fill a rectangle with a solid color.
    FillRect {
        rect: Rect,
        color: Color,
    },
    /// Draw text at a position.
    DrawText {
        text: String,
        x: f32,
        y: f32,
        color: Color,
        font_size: f32,
    },
    /// Draw a border rectangle (outline).
    DrawBorder {
        rect: Rect,
        color: Color,
        width: f32,
    },
}

/// A list of display commands to paint.
#[derive(Debug, Default)]
pub struct DisplayList {
    pub commands: Vec<DisplayCommand>,
}

impl DisplayList {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    /// Build a display list from a layout tree.
    pub fn build(layout_root: &LayoutBox) -> Self {
        let mut list = DisplayList::new();
        list.render_layout_box(layout_root);
        list
    }

    fn render_layout_box(&mut self, layout_box: &LayoutBox) {
        if layout_box.style.display == Display::None {
            return;
        }

        // Paint background
        self.render_background(layout_box);

        // Paint borders
        self.render_borders(layout_box);

        // Paint text
        if let Some(ref text) = layout_box.text {
            if !text.trim().is_empty() {
                self.commands.push(DisplayCommand::DrawText {
                    text: text.clone(),
                    x: layout_box.content.x(),
                    y: layout_box.content.y(),
                    color: layout_box.style.color,
                    font_size: layout_box.style.font_size,
                });
            }
        }

        // Paint children
        for child in &layout_box.children {
            self.render_layout_box(child);
        }
    }

    fn render_background(&mut self, layout_box: &LayoutBox) {
        let bg = layout_box.style.background_color;
        if bg.a == 0 {
            return; // transparent
        }

        self.commands.push(DisplayCommand::FillRect {
            rect: layout_box.border_box(),
            color: bg,
        });
    }

    fn render_borders(&mut self, layout_box: &LayoutBox) {
        let border_width = layout_box.border.top;
        if border_width <= 0.0 {
            return;
        }

        self.commands.push(DisplayCommand::DrawBorder {
            rect: layout_box.border_box(),
            color: layout_box.style.border_color,
            width: border_width,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova_css::parse_css;
    use nova_html::parse_html;
    use nova_layout::layout_tree;
    use nova_style::matching::style_tree;

    #[test]
    fn test_display_list_generation() {
        let dom = parse_html("<div><p>Hello</p></div>");
        let css = parse_css("div { background-color: blue; } p { color: red; }");
        let styles = style_tree(&dom, &css);
        let layout = layout_tree(&dom, &styles, 800.0, 600.0);
        let display_list = DisplayList::build(&layout);

        // Should have at least a background rect and text
        assert!(!display_list.commands.is_empty());

        // Should have a blue background
        let has_blue_rect = display_list.commands.iter().any(|cmd| {
            matches!(cmd, DisplayCommand::FillRect { color, .. } if *color == Color::BLUE)
        });
        assert!(has_blue_rect);
    }

    #[test]
    fn test_text_in_display_list() {
        let dom = parse_html("<p>Hello Nova</p>");
        let css = parse_css("p { color: red; }");
        let styles = style_tree(&dom, &css);
        let layout = layout_tree(&dom, &styles, 800.0, 600.0);
        let display_list = DisplayList::build(&layout);

        let has_text = display_list.commands.iter().any(|cmd| {
            matches!(cmd, DisplayCommand::DrawText { text, .. } if text.contains("Hello Nova"))
        });
        assert!(has_text);
    }
}
