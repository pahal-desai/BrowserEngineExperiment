//! Computed style values.

use nova_core::Color;

/// The computed display value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Display {
    Block,
    Inline,
    None,
}

/// Computed style properties for a single element.
#[derive(Debug, Clone)]
pub struct ComputedStyle {
    pub display: Display,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub margin_top: f32,
    pub margin_right: f32,
    pub margin_bottom: f32,
    pub margin_left: f32,
    pub padding_top: f32,
    pub padding_right: f32,
    pub padding_bottom: f32,
    pub padding_left: f32,
    pub border_top_width: f32,
    pub border_right_width: f32,
    pub border_bottom_width: f32,
    pub border_left_width: f32,
    pub border_color: Color,
    pub color: Color,
    pub background_color: Color,
    pub font_size: f32,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        Self {
            display: Display::Inline,
            width: None,
            height: None,
            margin_top: 0.0,
            margin_right: 0.0,
            margin_bottom: 0.0,
            margin_left: 0.0,
            padding_top: 0.0,
            padding_right: 0.0,
            padding_bottom: 0.0,
            padding_left: 0.0,
            border_top_width: 0.0,
            border_right_width: 0.0,
            border_bottom_width: 0.0,
            border_left_width: 0.0,
            border_color: Color::BLACK,
            color: Color::BLACK,
            background_color: Color::TRANSPARENT,
            font_size: 16.0,
        }
    }
}

/// Block-level elements (default display: block).
const BLOCK_ELEMENTS: &[&str] = &[
    "html", "body", "div", "p", "h1", "h2", "h3", "h4", "h5", "h6",
    "ul", "ol", "li", "table", "section", "article", "header", "footer",
    "main", "nav", "aside", "blockquote", "pre", "form", "hr",
];

impl ComputedStyle {
    /// Create a default style for an element, with appropriate display value.
    pub fn default_for_element(tag_name: &str) -> Self {
        let display = if BLOCK_ELEMENTS.contains(&tag_name) {
            Display::Block
        } else {
            Display::Inline
        };

        let font_size = match tag_name {
            "h1" => 32.0,
            "h2" => 24.0,
            "h3" => 18.72,
            "h4" => 16.0,
            "h5" => 13.28,
            "h6" => 10.72,
            _ => 16.0,
        };

        Self {
            display,
            font_size,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_display() {
        let div_style = ComputedStyle::default_for_element("div");
        assert_eq!(div_style.display, Display::Block);

        let span_style = ComputedStyle::default_for_element("span");
        assert_eq!(span_style.display, Display::Inline);
    }

    #[test]
    fn test_heading_font_sizes() {
        let h1 = ComputedStyle::default_for_element("h1");
        let h2 = ComputedStyle::default_for_element("h2");
        let p = ComputedStyle::default_for_element("p");

        assert!(h1.font_size > h2.font_size);
        assert!(h2.font_size > p.font_size);
    }
}
