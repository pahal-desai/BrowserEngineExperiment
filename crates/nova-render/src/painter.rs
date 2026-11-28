//! Software rasterizer: paints display commands to a pixel buffer.

use crate::display_list::{DisplayCommand, DisplayList};
use nova_core::Color;

/// A simple pixel buffer canvas.
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    /// Pixel data in row-major order, each pixel as 0x00RRGGBB.
    pub pixels: Vec<u32>,
}

impl Canvas {
    /// Create a new canvas filled with the given background color.
    pub fn new(width: u32, height: u32, background: Color) -> Self {
        let bg = background.to_rgb_u32();
        Self {
            width,
            height,
            pixels: vec![bg; (width * height) as usize],
        }
    }

    /// Paint a display list onto this canvas.
    pub fn paint(&mut self, display_list: &DisplayList) {
        for command in &display_list.commands {
            match command {
                DisplayCommand::FillRect { rect, color } => {
                    self.fill_rect(
                        rect.x() as i32,
                        rect.y() as i32,
                        rect.width() as i32,
                        rect.height() as i32,
                        *color,
                    );
                }
                DisplayCommand::DrawText {
                    text,
                    x,
                    y,
                    color,
                    font_size,
                } => {
                    self.draw_text_simple(text, *x as i32, *y as i32, *color, *font_size);
                }
                DisplayCommand::DrawBorder {
                    rect,
                    color,
                    width,
                } => {
                    self.draw_border(
                        rect.x() as i32,
                        rect.y() as i32,
                        rect.width() as i32,
                        rect.height() as i32,
                        *color,
                        *width as i32,
                    );
                }
            }
        }
    }

    /// Fill a rectangle with a solid color.
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        let pixel = color.to_rgb_u32();
        let x0 = x.max(0) as u32;
        let y0 = y.max(0) as u32;
        let x1 = ((x + w) as u32).min(self.width);
        let y1 = ((y + h) as u32).min(self.height);

        for py in y0..y1 {
            for px in x0..x1 {
                let idx = (py * self.width + px) as usize;
                if idx < self.pixels.len() {
                    if color.a == 255 {
                        self.pixels[idx] = pixel;
                    } else if color.a > 0 {
                        // Alpha blend
                        self.pixels[idx] = alpha_blend(self.pixels[idx], color);
                    }
                }
            }
        }
    }

    /// Draw a simple text representation using a built-in bitmap approach.
    /// For Milestone 1, we use a very simple character rendering.
    fn draw_text_simple(&mut self, text: &str, x: i32, y: i32, color: Color, font_size: f32) {
        let char_width = (font_size * 0.6) as i32;
        let char_height = font_size as i32;

        let mut cx = x;
        for ch in text.chars() {
            if ch == ' ' {
                cx += char_width;
                continue;
            }
            if ch == '\n' {
                // For now, just skip newlines
                continue;
            }

            // Draw a simple filled rectangle for each character as a placeholder
            // A real font renderer would use glyph outlines
            let glyph_width = (char_width as f32 * 0.8) as i32;
            let glyph_height = (char_height as f32 * 0.7) as i32;
            let glyph_y = y + (char_height - glyph_height) / 2;

            self.fill_rect(cx, glyph_y, glyph_width, glyph_height, color);
            cx += char_width;
        }
    }

    /// Draw a border rectangle (outline only).
    fn draw_border(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color, border_width: i32) {
        // Top border
        self.fill_rect(x, y, w, border_width, color);
        // Bottom border
        self.fill_rect(x, y + h - border_width, w, border_width, color);
        // Left border
        self.fill_rect(x, y, border_width, h, color);
        // Right border
        self.fill_rect(x + w - border_width, y, border_width, h, color);
    }

    /// Get pixel data as a slice (for display).
    pub fn pixel_data(&self) -> &[u32] {
        &self.pixels
    }
}

/// Alpha-blend a source color onto a destination pixel (in 0x00RRGGBB format).
fn alpha_blend(dst: u32, src: Color) -> u32 {
    let alpha = src.a as u32;
    let inv_alpha = 255 - alpha;

    let dr = (dst >> 16) & 0xFF;
    let dg = (dst >> 8) & 0xFF;
    let db = dst & 0xFF;

    let r = (src.r as u32 * alpha + dr * inv_alpha) / 255;
    let g = (src.g as u32 * alpha + dg * inv_alpha) / 255;
    let b = (src.b as u32 * alpha + db * inv_alpha) / 255;

    (r << 16) | (g << 8) | b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_creation() {
        let canvas = Canvas::new(100, 100, Color::WHITE);
        assert_eq!(canvas.pixels.len(), 10000);
        assert_eq!(canvas.pixels[0], Color::WHITE.to_rgb_u32());
    }

    #[test]
    fn test_fill_rect() {
        let mut canvas = Canvas::new(100, 100, Color::WHITE);
        canvas.fill_rect(10, 10, 20, 20, Color::RED);

        // Check a pixel inside the rect
        let idx = (15 * 100 + 15) as usize;
        assert_eq!(canvas.pixels[idx], Color::RED.to_rgb_u32());

        // Check a pixel outside the rect
        let idx = (5 * 100 + 5) as usize;
        assert_eq!(canvas.pixels[idx], Color::WHITE.to_rgb_u32());
    }

    #[test]
    fn test_clipping() {
        let mut canvas = Canvas::new(50, 50, Color::WHITE);
        // This should not panic — the rect extends beyond the canvas
        canvas.fill_rect(-10, -10, 100, 100, Color::RED);
        assert_eq!(canvas.pixels[0], Color::RED.to_rgb_u32());
    }

    #[test]
    fn test_alpha_blend() {
        let dst = Color::WHITE.to_rgb_u32();
        let src = Color::new(255, 0, 0, 128); // semi-transparent red
        let result = alpha_blend(dst, src);

        // Should be a pinkish color (blend of white and red)
        let r = (result >> 16) & 0xFF;
        let g = (result >> 8) & 0xFF;
        assert!(r > 128); // More red than green
        assert!(g > 0 && g < 255); // Some green from white
    }
}
