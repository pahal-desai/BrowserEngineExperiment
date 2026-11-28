//! # Nova Browser
//!
//! Main executable for the Nova browser engine.
//! Loads an HTML file, parses it, computes styles, performs layout,
//! and renders it to a pixel buffer (saved as a PPM image for now).

use nova_css::parse_css;
use nova_html::parse_html;
use nova_layout::layout_tree;
use nova_render::display_list::DisplayList;
use nova_render::Canvas;
use nova_style::matching::style_tree;
use std::env;
use std::fs;

/// Default viewport dimensions.
const VIEWPORT_WIDTH: f32 = 800.0;
const VIEWPORT_HEIGHT: f32 = 600.0;

fn main() {
    let args: Vec<String> = env::args().collect();

    let (html_source, css_source) = if args.len() > 1 {
        let html_path = &args[1];
        let html = match fs::read_to_string(html_path) {
            Ok(content) => content,
            Err(e) => {
                eprintln!("Error reading {}: {}", html_path, e);
                std::process::exit(1);
            }
        };

        // Check for a CSS file argument or extract <style> content
        let css = if args.len() > 2 {
            match fs::read_to_string(&args[2]) {
                Ok(content) => content,
                Err(e) => {
                    eprintln!("Warning: Could not read CSS file {}: {}", args[2], e);
                    String::new()
                }
            }
        } else {
            extract_inline_css(&html)
        };

        (html, css)
    } else {
        // Default demo page
        let html = r#"<!DOCTYPE html>
<html>
<head>
    <title>Nova Browser Engine</title>
</head>
<body>
    <h1>Welcome to Nova</h1>
    <p>This page is rendered by the Nova browser engine.</p>
    <div id="info">
        <p>Nova is an independent browser engine built from scratch in Rust.</p>
        <p>It does not embed or fork any existing engine.</p>
    </div>
</body>
</html>"#
            .to_string();

        let css = r#"
body { background-color: white; color: black; margin: 20px; }
h1 { color: navy; font-size: 32px; margin-bottom: 16px; }
p { margin-bottom: 10px; font-size: 16px; }
#info { background-color: #f0f0f0; padding: 15px; margin-top: 20px; border-width: 1px; border-color: #cccccc; }
"#
        .to_string();

        (html, css)
    };

    println!("Nova Browser Engine v0.1.0");
    println!("==========================");

    // Phase 1: Parse HTML
    println!("[1/5] Parsing HTML...");
    let dom = parse_html(&html_source);
    println!("      DOM tree: {} nodes", dom.len());

    // Phase 2: Parse CSS
    println!("[2/5] Parsing CSS...");
    let stylesheet = parse_css(&css_source);
    println!("      Stylesheet: {} rules", stylesheet.rules.len());

    // Phase 3: Compute styles
    println!("[3/5] Computing styles...");
    let styles = style_tree(&dom, &stylesheet);
    println!("      Styled {} elements", styles.len());

    // Phase 4: Layout
    println!("[4/5] Performing layout...");
    let layout = layout_tree(&dom, &styles, VIEWPORT_WIDTH, VIEWPORT_HEIGHT);
    println!(
        "      Layout complete: {}x{} viewport",
        VIEWPORT_WIDTH, VIEWPORT_HEIGHT
    );

    // Phase 5: Render
    println!("[5/5] Rendering...");
    let display_list = DisplayList::build(&layout);
    println!("      Display list: {} commands", display_list.commands.len());

    let mut canvas = Canvas::new(
        VIEWPORT_WIDTH as u32,
        VIEWPORT_HEIGHT as u32,
        nova_core::Color::WHITE,
    );
    canvas.paint(&display_list);

    // Save output as PPM image
    let output_path = if args.len() > 1 {
        "output.ppm".to_string()
    } else {
        "nova_output.ppm".to_string()
    };

    match save_ppm(&canvas, &output_path) {
        Ok(_) => println!("\nRendered to: {}", output_path),
        Err(e) => eprintln!("\nError saving output: {}", e),
    }

    println!("\nDone! Nova rendered the page successfully.");
}

/// Extract CSS from inline <style> tags.
fn extract_inline_css(html: &str) -> String {
    let mut css = String::new();
    let lower = html.to_lowercase();
    let mut search_from = 0;

    loop {
        let start_tag = match lower[search_from..].find("<style") {
            Some(pos) => search_from + pos,
            None => break,
        };

        let content_start = match lower[start_tag..].find('>') {
            Some(pos) => start_tag + pos + 1,
            None => break,
        };

        let content_end = match lower[content_start..].find("</style>") {
            Some(pos) => content_start + pos,
            None => break,
        };

        css.push_str(&html[content_start..content_end]);
        css.push('\n');

        search_from = content_end + 8;
    }

    css
}

/// Save a canvas as a PPM (Portable Pixmap) image file.
fn save_ppm(canvas: &Canvas, path: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = fs::File::create(path)?;

    // PPM header
    writeln!(file, "P6")?;
    writeln!(file, "{} {}", canvas.width, canvas.height)?;
    writeln!(file, "255")?;

    // Pixel data (RGB, 3 bytes per pixel)
    for &pixel in canvas.pixel_data() {
        let r = ((pixel >> 16) & 0xFF) as u8;
        let g = ((pixel >> 8) & 0xFF) as u8;
        let b = (pixel & 0xFF) as u8;
        file.write_all(&[r, g, b])?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_inline_css() {
        let html = r#"<html><head><style>body { color: red; }</style></head></html>"#;
        let css = extract_inline_css(html);
        assert!(css.contains("color: red"));
    }

    #[test]
    fn test_full_pipeline() {
        let html = "<html><body><p>Test</p></body></html>";
        let css = "p { color: blue; }";

        let dom = parse_html(html);
        let stylesheet = parse_css(css);
        let styles = style_tree(&dom, &stylesheet);
        let layout = layout_tree(&dom, &styles, 800.0, 600.0);
        let display_list = DisplayList::build(&layout);
        let mut canvas = Canvas::new(800, 600, nova_core::Color::WHITE);
        canvas.paint(&display_list);

        // Should complete without panicking
        assert_eq!(canvas.width, 800);
        assert_eq!(canvas.height, 600);
        assert!(!display_list.commands.is_empty());
    }
}
