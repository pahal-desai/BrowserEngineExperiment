mod common;

use common::{
    run_nova_headless, RectPx, TempWorkspace, HEADLESS_TIMEOUT, RGB_BLACK, RGB_BLUE, RGB_GREEN,
    RGB_LIME, RGB_NAVY, RGB_RED, RGB_WHITE,
};

// ============================================================================
// Tier 2: Boundary & Corner Cases (36 tests — 6 per feature area)
// ============================================================================

// --- F-HTML (6 tests) -------------------------------------------------------

#[test]
fn t2_html_01_empty_and_whitespace_only_html() {
    for (label, content) in [("empty", ""), ("ws", "   \n\t\r\n   ")] {
        let ws = TempWorkspace::new(&format!("t2_html_01_{label}"));
        let html_path = ws.write_file("input.html", content);
        let run = run_nova_headless(
            ws.path(),
            &[html_path.to_str().unwrap()],
            &[],
            HEADLESS_TIMEOUT,
        );
        let ppm = run.expect_ppm();
        assert_eq!((ppm.width, ppm.height), (800, 600));
        ppm.assert_uniform_color(RGB_WHITE, 0);
    }
}

#[test]
fn t2_html_02_unclosed_tags_and_truncated_end_tag_at_eof() {
    let ws = TempWorkspace::new("t2_html_02");
    let html = r#"<html><head><style>
body { margin: 0px; background-color: #ffffff; }
.box { width: 120px; height: 40px; background-color: #3399ff; }
</style></head><body><div class="box"><p>Unclosed<span>Nested</div"#;
    let html_path = ws.write_file("unclosed.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let bb = ppm
        .color_bounding_box([0x33, 0x99, 0xff], 2)
        .expect(".box should render despite unclosed tags and truncated EOF end tag");
    assert_eq!((bb.w, bb.h), (120, 40));
}

#[test]
fn t2_html_03_unmatched_closing_tags_and_unclosed_comment() {
    let ws = TempWorkspace::new("t2_html_03");
    let html = r#"<html><head><style>
body { margin: 0px; background-color: #ffffff; }
p { color: #000080; font-size: 20px; }
</style></head><body><p>Start</p></div></span><!-- unclosed comment should stay hidden"#;
    let html_path = ws.write_file("unmatched.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    ppm.assert_text_glyphs_readable(RectPx::new(0, 0, 200, 60), RGB_NAVY, RGB_WHITE, 4);
    // Unclosed comment must not render anything outside the <p>Start</p> band.
    ppm.assert_no_color_outside(RectPx::new(0, 0, 200, 60), RGB_NAVY, 4);
}

#[test]
fn t2_html_04_attribute_quoting_and_case_insensitivity() {
    let ws = TempWorkspace::new("t2_html_04");
    let html = r#"<HTML><HEAD><STYLE>
body { margin: 0px; background-color: #ffffff; }
#unquoted { width: 140px; height: 40px; }
.single { background-color: #aa2288; }
</STYLE></HEAD><BODY><DIV ID=unquoted data-empty="" class='single' data-flag>Text</DIV></BODY></HTML>"#;
    let html_path = ws.write_file("attrs_edge.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let bb = ppm
        .color_bounding_box([0xaa, 0x22, 0x88], 2)
        .expect("uppercase tag + unquoted id + single-quoted class must style #unquoted");
    assert_eq!((bb.w, bb.h), (140, 40));
}

#[test]
fn t2_html_05_malformed_and_unknown_entities() {
    let ws = TempWorkspace::new("t2_html_05");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
p { color: #111111; font-size: 16px; }
</style></head>
<body><p>&unknown; &amp &; &#99999999; &#xZZZ; &lt;ok&gt;</p></body></html>"#;
    let html_path = ws.write_file("bad_entities.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    ppm.assert_text_glyphs_readable(RectPx::new(0, 0, 750, 80), [0x11, 0x11, 0x11], RGB_WHITE, 4);
}

#[test]
fn t2_html_06_deep_nesting_500_levels_and_100kb_html() {
    let ws = TempWorkspace::new("t2_html_06");
    let mut html = String::with_capacity(120_000);
    html.push_str(
        "<html><head><style>body { margin: 0px; background-color: #ffffff; } #leaf { width: 80px; height: 30px; background-color: #ff6600; }</style></head><body>",
    );
    for _ in 0..500 {
        html.push_str("<div>");
    }
    html.push_str("<div id=\"leaf\"></div>");
    for _ in 0..500 {
        html.push_str("</div>");
    }
    html.push_str("<p>");
    for _ in 0..20_000 {
        html.push_str("word ");
    }
    html.push_str("</p></body></html>");

    let html_path = ws.write_file("deep_100kb.html", &html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let leaf = ppm
        .color_bounding_box([0xff, 0x66, 0x00], 2)
        .expect("500-level deep #leaf must render in linear time without stack overflow");
    assert_eq!((leaf.w, leaf.h), (80, 30));
}

// --- F-CSS (6 tests) --------------------------------------------------------

#[test]
fn t2_css_01_empty_and_unclosed_css_comment() {
    for (label, css) in [
        ("empty", ""),
        (
            "unclosed",
            "/* unclosed comment p { background-color: #ff0000; }",
        ),
    ] {
        let ws = TempWorkspace::new(&format!("t2_css_01_{label}"));
        let html_path = ws.write_file("page.html", "<html><body><p>Hello</p></body></html>");
        let css_path = ws.write_file("style.css", css);
        let run = run_nova_headless(
            ws.path(),
            &[html_path.to_str().unwrap(), css_path.to_str().unwrap()],
            &[],
            HEADLESS_TIMEOUT,
        );
        let ppm = run.expect_ppm();
        assert_eq!(ppm.count_color_total(RGB_RED, 4), 0);
    }
}

#[test]
fn t2_css_02_combinators_do_not_infinite_loop_and_recover() {
    let ws = TempWorkspace::new("t2_css_02");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
div > p { color: #ff0000; }
div + span { color: #0000ff; }
.valid { width: 150px; height: 50px; background-color: #00aa44; }
</style></head>
<body><div class="valid"></div></body></html>"#;
    let html_path = ws.write_file("combinators.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let bb = ppm
        .color_bounding_box([0x00, 0xaa, 0x44], 2)
        .expect(".valid rule after '>' and '+' combinators must apply without hanging");
    assert_eq!((bb.w, bb.h), (150, 50));
}

#[test]
fn t2_css_03_malformed_rules_and_invalid_values_recover() {
    let ws = TempWorkspace::new("t2_css_03");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
{ color: red; }
.bad { color; : blue; width: -10px; height: abc; background-color: #12; }
.good { width: 120px; height: 40px; background-color: #800080; }
</style></head>
<body><div class="bad"></div><div class="good"></div></body></html>"#;
    let html_path = ws.write_file("malformed_css.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let bb = ppm
        .color_bounding_box([0x80, 0x00, 0x80], 2)
        .expect(".good rule after malformed CSS must still apply");
    assert_eq!((bb.w, bb.h), (120, 40));
}

#[test]
fn t2_css_04_zero_dimensions_and_zero_font_size() {
    let ws = TempWorkspace::new("t2_css_04");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
.z { width: 0px; height: 0px; margin: 0px; padding: 0px; border-width: 0px; font-size: 0px; background-color: #ff0000; }
.after { width: 100px; height: 30px; background-color: #008000; }
</style></head>
<body><div class="z">Zero</div><div class="after"></div></body></html>"#;
    let html_path = ws.write_file("zeros.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    assert_eq!(ppm.count_color_total(RGB_RED, 2), 0);
    let after = ppm
        .color_bounding_box(RGB_GREEN, 2)
        .expect(".after box should render");
    assert_eq!((after.x, after.y, after.w, after.h), (0, 0, 100, 30));
}

#[test]
fn t2_css_05_explicit_child_color_black_not_clobbered_by_parent() {
    let ws = TempWorkspace::new("t2_css_05");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#parent { color: #ff0000; background-color: #ffffff; }
#child { color: #000000; background-color: #ffffff; font-size: 20px; }
</style></head>
<body><div id="parent"><p id="child">BlackText</p></div></body></html>"#;
    let html_path = ws.write_file("black_override.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    assert_eq!(
        ppm.count_color_total(RGB_RED, 4),
        0,
        "explicit child color: #000000 must not be clobbered by parent's red"
    );
    ppm.assert_text_glyphs_readable(RectPx::new(0, 0, 400, 60), RGB_BLACK, RGB_WHITE, 4);
}

#[test]
fn t2_css_06_three_digit_hex_uppercase_and_rem_units() {
    let ws = TempWorkspace::new("t2_css_06");
    let html = r#"<!DOCTYPE html>
<html><head><style>
BODY { MARGIN: 0px; BACKGROUND-COLOR: #FFF; }
.box { WIDTH: 100px; HEIGHT: 40px; BACKGROUND-COLOR: #000; }
P { FONT-SIZE: 2rem; COLOR: RED; }
</style></head>
<body><div class="box"></div><p>REM</p></body></html>"#;
    let html_path = ws.write_file("hex_rem.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let box_bb = ppm
        .color_bounding_box(RGB_BLACK, 2)
        .expect("#000 box should render");
    assert_eq!((box_bb.x, box_bb.y, box_bb.w, box_bb.h), (0, 0, 100, 40));

    let rem_ink = ppm
        .color_bounding_box(RGB_RED, 4)
        .expect("2rem RED text should render");
    assert!(
        rem_ink.y >= 40,
        "REM text should appear below .box: {rem_ink:?}"
    );
    assert!(
        rem_ink.h >= 16,
        "2rem (32px) font-size should produce tall glyph bbox (>=16px), got {rem_ink:?}"
    );
    ppm.assert_text_glyphs_readable(RectPx::new(0, 40, 300, 100), RGB_RED, RGB_WHITE, 4);
}

// --- F-NET (6 tests) --------------------------------------------------------

#[test]
fn t2_net_01_empty_and_whitespace_url_error() {
    for (label, arg) in [("empty", ""), ("spaces", "   ")] {
        let ws = TempWorkspace::new(&format!("t2_net_01_{label}"));
        let run = run_nova_headless(ws.path(), &[arg], &[], HEADLESS_TIMEOUT);
        assert!(!run.timed_out, "empty/whitespace URL timed out");
        assert!(
            !run.success,
            "expected non-zero exit for '{arg}', got {:?}",
            run.status_code
        );
        assert!(
            !run.stderr.trim().is_empty(),
            "expected diagnostic on stderr for '{arg}'"
        );
        assert!(
            !run.ppm_exists,
            "output.ppm must not be created on invalid URL"
        );
    }
}

#[test]
fn t2_net_02_missing_file_url_error() {
    let ws = TempWorkspace::new("t2_net_02");
    let run = run_nova_headless(
        ws.path(),
        &["file:///definitely_missing_nova_test_98765.html"],
        &[],
        HEADLESS_TIMEOUT,
    );
    assert!(!run.timed_out);
    assert!(!run.success, "missing file:// URL must exit non-zero");
    assert!(!run.stderr.trim().is_empty());
    assert!(!run.ppm_exists);
}

#[test]
fn t2_net_03_unsupported_http_and_ftp_schemes() {
    for (label, url) in [
        ("http", "http://example.com"),
        ("ftp", "ftp://example.com/file.html"),
    ] {
        let ws = TempWorkspace::new(&format!("t2_net_03_{label}"));
        let run = run_nova_headless(ws.path(), &[url], &[], HEADLESS_TIMEOUT);
        assert!(
            !run.timed_out,
            "{url} must fail immediately without network hang"
        );
        assert!(!run.success, "{url} must exit non-zero");
        assert!(
            !run.stderr.trim().is_empty(),
            "expected unsupported scheme error on stderr for {url}"
        );
        assert!(!run.ppm_exists);
    }
}

#[test]
fn t2_net_04_directory_path_as_file_url_error() {
    let ws = TempWorkspace::new("t2_net_04");
    let dir_url = format!("file://{}", ws.path().display());
    let run = run_nova_headless(ws.path(), &[&dir_url], &[], HEADLESS_TIMEOUT);
    assert!(!run.timed_out);
    assert!(
        !run.success,
        "loading a directory via file:// must fail cleanly"
    );
    assert!(
        !run.stderr.contains("panicked at"),
        "must not panic: {}",
        run.stderr
    );
    assert!(!run.ppm_exists);
}

#[test]
fn t2_net_05_zero_byte_html_file_url() {
    let ws = TempWorkspace::new("t2_net_05");
    ws.write_bytes("empty.html", b"");
    let url = ws.file_url("empty.html");
    let run = run_nova_headless(ws.path(), &[&url], &[], HEADLESS_TIMEOUT);
    let ppm = run.expect_ppm();
    assert_eq!((ppm.width, ppm.height), (800, 600));
    ppm.assert_uniform_color(RGB_WHITE, 0);
}

#[test]
fn t2_net_06_invalid_utf8_bytes_file_url() {
    let ws = TempWorkspace::new("t2_net_06");
    ws.write_bytes(
        "raw.html",
        &[
            0xFF, 0xFE, 0x00, b'<', b'p', b'>', b'x', b'<', b'/', b'p', b'>',
        ],
    );
    let url = ws.file_url("raw.html");
    let run = run_nova_headless(ws.path(), &[&url], &[], HEADLESS_TIMEOUT);
    assert!(!run.timed_out, "invalid UTF-8 file:// load must not hang");
    assert!(
        !run.stderr.contains("panicked at"),
        "invalid UTF-8 bytes must not panic: {}",
        run.stderr
    );
    if run.success {
        let _ = run.expect_ppm();
    }
}

// --- F-LAY (6 tests) --------------------------------------------------------

#[test]
fn t2_lay_01_tiny_viewport_1x1_and_0x0_no_panic_or_negative_width() {
    let ws = TempWorkspace::new("t2_lay_01");
    let html = r#"<html><head><style>body{margin:0;background-color:#fff;} div{margin:50px;padding:20px;background-color:#ff0000;}</style></head><body><div>X</div></body></html>"#;
    let html_path = ws.write_file("tiny.html", html);

    for vp in ["1x1", "0x0"] {
        let run = run_nova_headless(
            ws.path(),
            &[html_path.to_str().unwrap()],
            &[("NOVA_VIEWPORT", vp)],
            HEADLESS_TIMEOUT,
        );
        let ppm = run.expect_ppm();
        assert!(ppm.width >= 1 && ppm.height >= 1);
    }
}

#[test]
fn t2_lay_02_wide_box_exceeding_viewport_does_not_overlap_sibling() {
    let ws = TempWorkspace::new("t2_lay_02");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#wide { width: 1200px; height: 40px; background-color: #ff0000; }
#below { width: 200px; height: 40px; background-color: #0000ff; }
</style></head>
<body><div id="wide"></div><div id="below"></div></body></html>"#;
    let html_path = ws.write_file("wide.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    ppm.assert_region_has_color(RectPx::new(0, 0, 800, 40), RGB_RED, 0, 1.0);
    ppm.assert_region_has_color(RectPx::new(0, 40, 200, 40), RGB_BLUE, 0, 1.0);
}

#[test]
fn t2_lay_03_empty_box_auto_height_not_double_counted() {
    let ws = TempWorkspace::new("t2_lay_03");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#empty { width: 100px; padding: 12px; border: 3px solid #ff0000; background-color: #00ff00; }
</style></head>
<body><div id="empty"></div></body></html>"#;
    let html_path = ws.write_file("empty_box.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    // Content height = 0; border-box height = 12*2 + 3*2 = 30 (NOT 60 from double-counting).
    let bb = ppm
        .color_bounding_box(RGB_RED, 2)
        .expect("#empty border missing");
    assert_eq!(
        bb,
        RectPx::new(0, 0, 130, 30),
        "empty padded/bordered box must be 130x30"
    );
    ppm.assert_no_color_outside(bb, RGB_RED, 2);
    ppm.assert_no_color_outside(bb, RGB_LIME, 2);
}

#[test]
fn t2_lay_04_unbreakable_long_word_in_narrow_container() {
    let ws = TempWorkspace::new("t2_lay_04");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#narrow { width: 100px; background-color: #eeeeee; }
p { color: #000080; font-size: 16px; }
</style></head>
<body><div id="narrow"><p>Supercalifragilisticexpialidociousword</p></div></body></html>"#;
    let html_path = ws.write_file("long_word.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let ink = ppm
        .color_bounding_box_in(RectPx::new(0, 0, 800, 120), RGB_NAVY, 4)
        .expect("long word text should render in navy");
    ppm.assert_text_glyphs_readable(ink, RGB_NAVY, [0xee, 0xee, 0xee], 20);
}

#[test]
fn t2_lay_05_percentage_width_over_100_percent() {
    let ws = TempWorkspace::new("t2_lay_05");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#parent { width: 200px; background-color: #dddddd; }
#child { width: 150%; height: 30px; background-color: #ff8800; }
</style></head>
<body><div id="parent"><div id="child"></div></div></body></html>"#;
    let html_path = ws.write_file("over_100.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let child = ppm
        .color_bounding_box([0xff, 0x88, 0x00], 2)
        .expect("150% child missing");
    assert_eq!((child.w, child.h), (300, 30), "150% of 200px must be 300px");
}

#[test]
fn t2_lay_06_whitespace_only_and_comment_only_no_phantom_height() {
    let ws = TempWorkspace::new("t2_lay_06");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#marker { width: 100px; height: 30px; background-color: #00aa00; }
</style></head>
<body><div>   </div><!-- comment only --><div id="marker"></div></body></html>"#;
    let html_path = ws.write_file("phantom.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let marker = ppm
        .color_bounding_box([0x00, 0xaa, 0x00], 2)
        .expect("#marker missing");
    assert_eq!(
        marker.y, 0,
        "whitespace/comment nodes must not add phantom vertical offset: {marker:?}"
    );
}

// --- F-REN (6 tests) --------------------------------------------------------

#[test]
fn t2_ren_01_offscreen_negative_coordinates_clipped_cleanly() {
    let ws = TempWorkspace::new("t2_ren_01");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#off { margin-left: -200px; width: 100px; height: 40px; background-color: #ff0000; }
</style></head>
<body><div id="off"></div></body></html>"#;
    let html_path = ws.write_file("neg_clip.html", html);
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
fn t2_ren_02_bottom_right_viewport_overflow_clipped_cleanly() {
    let ws = TempWorkspace::new("t2_ren_02");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#corner { margin-left: 750px; margin-top: 550px; width: 100px; height: 100px; background-color: #0000ff; }
</style></head>
<body><div id="corner"></div></body></html>"#;
    let html_path = ws.write_file("br_clip.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    let allowed = RectPx::new(750, 550, 50, 50);
    ppm.assert_region_has_color(allowed, RGB_BLUE, 0, 1.0);
    ppm.assert_no_color_outside(allowed, RGB_BLUE, 2);
}

#[test]
fn t2_ren_03_transparent_alpha_0_leaves_background_untouched() {
    let ws = TempWorkspace::new("t2_ren_03");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; height: 600px; background-color: #00aa44; }
#trans { width: 200px; height: 200px; background-color: transparent; }
</style></head>
<body><div id="trans"></div></body></html>"#;
    let html_path = ws.write_file("transparent.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    ppm.assert_uniform_color([0x00, 0xaa, 0x44], 2);
}

#[test]
fn t2_ren_04_zero_size_box_with_background_draws_nothing() {
    let ws = TempWorkspace::new("t2_ren_04");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#z1 { width: 0px; height: 0px; background-color: #ff0000; }
#z2 { width: 200px; height: 0px; background-color: #ff0000; }
</style></head>
<body><div id="z1"></div><div id="z2"></div></body></html>"#;
    let html_path = ws.write_file("zero_rects.html", html);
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
fn t2_ren_05_asymmetric_zero_and_large_borders_no_underflow() {
    let ws = TempWorkspace::new("t2_ren_05");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#box {
    width: 10px;
    height: 10px;
    border-top-width: 0px;
    border-left-width: 0px;
    border-right-width: 6px;
    border-bottom-width: 8px;
    border-color: #ff0000;
    background-color: #00ff00;
}
</style></head>
<body><div id="box"></div></body></html>"#;
    let html_path = ws.write_file("asym_zero.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    ppm.assert_region_has_color(RectPx::new(0, 0, 10, 10), RGB_LIME, 0, 1.0);
    ppm.assert_region_has_color(RectPx::new(10, 0, 6, 18), RGB_RED, 0, 1.0);
    ppm.assert_region_has_color(RectPx::new(0, 10, 16, 8), RGB_RED, 0, 1.0);
    ppm.assert_no_color_outside(RectPx::new(0, 0, 16, 18), RGB_RED, 2);
}

#[test]
fn t2_ren_06_utf8_symbols_and_font_size_scaling() {
    let ws = TempWorkspace::new("t2_ren_06");
    let html = "<!DOCTYPE html><html><head><style>body { margin: 0px; background-color: #ffffff; } .empty { font-size: 16px; color: #00ff00; } .small { font-size: 10px; color: #ff0000; } .large { font-size: 40px; color: #0000ff; }</style></head><body><p class=\"empty\">   </p><p class=\"small\">\u{2014} \u{2022} \u{00a9}</p><p class=\"large\">AB</p></body></html>";
    let html_path = ws.write_file("utf8_scale.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    assert_eq!(
        ppm.count_color_total(RGB_LIME, 4),
        0,
        "whitespace-only <p> must draw zero ink"
    );
    let small_bb = ppm
        .color_bounding_box(RGB_RED, 4)
        .expect("UTF-8 symbols in 10px should draw ink");
    let large_bb = ppm
        .color_bounding_box(RGB_BLUE, 4)
        .expect("40px text should draw ink");
    assert!(
        large_bb.h >= small_bb.h * 2,
        "40px glyphs ({large_bb:?}) must be >=2x taller than 10px glyphs ({small_bb:?})"
    );
}

// --- F-WIN (6 tests) --------------------------------------------------------

#[test]
fn t2_win_01_nonexistent_html_path_fails_without_output() {
    let ws = TempWorkspace::new("t2_win_01");
    let run = run_nova_headless(
        ws.path(),
        &["/does/not/exist/nova_page_missing.html"],
        &[],
        HEADLESS_TIMEOUT,
    );
    assert!(!run.timed_out);
    assert!(!run.success, "missing file must exit non-zero");
    assert!(!run.stderr.trim().is_empty());
    assert!(
        !run.ppm_exists,
        "output.ppm must not be created on read failure"
    );
}

#[test]
fn t2_win_02_unsupported_https_url_fails_cleanly() {
    let ws = TempWorkspace::new("t2_win_02");
    let run = run_nova_headless(ws.path(), &["https://example.com"], &[], HEADLESS_TIMEOUT);
    assert!(!run.timed_out);
    assert!(!run.success, "https:// URL must exit non-zero in M1");
    assert!(!run.stderr.trim().is_empty());
    assert!(!run.ppm_exists);
}

#[test]
fn t2_win_03_zero_byte_html_cli_graceful_blank_ppm() {
    let ws = TempWorkspace::new("t2_win_03");
    let html_path = ws.write_bytes("zero.html", b"");
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    assert_eq!((ppm.width, ppm.height), (800, 600));
    ppm.assert_uniform_color(RGB_WHITE, 0);
}

#[test]
fn t2_win_04_malformed_html_and_css_cli_terminates_fast() {
    let ws = TempWorkspace::new("t2_win_04");
    let html = r#"<html><head><style>
body { margin: 0px; background-color: #ffffff; }
div > p + span { ;;; }
{ bad: ; }
.ok { width: 80px; height: 30px; background-color: #00aa00; }
</style></head><body><div class="ok"><p><b>unclosed</div<!--"#;
    let html_path = ws.write_file("worst.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();
    assert!(ppm.contains_color_near([0x00, 0xaa, 0x00], 2));
}

#[test]
fn t2_win_05_tiny_viewport_1x1_and_0x0_clamping() {
    let ws = TempWorkspace::new("t2_win_05");
    let html_path = ws.write_file(
        "tiny_vp.html",
        "<html><body style=\"margin:0\"><p>Hi</p></body></html>",
    );
    for vp in ["1x1", "0x0"] {
        let run = run_nova_headless(
            ws.path(),
            &[html_path.to_str().unwrap()],
            &[("NOVA_VIEWPORT", vp)],
            HEADLESS_TIMEOUT,
        );
        let ppm = run.expect_ppm();
        assert!(ppm.width >= 1 && ppm.height >= 1);
    }
}

#[test]
fn t2_win_06_scroll_clamping_negative_and_huge_offset() {
    let ws = TempWorkspace::new("t2_win_06");
    let html = r#"<!DOCTYPE html>
<html><head><style>
body { margin: 0px; background-color: #ffffff; }
#top { width: 200px; height: 100px; background-color: #112233; }
#bot { width: 200px; height: 100px; background-color: #445566; }
</style></head>
<body><div id="top"></div><div id="bot"></div></body></html>"#;
    let html_path = ws.write_file("clamp_scroll.html", html);

    for scroll in ["-100", "99999"] {
        let run = run_nova_headless(
            ws.path(),
            &[html_path.to_str().unwrap()],
            &[("NOVA_SCROLL_Y", scroll)],
            HEADLESS_TIMEOUT,
        );
        let ppm = run.expect_ppm();
        // Total doc height (200px) < viewport (600px), so max_scroll == 0 and both boxes stay visible.
        ppm.assert_region_has_color(RectPx::new(0, 0, 200, 100), [0x11, 0x22, 0x33], 2, 0.98);
        ppm.assert_region_has_color(RectPx::new(0, 100, 200, 100), [0x44, 0x55, 0x66], 2, 0.98);
    }
}
