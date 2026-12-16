mod common;

use common::{
    repo_root, run_nova_headless, EdgesPx, RectPx, TempWorkspace, HEADLESS_TIMEOUT, RGB_BLACK,
    RGB_BLUE, RGB_GREEN, RGB_LIME, RGB_NAVY, RGB_RED, RGB_WHITE, RGB_YELLOW,
};

// ============================================================================
// Tier 1: Feature Coverage (36 tests — 6 per feature area)
// ============================================================================

// --- F-HTML (6 tests) -------------------------------------------------------

#[test]
fn t1_html_01_document_structure_and_tag_rendering() {
    let ws = TempWorkspace::new("t1_html_01");
    let html = r#"<!DOCTYPE html>
<html>
<head><title>Nova</title></head>
<body>
    <h1>Hi</h1>
    <p>Body</p>
</body>
</html>"#;
    let css = r#"
body { margin: 0px; background-color: #ffffff; }
h1 { background-color: #112233; color: #ffffff; height: 40px; width: 200px; }
p { background-color: #445566; color: #ffffff; height: 30px; width: 200px; }
"#;
    let html_path = ws.write_file("page.html", html);
    let css_path = ws.write_file("style.css", css);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap(), css_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    assert_eq!((ppm.width, ppm.height), (800, 600));

    let h1_box = ppm
        .color_bounding_box([0x11, 0x22, 0x33], 2)
        .expect("h1 box should be rendered");
    let p_box = ppm
        .color_bounding_box([0x44, 0x55, 0x66], 2)
        .expect("p box should be rendered");
    assert!(
        h1_box.y < p_box.y,
        "h1 {h1_box:?} must stack above p {p_box:?}"
    );
    ppm.assert_text_glyphs_readable(h1_box, RGB_WHITE, [0x11, 0x22, 0x33], 4);
    ppm.assert_text_glyphs_readable(p_box, RGB_WHITE, [0x44, 0x55, 0x66], 4);
}

#[test]
fn t1_html_02_attributes_id_class_and_custom_attr() {
    let ws = TempWorkspace::new("t1_html_02");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#main { width: 300px; height: 80px; background-color: #224466; }
.card { padding: 10px; }
.wide { border: 4px solid #ff0000; }
.lead { background-color: #00cc00; color: #000000; height: 30px; }
</style>
</head>
<body>
    <div id="main" class="card wide" data-role="hero">
        <p class="lead">Text</p>
    </div>
</body>
</html>"#;
    let html_path = ws.write_file("attrs.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    // #main border-box: 300 + 2*10 + 2*4 = 328 wide, 80 + 2*10 + 2*4 = 108 tall
    let red_box = ppm
        .color_bounding_box(RGB_RED, 2)
        .expect(".wide red border should be rendered");
    assert!(
        red_box.w >= 320 && red_box.w <= 336,
        "expected #main border-box width ~328, got {red_box:?}"
    );
    ppm.assert_border_ring(red_box, EdgesPx::uniform(4), RGB_RED, [0x22, 0x44, 0x66], 4);

    let lead_box = ppm
        .color_bounding_box([0x00, 0xcc, 0x00], 2)
        .expect(".lead child box should be rendered");
    assert!(
        lead_box.x >= red_box.x + 10 && lead_box.y >= red_box.y + 10,
        ".lead {lead_box:?} must be inset inside #main {red_box:?}"
    );
    ppm.assert_text_glyphs_readable(lead_box, RGB_BLACK, [0x00, 0xcc, 0x00], 4);
}

#[test]
fn t1_html_03_entities_decoded_not_raw() {
    let ws = TempWorkspace::new("t1_html_03");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
p { color: #111111; font-size: 16px; }
</style>
</head>
<body>
    <p>5 &lt; 10 &amp; 10 &gt; 5 &quot;ok&quot; &#39;x&#39; &#8212; &#x2014;</p>
</body>
</html>"#;
    let html_path = ws.write_file("entities.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let ink = ppm
        .color_bounding_box([0x11, 0x11, 0x11], 4)
        .expect("decoded entity text should be rendered");
    // Decoded text is 28 chars (~170-290px wide); raw undecoded text is 60 chars (~560px wide).
    assert!(
        ink.w >= 80 && ink.w <= 360,
        "expected decoded entity string width in [80, 360], got {ink:?}"
    );
    ppm.assert_text_glyphs_readable(RectPx::new(0, 0, 800, 80), [0x11, 0x11, 0x11], RGB_WHITE, 4);
}

#[test]
fn t1_html_04_style_raw_text_with_angle_brackets() {
    let ws = TempWorkspace::new("t1_html_04");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
/* a < b */
div > p { color: red; }
.ok { width: 200px; height: 50px; background-color: #00aa44; }
</style>
</head>
<body>
    <div class="ok"></div>
</body>
</html>"#;
    let html_path = ws.write_file("style_raw.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let ok_box = ppm
        .color_bounding_box([0x00, 0xaa, 0x44], 2)
        .expect(".ok rule after '<' in <style> must still apply");
    assert!(
        ok_box.w >= 195 && ok_box.h >= 45,
        "unexpected .ok size {ok_box:?}"
    );
    // Nothing outside .ok should be non-white (style text must not leak into body).
    ppm.assert_no_color_outside(ok_box, RGB_BLACK, 200);
}

#[test]
fn t1_html_05_whitespace_normalization() {
    let ws = TempWorkspace::new("t1_html_05");
    // 25 spaces + tabs/newlines between two short words: raw = 38 chars (~360px), collapsed = 10 chars (~96px).
    let html = "<!DOCTYPE html><html><head><style>body { margin: 0px; background-color: #ffffff; } p { color: #000000; font-size: 16px; }</style></head><body><p>Alpha     \n\t\t          \n\t     Beta</p></body></html>";
    let html_path = ws.write_file("ws.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let ink = ppm
        .color_bounding_box(RGB_BLACK, 4)
        .expect("normalized text should be rendered");
    assert!(
        ink.w <= 180,
        "whitespace runs should collapse to a single space (ink width <= 180), got {ink:?}"
    );
    ppm.assert_text_glyphs_readable(RectPx::new(0, 0, 300, 60), RGB_BLACK, RGB_WHITE, 4);
}

#[test]
fn t1_html_06_sibling_order_preserved() {
    let ws = TempWorkspace::new("t1_html_06");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#a { width: 100px; height: 30px; background-color: #ff0000; }
#b { width: 100px; height: 30px; background-color: #00ff00; }
#c { width: 100px; height: 30px; background-color: #0000ff; }
</style>
</head>
<body>
    <div><div id="a"></div><p id="b"></p><div id="c"></div></div>
</body>
</html>"#;
    let html_path = ws.write_file("siblings.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let a = ppm.color_bounding_box(RGB_RED, 2).expect("#a missing");
    let b = ppm.color_bounding_box(RGB_LIME, 2).expect("#b missing");
    let c = ppm.color_bounding_box(RGB_BLUE, 2).expect("#c missing");
    assert!(
        a.y + a.h <= b.y && b.y + b.h <= c.y,
        "bad sibling stack order: a={a:?}, b={b:?}, c={c:?}"
    );
}

// --- F-CSS (6 tests) --------------------------------------------------------

#[test]
fn t1_css_01_selectors_universal_type_class_id() {
    let ws = TempWorkspace::new("t1_css_01");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
* { margin: 0px; }
body { background-color: #ffffff; }
p { background-color: #ff0000; color: #ffffff; height: 30px; }
.alert { padding: 10px; }
#box { background-color: #ffff00; width: 200px; }
</style>
</head>
<body>
    <div id="box" class="alert primary"><p>Text</p></div>
</body>
</html>"#;
    let html_path = ws.write_file("selectors.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let box_bb = ppm
        .color_bounding_box(RGB_YELLOW, 2)
        .expect("#box yellow background should render");
    assert_eq!(
        box_bb.x, 0,
        "* {{ margin: 0px; }} should position #box at x=0"
    );
    assert_eq!(
        box_bb.y, 0,
        "* {{ margin: 0px; }} should position #box at y=0"
    );
    assert!(
        box_bb.w >= 216 && box_bb.w <= 224,
        "width:200 + padding:10*2 = 220, got {box_bb:?}"
    );
    let p_bb = ppm
        .color_bounding_box(RGB_RED, 2)
        .expect("<p> red background should render");
    assert!(
        p_bb.x >= 10 && p_bb.y >= 10,
        "<p> should be inset by 10px padding: {p_bb:?}"
    );
}

#[test]
fn t1_css_02_specificity_id_over_class_over_type() {
    let ws = TempWorkspace::new("t1_css_02");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#x { background-color: #0000ff; width: 120px; height: 40px; }
.c { background-color: #00ff00; }
p { background-color: #ff0000; }
</style>
</head>
<body><p id="x" class="c"></p></body>
</html>"#;
    let html_path = ws.write_file("spec.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    ppm.assert_region_has_color(RectPx::new(0, 0, 120, 40), RGB_BLUE, 2, 0.98);
    assert_eq!(ppm.count_color_total(RGB_RED, 2), 0);
    assert_eq!(ppm.count_color_total(RGB_LIME, 2), 0);
}

#[test]
fn t1_css_03_cascade_equal_specificity_later_wins() {
    let ws = TempWorkspace::new("t1_css_03");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
.a { background-color: #ff0000; width: 120px; height: 40px; }
.a { background-color: #000080; }
</style>
</head>
<body><p class="a"></p></body>
</html>"#;
    let html_path = ws.write_file("cascade.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    ppm.assert_region_has_color(RectPx::new(0, 0, 120, 40), RGB_NAVY, 2, 0.98);
    assert_eq!(ppm.count_color_total(RGB_RED, 2), 0);
}

#[test]
fn t1_css_04_inheritance_and_em_resolution() {
    let ws = TempWorkspace::new("t1_css_04");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#p { color: #123456; font-size: 20px; background-color: #ffffff; }
p { font-size: 1.5em; }
#marker { width: 100px; height: 20px; background-color: #00aa00; }
</style>
</head>
<body>
    <div id="p"><p>Child Text</p></div>
    <div id="marker"></div>
</body>
</html>"#;
    let html_path = ws.write_file("inherit_em.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let marker = ppm
        .color_bounding_box([0x00, 0xaa, 0x00], 2)
        .expect("#marker should render");
    // 1.5em of inherited 20px = 30px font-size -> line height >= 30px (typically 36px).
    assert!(
        marker.y >= 30,
        "1.5em against parent 20px must yield >= 30px line height above #marker, got {marker:?}"
    );
    ppm.assert_text_glyphs_readable(
        RectPx::new(0, 0, 400, marker.y),
        [0x12, 0x34, 0x56],
        RGB_WHITE,
        4,
    );
}

#[test]
fn t1_css_05_metadata_tags_hidden_display_none() {
    let ws = TempWorkspace::new("t1_css_05");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<title>Should Never Render</title>
<style>body { margin: 0px; background-color: #ffffff; }</style>
<meta name="description" content="hidden">
<link rel="stylesheet" href="none.css">
</head>
<body></body>
</html>"#;
    let html_path = ws.write_file("metadata_none.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    ppm.assert_uniform_color(RGB_WHITE, 0);
}

#[test]
fn t1_css_06_shorthands_margin_padding_border_and_percent() {
    let ws = TempWorkspace::new("t1_css_06");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#box {
    margin: 10px 20px;
    padding: 5px 10px 15px 20px;
    border: 4px solid #ff0000;
    width: 50%;
    height: 40px;
    background-color: #00ff00;
}
</style>
</head>
<body><div id="box"></div></body>
</html>"#;
    let html_path = ws.write_file("shorthand.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    // 50% of 800 = 400; + padding (20+10) + border (4+4) = 438 width;
    // height 40 + padding (5+15) + border (4+4) = 68 height; origin (20, 10).
    let expected = RectPx::new(20, 10, 438, 68);
    ppm.assert_border_ring(expected, EdgesPx::uniform(4), RGB_RED, RGB_LIME, 2);
    ppm.assert_no_color_outside(expected, RGB_RED, 2);
    ppm.assert_no_color_outside(expected, RGB_LIME, 2);
}

// --- F-NET (6 tests) --------------------------------------------------------

#[test]
fn t1_net_01_file_triple_slash_url() {
    let ws = TempWorkspace::new("t1_net_01");
    let html = r#"<html><head><style>body{margin:0;background-color:#fff;} #b{width:200px;height:100px;background-color:#1234ab;}</style></head><body><div id="b"></div></body></html>"#;
    ws.write_file("page.html", html);
    let url = ws.file_url("page.html");

    let run = run_nova_headless(ws.path(), &[&url], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();
    let bb = ppm
        .color_bounding_box([0x12, 0x34, 0xab], 2)
        .expect("file:/// page should render #1234ab box");
    assert_eq!((bb.w, bb.h), (200, 100));
}

#[test]
fn t1_net_02_file_localhost_url() {
    let ws = TempWorkspace::new("t1_net_02");
    let html = r#"<html><head><style>body{margin:0;background-color:#fff;} #b{width:180px;height:90px;background-color:#ab1234;}</style></head><body><div id="b"></div></body></html>"#;
    let abs = ws.write_file("local.html", html);
    let url = format!("file://localhost{}", abs.display());

    let run = run_nova_headless(ws.path(), &[&url], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();
    let bb = ppm
        .color_bounding_box([0xab, 0x12, 0x34], 2)
        .expect("file://localhost/... page should render #ab1234 box");
    assert_eq!((bb.w, bb.h), (180, 90));
}

#[test]
fn t1_net_03_bare_relative_path() {
    let ws = TempWorkspace::new("t1_net_03");
    let html = r#"<html><head><style>body{margin:0;background-color:#fff;} #b{width:160px;height:80px;background-color:#12ab34;}</style></head><body><div id="b"></div></body></html>"#;
    ws.write_file("sub/nested.html", html);

    let run = run_nova_headless(ws.path(), &["sub/nested.html"], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();
    let bb = ppm
        .color_bounding_box([0x12, 0xab, 0x34], 2)
        .expect("bare relative path sub/nested.html should render");
    assert_eq!((bb.w, bb.h), (160, 80));
}

#[test]
fn t1_net_04_percent_20_encoded_spaces() {
    let ws = TempWorkspace::new("t1_net_04");
    let html = r#"<html><head><style>body{margin:0;background-color:#fff;} #b{width:150px;height:75px;background-color:#8844cc;}</style></head><body><div id="b"></div></body></html>"#;
    ws.write_file("my page test.html", html);
    let url = ws.file_url("my page test.html");
    assert!(url.contains("%20"), "expected %20 in url: {url}");

    let run = run_nova_headless(ws.path(), &[&url], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();
    let bb = ppm
        .color_bounding_box([0x88, 0x44, 0xcc], 2)
        .expect("percent-encoded %20 path should load and render");
    assert_eq!((bb.w, bb.h), (150, 75));
}

#[test]
fn t1_net_05_external_css_file_url_and_path() {
    let ws = TempWorkspace::new("t1_net_05");
    ws.write_file(
        "doc.html",
        "<html><body><div id=\"ext\"></div></body></html>",
    );
    ws.write_file(
        "theme.css",
        "body { margin: 0px; background-color: #ffffff; } #ext { width: 220px; height: 60px; background-color: #336699; }",
    );
    let html_url = ws.file_url("doc.html");
    let css_url = ws.file_url("theme.css");

    let run = run_nova_headless(ws.path(), &[&html_url, &css_url], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();
    let bb = ppm
        .color_bounding_box([0x33, 0x66, 0x99], 2)
        .expect("external CSS loaded via file:// URL should style #ext");
    assert_eq!((bb.w, bb.h), (220, 60));
}

#[test]
fn t1_net_06_dot_relative_and_absolute_paths_match() {
    let ws = TempWorkspace::new("t1_net_06");
    let html = r#"<html><head><style>body{margin:0;background-color:#fff;} #b{width:140px;height:70px;background-color:#cc6622;}</style></head><body><div id="b"></div></body></html>"#;
    let abs = ws.write_file("same.html", html);

    let rel_run = run_nova_headless(ws.path(), &["./same.html"], &[], HEADLESS_TIMEOUT);
    let rel_rgb = rel_run.expect_ppm().rgb.clone();

    let abs_run = run_nova_headless(ws.path(), &[abs.to_str().unwrap()], &[], HEADLESS_TIMEOUT);
    let abs_ppm = abs_run.expect_ppm();
    assert_eq!(
        rel_rgb, abs_ppm.rgb,
        "./same.html and /abs/same.html must render identically"
    );
    assert!(abs_ppm.contains_color_near([0xcc, 0x66, 0x22], 2));
}

// --- F-LAY (6 tests) --------------------------------------------------------

#[test]
fn t1_lay_01_vertical_block_stacking_with_margins() {
    let ws = TempWorkspace::new("t1_lay_01");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
div { width: 200px; height: 40px; margin-bottom: 10px; }
#a { background-color: #ff0000; }
#b { background-color: #00ff00; }
#c { background-color: #0000ff; }
</style>
</head>
<body><div id="a"></div><div id="b"></div><div id="c"></div></body>
</html>"#;
    let html_path = ws.write_file("stack.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let a = ppm.color_bounding_box(RGB_RED, 2).expect("#a missing");
    let b = ppm.color_bounding_box(RGB_LIME, 2).expect("#b missing");
    let c = ppm.color_bounding_box(RGB_BLUE, 2).expect("#c missing");

    assert_eq!((a.x, a.w, a.h), (0, 200, 40));
    assert_eq!((b.x, b.w, b.h), (0, 200, 40));
    assert_eq!((c.x, c.w, c.h), (0, 200, 40));
    assert!(
        b.y >= a.y + 50,
        "expected >=10px margin gap between #a ({a:?}) and #b ({b:?})"
    );
    assert!(
        c.y >= b.y + 50,
        "expected >=10px margin gap between #b ({b:?}) and #c ({c:?})"
    );
}

#[test]
fn t1_lay_02_widths_percent_fixed_and_auto() {
    let ws = TempWorkspace::new("t1_lay_02");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#outer { width: 400px; background-color: #eeeeee; }
#p50 { width: 50%; height: 20px; background-color: #ff0000; }
#fix { width: 200px; height: 20px; background-color: #00ff00; }
#auto { margin-left: 20px; padding: 10px; height: 20px; background-color: #0000ff; }
</style>
</head>
<body>
    <div id="outer">
        <div id="p50"></div>
        <div id="fix"></div>
        <div id="auto"></div>
    </div>
</body>
</html>"#;
    let html_path = ws.write_file("widths.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let p50 = ppm.color_bounding_box(RGB_RED, 2).expect("#p50 missing");
    let fix = ppm.color_bounding_box(RGB_LIME, 2).expect("#fix missing");
    let auto_box = ppm.color_bounding_box(RGB_BLUE, 2).expect("#auto missing");

    assert_eq!(p50.w, 200, "50% of 400px must be 200px, got {p50:?}");
    assert_eq!(fix.w, 200, "200px fixed width must be 200px, got {fix:?}");
    assert_eq!(
        auto_box.x, 20,
        "#auto margin-left 20px must shift x to 20, got {auto_box:?}"
    );
    assert_eq!(
        auto_box.w, 380,
        "auto content (400-20-20=360) + padding (20) = 380 border-box, got {auto_box:?}"
    );
}

#[test]
fn t1_lay_03_nested_padding_border_margin_no_double_count() {
    let ws = TempWorkspace::new("t1_lay_03");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#parent { width: 500px; padding: 15px; border: 5px solid #222222; background-color: #dddddd; }
#child { margin: 10px; padding: 8px; border: 2px solid #ff0000; height: 30px; background-color: #00cc00; }
</style>
</head>
<body>
    <div id="parent"><div id="child"></div></div>
</body>
</html>"#;
    let html_path = ws.write_file("nested_box.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let parent_border = ppm
        .color_bounding_box([0x22, 0x22, 0x22], 2)
        .expect("#parent border missing");
    let child_border = ppm
        .color_bounding_box(RGB_RED, 2)
        .expect("#child border missing");

    // #parent border-box: w = 500 + 30 + 10 = 540, h = 15 + 5 + (10 + 50 + 10) + 15 + 5 = 110.
    assert_eq!(
        parent_border.w, 540,
        "parent border-box width should be 540: {parent_border:?}"
    );
    assert!(
        (parent_border.h as i32 - 110).abs() <= 2,
        "parent height must not double-count padding+border (expected ~110, got {})",
        parent_border.h
    );

    // #child border-box starts at (15+5+10, 15+5+10) = (30, 30), height = 30 + 16 + 4 = 50.
    assert_eq!(
        child_border.x, 30,
        "child margin-left must offset child to x=30: {child_border:?}"
    );
    assert_eq!(
        child_border.y, 30,
        "child margin-top must offset child to y=30: {child_border:?}"
    );
    assert_eq!(
        child_border.h, 50,
        "child border-box height should be 50: {child_border:?}"
    );
}

#[test]
fn t1_lay_04_text_word_wrapping_in_narrow_container() {
    let ws = TempWorkspace::new("t1_lay_04");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#box { width: 120px; background-color: #f0f0f0; padding: 5px; border: 2px solid #333333; }
p { color: #000000; font-size: 16px; }
</style>
</head>
<body>
    <div id="box">
        <p>First second third fourth fifth sixth seventh eighth ninth tenth eleventh twelfth</p>
    </div>
</body>
</html>"#;
    let html_path = ws.write_file("wrap.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let box_bb = ppm
        .color_bounding_box([0x33, 0x33, 0x33], 2)
        .expect("#box border missing");
    assert!(
        box_bb.w <= 140,
        "expected #box width <= 140, got {box_bb:?}"
    );
    assert!(
        box_bb.h >= 60,
        "wrapped paragraph inside 120px box must grow vertically (>=60px), got {box_bb:?}"
    );
    ppm.assert_no_color_outside(box_bb, RGB_BLACK, 4);
    ppm.assert_text_glyphs_readable(box_bb, RGB_BLACK, [0xf0, 0xf0, 0xf0], 4);
}

#[test]
fn t1_lay_05_anonymous_block_for_mixed_inline_and_block() {
    let ws = TempWorkspace::new("t1_lay_05");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; color: #111111; font-size: 16px; }
#blk { background-color: #ffff00; color: #000000; height: 30px; }
</style>
</head>
<body>
    <div>Loose text before<p id="blk">Block</p>Loose text after</div>
</body>
</html>"#;
    let html_path = ws.write_file("anon.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let blk = ppm
        .color_bounding_box(RGB_YELLOW, 2)
        .expect("#blk yellow box missing");
    assert!(
        blk.y >= 12,
        "#blk should sit below 'Loose text before': {blk:?}"
    );

    let top_band = RectPx::new(0, 0, 800, blk.y);
    let bottom_band = RectPx::new(0, blk.bottom(), 800, 600 - blk.bottom());
    ppm.assert_text_glyphs_readable(top_band, [0x11, 0x11, 0x11], RGB_WHITE, 4);
    ppm.assert_text_glyphs_readable(bottom_band, [0x11, 0x11, 0x11], RGB_WHITE, 4);
}

#[test]
fn t1_lay_06_display_none_takes_zero_space() {
    let ws = TempWorkspace::new("t1_lay_06");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<title>Hidden Title</title>
<style>
body { margin: 0px; background-color: #ffffff; }
.gone { display: none; height: 200px; background-color: #ff00ff; }
.vis { width: 200px; height: 40px; background-color: #00aa00; }
</style>
</head>
<body>
    <div class="gone">X</div>
    <div class="vis"></div>
</body>
</html>"#;
    let html_path = ws.write_file("disp_none.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    assert_eq!(ppm.count_color_total([0xff, 0x00, 0xff], 4), 0);
    let vis = ppm
        .color_bounding_box([0x00, 0xaa, 0x00], 2)
        .expect(".vis box missing");
    assert_eq!(
        vis.y, 0,
        ".vis should start at y=0 (not pushed by .gone or <title>): {vis:?}"
    );
}

// --- F-REN (6 tests) --------------------------------------------------------

#[test]
fn t1_ren_01_solid_rect_fills_and_positions() {
    let ws = TempWorkspace::new("t1_ren_01");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#a { width: 100px; height: 50px; background-color: #ff0000; }
#b { width: 100px; height: 50px; background-color: #0000ff; }
</style>
</head>
<body><div id="a"></div><div id="b"></div></body>
</html>"#;
    let html_path = ws.write_file("rects.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    ppm.assert_region_has_color(RectPx::new(0, 0, 100, 50), RGB_RED, 0, 1.0);
    ppm.assert_region_has_color(RectPx::new(0, 50, 100, 50), RGB_BLUE, 0, 1.0);
    ppm.assert_no_color_outside(RectPx::new(0, 0, 100, 50), RGB_RED, 2);
    ppm.assert_no_color_outside(RectPx::new(0, 50, 100, 50), RGB_BLUE, 2);
}

#[test]
fn t1_ren_02_per_side_asymmetric_border_widths() {
    let ws = TempWorkspace::new("t1_ren_02");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#card {
    width: 100px;
    height: 60px;
    background-color: #ffffff;
    border-top-width: 4px;
    border-right-width: 2px;
    border-bottom-width: 6px;
    border-left-width: 8px;
    border-color: #008000;
}
</style>
</head>
<body><div id="card"></div></body>
</html>"#;
    let html_path = ws.write_file("borders.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let outer = RectPx::new(0, 0, 110, 70);
    ppm.assert_border_ring(outer, EdgesPx::new(4, 2, 6, 8), RGB_GREEN, RGB_WHITE, 2);
    ppm.assert_no_color_outside(outer, RGB_GREEN, 2);
}

#[test]
fn t1_ren_03_readable_bitmap_glyphs_not_solid_rects() {
    let ws = TempWorkspace::new("t1_ren_03");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
p { color: #000080; background-color: #ffffff; font-size: 20px; }
</style>
</head>
<body><p>NOVA ENGINE</p></body>
</html>"#;
    let html_path = ws.write_file("glyphs.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    ppm.assert_text_glyphs_readable(RectPx::new(0, 0, 500, 60), RGB_NAVY, RGB_WHITE, 4);
}

#[test]
fn t1_ren_04_utf8_em_dash_glyph_fallback() {
    let ws = TempWorkspace::new("t1_ren_04");
    let html = "<!DOCTYPE html><html><head><style>body { margin: 0px; background-color: #ffffff; } p { color: #000080; font-size: 20px; }</style></head><body><p>O \u{2014} O</p></body></html>";
    let html_path = ws.write_file("utf8_dash.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let ink = ppm
        .color_bounding_box(RGB_NAVY, 4)
        .expect("O — O text should render");
    ppm.assert_text_glyphs_readable(ink, RGB_NAVY, RGB_WHITE, 4);

    // Middle [35%..65%] of "O — O" must contain ink from the '—' glyph/fallback.
    let mid_x = ink.x + (ink.w * 35) / 100;
    let mid_w = (ink.w * 30) / 100;
    let mid_rect = RectPx::new(mid_x, ink.y, mid_w.max(1), ink.h);
    let (mid_ink, _) = ppm.count_color_in_rect(mid_rect, RGB_NAVY, 4);
    assert!(
        mid_ink >= 4,
        "expected visible glyph/fallback pixels for UTF-8 em-dash in center {mid_rect:?} of {ink:?}, got {mid_ink}"
    );
}

#[test]
fn t1_ren_05_painters_order_child_over_parent() {
    let ws = TempWorkspace::new("t1_ren_05");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#outer { width: 120px; height: 120px; padding: 20px; background-color: #ff0000; }
#inner { width: 80px; height: 80px; background-color: #0000ff; }
</style>
</head>
<body><div id="outer"><div id="inner"></div></div></body>
</html>"#;
    let html_path = ws.write_file("painters.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    // Parent outer edge strip is red; child inner square (20..100, 20..100) is blue.
    ppm.assert_region_has_color(RectPx::new(0, 0, 160, 20), RGB_RED, 0, 1.0);
    ppm.assert_region_has_color(RectPx::new(20, 20, 80, 80), RGB_BLUE, 0, 1.0);
}

#[test]
fn t1_ren_06_multiline_text_rendering_within_box() {
    let ws = TempWorkspace::new("t1_ren_06");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
#wrap { width: 140px; background-color: #ffffff; }
p { color: #222222; font-size: 16px; }
</style>
</head>
<body>
    <div id="wrap"><p>Alpha Beta Gamma Delta Epsilon Zeta Eta Theta</p></div>
</body>
</html>"#;
    let html_path = ws.write_file("multiline.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let ink_rgb = [0x22, 0x22, 0x22];
    ppm.assert_no_color_outside(RectPx::new(0, 0, 165, 600), ink_rgb, 4);
    let ink = ppm
        .color_bounding_box(ink_rgb, 4)
        .expect("multiline text ink missing");
    assert!(
        ink.h >= 36,
        "expected wrapped multi-line glyph span (height >= 36px), got {ink:?}"
    );
    ppm.assert_text_glyphs_readable(ink, ink_rgb, RGB_WHITE, 4);
}

// --- F-WIN (6 tests) --------------------------------------------------------

#[test]
fn t1_win_01_cli_local_file_headless_ppm() {
    let ws = TempWorkspace::new("t1_win_01");
    let html = r#"<html><head><style>body{margin:0;background-color:#fff;} #box{width:120px;height:60px;background-color:#ff5500;}</style></head><body><div id="box"></div></body></html>"#;
    let html_path = ws.write_file("index.html", html);

    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    assert_eq!((ppm.width, ppm.height), (800, 600));
    assert!(ppm.contains_color_near([0xff, 0x55, 0x00], 2));
}

#[test]
fn t1_win_02_cli_file_url_matches_local_path() {
    let ws = TempWorkspace::new("t1_win_02");
    let html = r#"<html><head><style>body{margin:0;background-color:#fff;} h1{color:#000080;} #b{width:180px;height:50px;background-color:#e8f4fd;}</style></head><body><h1>Nova</h1><div id="b"></div></body></html>"#;
    let abs = ws.write_file("compare.html", html);
    let url = ws.file_url("compare.html");

    let local_run = run_nova_headless(ws.path(), &[abs.to_str().unwrap()], &[], HEADLESS_TIMEOUT);
    let local_rgb = local_run.expect_ppm().rgb.clone();

    let url_run = run_nova_headless(ws.path(), &[&url], &[], HEADLESS_TIMEOUT);
    let url_ppm = url_run.expect_ppm();
    assert_eq!(
        local_rgb, url_ppm.rgb,
        "file:// URL render must match local path render"
    );
}

#[test]
fn t1_win_03_cli_renders_test_page_html() {
    let ws = TempWorkspace::new("t1_win_03");
    let test_page = repo_root().join("tests").join("test_page.html");
    assert!(
        test_page.exists(),
        "canonical fixture missing: {}",
        test_page.display()
    );

    let run = run_nova_headless(
        ws.path(),
        &[test_page.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    assert_eq!((ppm.width, ppm.height), (800, 600));
    assert!(
        ppm.contains_color_near(RGB_YELLOW, 2),
        "missing .highlight yellow"
    );
    assert!(
        ppm.contains_color_near([0xe8, 0xf4, 0xfd], 2),
        "missing #info-box fill"
    );
    assert!(
        ppm.contains_color_near([0x21, 0x96, 0xf3], 2),
        "missing #info-box border"
    );
    assert!(ppm.contains_color_near(RGB_NAVY, 2), "missing h1 navy ink");
}

#[test]
fn t1_win_04_cli_no_args_default_demo_page() {
    let ws = TempWorkspace::new("t1_win_04");
    let run = run_nova_headless(ws.path(), &[], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();
    assert!(
        run.ppm_path.ends_with("nova_output.ppm"),
        "no-arg run must produce nova_output.ppm, got {}",
        run.ppm_path.display()
    );
    assert_eq!((ppm.width, ppm.height), (800, 600));
    assert!(
        ppm.contains_color_near(RGB_NAVY, 2),
        "default demo page should render navy h1"
    );
    assert!(
        ppm.contains_color_near([0xf0, 0xf0, 0xf0], 2),
        "default demo page should render #info"
    );
}

#[test]
fn t1_win_05_viewport_resize_via_nova_viewport() {
    let ws = TempWorkspace::new("t1_win_05");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; }
p { color: #111111; font-size: 16px; }
</style>
</head>
<body><p>Alpha Beta Gamma Delta Epsilon Zeta Eta Theta Iota Kappa Lambda Mu</p></body>
</html>"#;
    let html_path = ws.write_file("resize.html", html);

    let wide = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[("NOVA_VIEWPORT", "800x600")],
        HEADLESS_TIMEOUT,
    );
    let wide_ppm = wide.expect_ppm();
    assert_eq!((wide_ppm.width, wide_ppm.height), (800, 600));
    let wide_ink = wide_ppm
        .color_bounding_box([0x11, 0x11, 0x11], 4)
        .expect("800x600 text missing");

    let narrow = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[("NOVA_VIEWPORT", "240x360")],
        HEADLESS_TIMEOUT,
    );
    let narrow_ppm = narrow.expect_ppm();
    assert_eq!((narrow_ppm.width, narrow_ppm.height), (240, 360));
    let narrow_ink = narrow_ppm
        .color_bounding_box([0x11, 0x11, 0x11], 4)
        .expect("240x360 text missing");

    assert!(
        narrow_ink.h > wide_ink.h,
        "narrower 240px viewport must wrap text taller than 800px: narrow={narrow_ink:?}, wide={wide_ink:?}"
    );
}

#[test]
fn t1_win_06_vertical_scroll_via_nova_scroll_y() {
    let ws = TempWorkspace::new("t1_win_06");
    let mut rows = String::new();
    for i in 0..24 {
        rows.push_str(&format!("<div class=\"row\">Row {i}</div>\n"));
    }
    let html = format!(
        r#"<!DOCTYPE html>
<html>
<head>
<style>
body {{ margin: 0px; background-color: #ffffff; }}
.row {{ height: 40px; width: 300px; background-color: #eeeeee; }}
#target {{ height: 60px; width: 300px; background-color: #00cc66; }}
</style>
</head>
<body>
{rows}
<div id="target"></div>
</body>
</html>"#
    );
    let html_path = ws.write_file("scroll.html", &html);

    let top_run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[("NOVA_SCROLL_Y", "0")],
        HEADLESS_TIMEOUT,
    );
    let top_ppm = top_run.expect_ppm();
    assert_eq!(
        top_ppm.count_color_total([0x00, 0xcc, 0x66], 2),
        0,
        "#target at y=960 must not appear when scroll_y=0"
    );

    let scrolled_run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[("NOVA_SCROLL_Y", "450")],
        HEADLESS_TIMEOUT,
    );
    let scrolled_ppm = scrolled_run.expect_ppm();
    let target = scrolled_ppm
        .color_bounding_box([0x00, 0xcc, 0x66], 2)
        .expect("#target must enter viewport when NOVA_SCROLL_Y=450");
    assert!(
        target.w >= 290 && target.h >= 50,
        "unexpected scrolled target bbox {target:?}"
    );
}
