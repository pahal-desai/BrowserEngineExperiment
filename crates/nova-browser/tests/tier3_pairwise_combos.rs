mod common;

use common::{
    run_nova_headless, EdgesPx, RectPx, TempWorkspace, HEADLESS_TIMEOUT, RGB_BLACK, RGB_MAGENTA,
    RGB_NAVY, RGB_RED, RGB_WHITE,
};

// ============================================================================
// Tier 3: Cross-Feature Pairwise Combinations (15 tests — all C(6,2) pairs)
// ============================================================================

#[test]
fn t3_pair_01_html_and_css() {
    // (F-HTML, F-CSS): <style> raw text w/ '>' combinator, <title> Display::None, &amp; entity
    let ws = TempWorkspace::new("t3_pair_01");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<title>SecretTitle</title>
<style>
body { margin: 0px; background-color: #ffffff; }
div > p { color: #ff0000; }
.box { width: 200px; height: 60px; background-color: #eeeeee; }
p { color: #000080; font-size: 18px; }
</style>
</head>
<body><div class="box"><p>Hello &amp; Hi</p></div></body>
</html>"#;
    let html_path = ws.write_file("pair01.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let box_bb = ppm
        .color_bounding_box([0xee, 0xee, 0xee], 2)
        .expect(".box rule after '>' combinator must apply");
    assert_eq!((box_bb.x, box_bb.y, box_bb.w, box_bb.h), (0, 0, 200, 60));
    ppm.assert_no_color_outside(box_bb, RGB_NAVY, 4);
    ppm.assert_text_glyphs_readable(box_bb, RGB_NAVY, [0xee, 0xee, 0xee], 4);
}

#[test]
fn t3_pair_02_html_and_layout() {
    // (F-HTML, F-LAY): Whitespace normalization collapses runs before line wrapping
    let ws = TempWorkspace::new("t3_pair_02");
    let html = "<!DOCTYPE html><html><head><style>body { margin: 0px; background-color: #ffffff; } #w { width: 220px; background-color: #f4f4f4; } p { color: #111111; font-size: 16px; }</style></head><body><div id=\"w\"><p>One     \n\t\t     Two     \n\t\t     Three</p></div></body></html>";
    let html_path = ws.write_file("pair02.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let box_bb = ppm
        .color_bounding_box([0xf4, 0xf4, 0xf4], 2)
        .expect("#w box missing");
    assert!(
        box_bb.h <= 32,
        "collapsed 'One Two Three' fits on 1 line in 220px (h<=32), got {box_bb:?}"
    );
    ppm.assert_text_glyphs_readable(box_bb, [0x11, 0x11, 0x11], [0xf4, 0xf4, 0xf4], 4);
}

#[test]
fn t3_pair_03_html_and_render() {
    // (F-HTML, F-REN): Decoded HTML entities render compactly with readable glyphs
    let ws = TempWorkspace::new("t3_pair_03");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
p { color: #111111; font-size: 16px; }
</style></head>
<body><p>A &lt;B&gt; &amp; &mdash; C</p></body></html>"#;
    let html_path = ws.write_file("pair03.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let ink = ppm
        .color_bounding_box([0x11, 0x11, 0x11], 4)
        .expect("decoded entity text missing");
    // Decoded is 11 chars (~105px); raw undecoded is 27 chars (~260px).
    assert!(
        ink.w <= 180,
        "decoded 'A <B> & — C' must not render literal entity tokens (width <= 180), got {ink:?}"
    );
    ppm.assert_text_glyphs_readable(ink, [0x11, 0x11, 0x11], RGB_WHITE, 4);
}

#[test]
fn t3_pair_04_html_and_win() {
    // (F-HTML, F-WIN): CLI renders only visible <body> content, zero leakage from <head>/<title>/.h
    let ws = TempWorkspace::new("t3_pair_04");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<title>HiddenPageTitle</title>
<style>
body { margin: 0px; background-color: #ffffff; }
.h { display: none; }
p { color: #000080; font-size: 20px; }
</style>
</head>
<body>
    <p class="h">Hidden</p>
    <p>VisibleOnly</p>
</body>
</html>"#;
    let html_path = ws.write_file("pair04.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let band = RectPx::new(0, 0, 400, 45);
    ppm.assert_text_glyphs_readable(band, RGB_NAVY, RGB_WHITE, 4);
    ppm.assert_no_color_outside(band, RGB_NAVY, 4);
}

#[test]
fn t3_pair_05_css_and_layout() {
    // (F-CSS, F-LAY): 50% width + margin + padding + border + 2em font-size
    let ws = TempWorkspace::new("t3_pair_05");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#outer { width: 400px; padding: 20px; border: 5px solid #222222; background-color: #dddddd; }
#inner { width: 50%; margin: 10px; background-color: #00cc88; font-size: 20px; }
p { font-size: 2em; color: #000000; }
</style></head>
<body><div id="outer"><div id="inner"><p>Text</p></div></div></body></html>"#;
    let html_path = ws.write_file("pair05.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let inner = ppm
        .color_bounding_box([0x00, 0xcc, 0x88], 2)
        .expect("#inner missing");
    assert_eq!(
        inner.x, 35,
        "20(pad) + 5(border) + 10(margin) = 35, got {inner:?}"
    );
    assert_eq!(
        inner.y, 35,
        "20(pad) + 5(border) + 10(margin) = 35, got {inner:?}"
    );
    assert_eq!(inner.w, 200, "50% of 400px must be 200px, got {inner:?}");
    assert!(
        inner.h >= 40,
        "2em of 20px = 40px text height, got {inner:?}"
    );
    ppm.assert_text_glyphs_readable(inner, RGB_BLACK, [0x00, 0xcc, 0x88], 4);
}

#[test]
fn t3_pair_06_css_and_render() {
    // (F-CSS, F-REN): Asymmetric per-side borders + hex fill + text color
    let ws = TempWorkspace::new("t3_pair_06");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#card {
    width: 120px;
    height: 80px;
    background-color: #e8f4fd;
    border-top-width: 4px;
    border-right-width: 2px;
    border-bottom-width: 6px;
    border-left-width: 1px;
    border-color: #2196f3;
}
.txt { color: #e65100; font-size: 20px; }
</style></head>
<body><div id="card"><p class="txt">Hi</p></div></body></html>"#;
    let html_path = ws.write_file("pair06.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let outer = RectPx::new(0, 0, 123, 90);
    ppm.assert_border_ring(
        outer,
        EdgesPx::new(4, 2, 6, 1),
        [0x21, 0x96, 0xf3],
        [0xe8, 0xf4, 0xfd],
        4,
    );
    ppm.assert_text_glyphs_readable(outer, [0xe6, 0x51, 0x00], [0xe8, 0xf4, 0xfd], 4);
}

#[test]
fn t3_pair_07_css_and_win() {
    // (F-CSS, F-WIN): Specificity win via CLI PPM without loser color leaking
    let ws = TempWorkspace::new("t3_pair_07");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#banner { width: 300px; height: 50px; background-color: #e8f5e9; }
div { background-color: #ff0000; }
</style></head>
<body><div id="banner"></div></body></html>"#;
    let html_path = ws.write_file("pair07.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    ppm.assert_region_has_color(RectPx::new(0, 0, 300, 50), [0xe8, 0xf5, 0xe9], 2, 0.98);
    assert_eq!(ppm.count_color_total(RGB_RED, 2), 0);
}

#[test]
fn t3_pair_08_network_and_layout() {
    // (F-NET, F-LAY): file://localhost/... with %20 space produces exact padded layout geometry
    let ws = TempWorkspace::new("t3_pair_08");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#card { width: 300px; padding: 25px; height: 40px; background-color: #4488cc; }
</style></head>
<body><div id="card"></div></body></html>"#;
    let abs = ws.write_file("layout card.html", html);
    let url = format!(
        "file://localhost{}",
        abs.to_string_lossy().replace(' ', "%20")
    );
    let run = run_nova_headless(ws.path(), &[&url], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();

    let card = ppm
        .color_bounding_box([0x44, 0x88, 0xcc], 2)
        .expect("#card from file://localhost/%20 missing");
    assert_eq!(
        (card.w, card.h),
        (350, 90),
        "300+50 width and 40+50 height expected: {card:?}"
    );
}

#[test]
fn t3_pair_09_network_and_render() {
    // (F-NET, F-REN): Relative path load preserves UTF-8 em-dash and renders box + glyph
    let ws = TempWorkspace::new("t3_pair_09");
    let html = "<!DOCTYPE html><html><head><style>body { margin: 0px; background-color: #ffffff; } #box { width: 160px; height: 40px; background-color: #ff9800; } p { color: #000080; font-size: 20px; }</style></head><body><div id=\"box\"></div><p>O \u{2014} O</p></body></html>";
    ws.write_file("fixtures/utf8_render.html", html);

    let run = run_nova_headless(
        ws.path(),
        &["fixtures/utf8_render.html"],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let box_bb = ppm
        .color_bounding_box([0xff, 0x98, 0x00], 2)
        .expect("orange #box missing");
    let below_box = RectPx::new(
        0,
        box_bb.bottom(),
        ppm.width,
        ppm.height.saturating_sub(box_bb.bottom()),
    );

    let ink = ppm
        .color_bounding_box_in(below_box, RGB_NAVY, 4)
        .expect("UTF-8 text missing below #box");
    ppm.assert_text_glyphs_readable(ink, RGB_NAVY, RGB_WHITE, 4);
    let mid = RectPx::new(
        ink.x + (ink.w * 35) / 100,
        ink.y,
        ((ink.w * 30) / 100).max(1),
        ink.h,
    );
    assert!(ppm.count_color_in_rect(mid, RGB_NAVY, 4).0 >= 4);
}

#[test]
fn t3_pair_10_network_and_win() {
    // (F-NET, F-WIN): CLI with file://localhost + %20 spaces renders box and white glyphs
    let ws = TempWorkspace::new("t3_pair_10");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#panel { width: 240px; height: 60px; background-color: #9933cc; color: #ffffff; font-size: 20px; }
</style></head>
<body><div id="panel"><p>Loaded</p></div></body></html>"#;
    let abs = ws.write_file("space page.html", html);
    let url = format!(
        "file://localhost{}",
        abs.to_string_lossy().replace(' ', "%20")
    );
    let run = run_nova_headless(ws.path(), &[&url], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();

    let panel = ppm
        .color_bounding_box([0x99, 0x33, 0xcc], 2)
        .expect("#panel missing");
    assert_eq!((panel.w, panel.h), (240, 60));
    ppm.assert_text_glyphs_readable(panel, RGB_WHITE, [0x99, 0x33, 0xcc], 4);
}

#[test]
fn t3_pair_11_layout_and_render() {
    // (F-LAY, F-REN): Wrapped paragraph stays strictly inside padded + bordered container
    let ws = TempWorkspace::new("t3_pair_11");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#box {
    width: 160px;
    padding: 12px;
    border: 2px solid #333333;
    background-color: #fff3e0;
}
p { color: #111111; font-size: 16px; }
</style></head>
<body>
    <div id="box">
        <p>Long wrapped paragraph that spans multiple lines inside a narrow padded container</p>
    </div>
</body></html>"#;
    let html_path = ws.write_file("pair11.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let border_bb = ppm
        .color_bounding_box([0x33, 0x33, 0x33], 2)
        .expect("#box border missing");
    assert!(
        border_bb.w <= 192,
        "expected bordered box width ~188, got {border_bb:?}"
    );
    assert!(
        border_bb.h >= 70,
        "expected multi-line height >= 70, got {border_bb:?}"
    );
    ppm.assert_no_color_outside(border_bb, [0x11, 0x11, 0x11], 4);
    ppm.assert_text_glyphs_readable(border_bb, [0x11, 0x11, 0x11], [0xff, 0xf3, 0xe0], 4);
}

#[test]
fn t3_pair_12_layout_and_win() {
    // (F-LAY, F-WIN): Tall laid-out page clips cleanly at y=600 and scrolls via NOVA_SCROLL_Y
    let ws = TempWorkspace::new("t3_pair_12");
    let mut blocks = String::new();
    for i in 0..25 {
        blocks.push_str(&format!("<div class=\"blk\">Item {i}</div>\n"));
    }
    let html = format!(
        r#"<!DOCTYPE html>
<html><head><style>
body {{ margin: 0px; background-color: #ffffff; }}
.blk {{ width: 300px; height: 40px; background-color: #eeeeee; }}
#deep {{ width: 300px; height: 50px; background-color: #ee2255; }}
</style></head>
<body>{blocks}<div id="deep"></div></body></html>"#
    );
    let html_path = ws.write_file("pair12.html", &html);

    let un_scrolled = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[("NOVA_SCROLL_Y", "0")],
        HEADLESS_TIMEOUT,
    );
    let ppm0 = un_scrolled.expect_ppm();
    assert_eq!(ppm0.count_color_total([0xee, 0x22, 0x55], 2), 0);

    let scrolled = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[("NOVA_SCROLL_Y", "550")],
        HEADLESS_TIMEOUT,
    );
    let ppm1 = scrolled.expect_ppm();
    assert!(
        ppm1.contains_color_near([0xee, 0x22, 0x55], 2),
        "#deep at y=1000 must appear after NOVA_SCROLL_Y=550"
    );
}

#[test]
fn t3_pair_13_render_and_win() {
    // (F-REN, F-WIN): Negative left margin clips partially off left edge cleanly via CLI
    let ws = TempWorkspace::new("t3_pair_13");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#clip { margin-left: -40px; width: 100px; height: 40px; background-color: #ff00ff; }
</style></head>
<body><div id="clip"></div></body></html>"#;
    let html_path = ws.write_file("pair13.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let visible = RectPx::new(0, 0, 60, 40);
    ppm.assert_region_has_color(visible, RGB_MAGENTA, 0, 1.0);
    ppm.assert_no_color_outside(visible, RGB_MAGENTA, 2);
}

#[test]
fn t3_pair_14_html_and_network() {
    // (F-HTML, F-NET): file:// UTF-8 HTML with entities decodes cleanly into compact readable text
    let ws = TempWorkspace::new("t3_pair_14");
    let html = "<!DOCTYPE html><html><head><style>body { margin: 0px; background-color: #ffffff; } p { color: #111111; font-size: 16px; }</style></head><body><p>Caf\u{00e9} &amp; Nova &mdash; Rust</p></body></html>";
    ws.write_file("utf8_ent.html", html);
    let url = ws.file_url("utf8_ent.html");

    let run = run_nova_headless(ws.path(), &[&url], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();
    let ink = ppm
        .color_bounding_box([0x11, 0x11, 0x11], 4)
        .expect("decoded UTF-8 text missing");
    assert!(
        ink.w <= 240,
        "entities should decode before rendering: {ink:?}"
    );
    ppm.assert_text_glyphs_readable(ink, [0x11, 0x11, 0x11], RGB_WHITE, 4);
}

#[test]
fn t3_pair_15_css_and_network() {
    // (F-CSS, F-NET): Both HTML and external CSS loaded via file:// URLs
    let ws = TempWorkspace::new("t3_pair_15");
    ws.write_file(
        "page.html",
        "<!DOCTYPE html><html><body><div id=\"card\"><p>External</p></div></body></html>",
    );
    ws.write_file(
        "external.css",
        "body { margin: 0px; background-color: #ffffff; } #card { width: 200px; height: 60px; background-color: #22aa88; } p { color: #000080; font-size: 20px; }",
    );
    let html_url = ws.file_url("page.html");
    let css_url = ws.file_url("external.css");

    let run = run_nova_headless(ws.path(), &[&html_url, &css_url], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();
    let card = ppm
        .color_bounding_box([0x22, 0xaa, 0x88], 2)
        .expect("#card from external file:// CSS missing");
    assert_eq!((card.w, card.h), (200, 60));
    ppm.assert_text_glyphs_readable(card, RGB_NAVY, [0x22, 0xaa, 0x88], 4);
}
