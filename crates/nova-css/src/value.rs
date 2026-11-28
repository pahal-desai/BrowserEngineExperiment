//! CSS value types.

use nova_core::Color;

/// A CSS value.
#[derive(Debug, Clone, PartialEq)]
pub enum CssValue {
    /// A keyword value (e.g., "block", "none", "auto", "inherit").
    Keyword(String),
    /// A length with unit (px, em, etc.).
    Length(f32, Unit),
    /// A percentage value.
    Percentage(f32),
    /// A color value.
    Color(Color),
    /// A number without units.
    Number(f32),
}

/// CSS length units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unit {
    Px,
    Em,
    Rem,
    Percent,
}

impl CssValue {
    /// Convert this value to pixels.
    /// For now, only px and em (with a base font size) are supported.
    pub fn to_px(&self, font_size: f32) -> Option<f32> {
        match self {
            CssValue::Length(v, Unit::Px) => Some(*v),
            CssValue::Length(v, Unit::Em) => Some(v * font_size),
            CssValue::Length(v, Unit::Rem) => Some(v * 16.0), // default root font size
            CssValue::Number(v) => Some(*v),
            CssValue::Percentage(v) => None, // needs containing block
            _ => None,
        }
    }

    /// Try to interpret this value as a color.
    pub fn to_color(&self) -> Option<Color> {
        match self {
            CssValue::Color(c) => Some(*c),
            CssValue::Keyword(name) => Color::from_name(name),
            _ => None,
        }
    }
}

impl Default for CssValue {
    fn default() -> Self {
        CssValue::Keyword("initial".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_length_to_px() {
        let v = CssValue::Length(16.0, Unit::Px);
        assert_eq!(v.to_px(16.0), Some(16.0));

        let v = CssValue::Length(2.0, Unit::Em);
        assert_eq!(v.to_px(16.0), Some(32.0));
    }

    #[test]
    fn test_color_value() {
        let v = CssValue::Color(Color::RED);
        assert_eq!(v.to_color(), Some(Color::RED));

        let v = CssValue::Keyword("blue".to_string());
        assert_eq!(v.to_color(), Some(Color::BLUE));
    }
}
