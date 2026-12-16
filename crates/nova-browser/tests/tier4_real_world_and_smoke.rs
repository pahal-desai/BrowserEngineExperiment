mod common;

use common::{
    file_url_for_path, repo_root, run_nova_headless, run_nova_window_smoke, EdgesPx, RectPx,
    TempWorkspace, WindowSmokeError, HEADLESS_TIMEOUT, RGB_NAVY, RGB_WHITE, RGB_YELLOW,
    WINDOW_SMOKE_TIMEOUT,
};
use std::fs;

// ============================================================================
// Tier 4: Real-World Application Scenarios & Window Smoke (7 tests)
// ============================================================================

#[test]
fn t4_app_01_technical_blog_article() {
    let ws = TempWorkspace::new("t4_app_01");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<title>Nova Engineering Notes</title>
<style>
body { margin: 20px; background-color: #ffffff; color: #222222; font-size: 16px; }
h1 { color: #000080; font-size: 32px; margin-bottom: 12px; }
h2 { color: #333333; font-size: 22px; margin-top: 16px; margin-bottom: 8px; }
p { margin-bottom: 10px; }
blockquote {
    background-color: #f5f5f5;
    border-top-width: 0px;
    border-right-width: 0px;
    border-bottom-width: 0px;
    border-left-width: 4px;
    border-color: #2196f3;
    padding: 12px;
    margin-top: 12px;
    color: #1a1a1a;
}
</style>
</head>
<body>
    <h1>Nova Architecture &amp; Layout</h1>
    <h2>Block Formatting Context</h2>
    <p>Every block box stacks vertically inside its containing block — wrapping long paragraphs cleanly across multiple lines without overflowing container edges.</p>
    <blockquote>Independent rendering pipeline &mdash; HTML, CSS, style cascade, layout, and software rasterizer.</blockquote>
</body>
</html>"#;
    let html_path = ws.write_file("blog.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    // Top 20px body margin must stay 100% white (no <title>/<style> leakage).
    ppm.assert_region_has_color(RectPx::new(0, 0, 800, 18), RGB_WHITE, 0, 1.0);

    // Navy H1 heading readable.
    let h1_ink = ppm
        .color_bounding_box(RGB_NAVY, 4)
        .expect("navy h1 glyphs missing");
    ppm.assert_text_glyphs_readable(
        RectPx::new(15, 15, 760, h1_ink.bottom()),
        RGB_NAVY,
        RGB_WHITE,
        4,
    );

    // Blockquote has #f5f5f5 fill and 4px left #2196f3 border ONLY.
    let quote_bg = ppm
        .color_bounding_box([0xf5, 0xf5, 0xf5], 2)
        .expect("blockquote #f5f5f5 fill missing");
    let quote_outer = RectPx::new(
        quote_bg.x.saturating_sub(4),
        quote_bg.y,
        quote_bg.w + 4,
        quote_bg.h,
    );
    ppm.assert_border_ring(
        quote_outer,
        EdgesPx::new(0, 0, 0, 4),
        [0x21, 0x96, 0xf3],
        [0xf5, 0xf5, 0xf5],
        4,
    );
    ppm.assert_text_glyphs_readable(quote_bg, [0x1a, 0x1a, 0x1a], [0xf5, 0xf5, 0xf5], 4);
}

#[test]
fn t4_app_02_analytics_dashboard_cards() {
    let ws = TempWorkspace::new("t4_app_02");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 20px; background-color: #ffffff; color: #222222; font-size: 16px; }
.card-pct { width: 60%; background-color: #e3f2fd; border: 2px solid #1976d2; padding: 12px; margin-bottom: 12px; }
.card-fix { width: 300px; background-color: #f3e5f5; border: 2px solid #7b1fa2; padding: 12px; margin-bottom: 12px; }
.card-auto { background-color: #e8f5e9; border: 2px solid #388e3c; padding: 12px; }
h2 { font-size: 20px; color: #111111; margin-bottom: 6px; }
</style>
</head>
<body>
    <div class="card-pct"><h2>Traffic</h2><p>Active sessions up</p></div>
    <div class="card-fix"><h2>Latency</h2><p>Median 12ms</p></div>
    <div class="card-auto"><h2>Uptime</h2><p>All regions green</p></div>
</body>
</html>"#;
    let html_path = ws.write_file("dashboard.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let c1 = ppm
        .color_bounding_box([0xe3, 0xf2, 0xfd], 2)
        .expect("card 1 missing");
    let c2 = ppm
        .color_bounding_box([0xf3, 0xe5, 0xf5], 2)
        .expect("card 2 missing");
    let c3 = ppm
        .color_bounding_box([0xe8, 0xf5, 0xe9], 2)
        .expect("card 3 missing");

    assert!(
        c1.y < c2.y && c2.y < c3.y,
        "cards must stack vertically: {c1:?}, {c2:?}, {c3:?}"
    );
    // card-pct is 60% of 760px (~456px + 24px pad), card-fix is 300px (+24px pad), card-auto is full (~760px)
    assert!(
        c1.w > c2.w + 100,
        "60% card ({}) must be wider than 300px card ({})",
        c1.w,
        c2.w
    );
    assert!(
        c3.w > c1.w + 150,
        "auto card ({}) must be wider than 60% card ({})",
        c3.w,
        c1.w
    );

    ppm.assert_text_glyphs_readable(c1, [0x11, 0x11, 0x11], [0xe3, 0xf2, 0xfd], 4);
    ppm.assert_text_glyphs_readable(c2, [0x11, 0x11, 0x11], [0xf3, 0xe5, 0xf5], 4);
    ppm.assert_text_glyphs_readable(c3, [0x11, 0x11, 0x11], [0xe8, 0xf5, 0xe9], 4);
}

#[test]
fn t4_app_03_alert_status_banners_with_dismissed() {
    let ws = TempWorkspace::new("t4_app_03");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 20px; background-color: #ffffff; font-size: 16px; }
.banner { padding: 12px; margin-bottom: 10px; border-width: 2px; }
.info { background-color: #e3f2fd; border-color: #2196f3; color: #0d47a1; }
.warning { background-color: #fff3e0; border-color: #ff9800; color: #e65100; }
.dismissed { display: none; background-color: #ff00ff; height: 120px; }
.success { background-color: #e8f5e9; border-color: #4caf50; color: #1b5e20; }
.error { background-color: #ffebee; border-color: #f44336; color: #b71c1c; }
</style>
</head>
<body>
    <div class="banner info"><p>Info: Build started</p></div>
    <div class="banner warning"><p>Warning: High memory</p></div>
    <div class="banner dismissed"><p>Dismissed sentinel</p></div>
    <div class="banner success"><p>Success: Tests passed</p></div>
    <div class="banner error"><p>Error: Disk nearly full</p></div>
</body>
</html>"#;
    let html_path = ws.write_file("alerts.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    assert_eq!(
        ppm.count_color_total([0xff, 0x00, 0xff], 4),
        0,
        ".dismissed {{ display: none; }} must never render"
    );

    let info = ppm
        .color_bounding_box([0xe3, 0xf2, 0xfd], 2)
        .expect(".info missing");
    let warn = ppm
        .color_bounding_box([0xff, 0xf3, 0xe0], 2)
        .expect(".warning missing");
    let succ = ppm
        .color_bounding_box([0xe8, 0xf5, 0xe9], 2)
        .expect(".success missing");
    let err = ppm
        .color_bounding_box([0xff, 0xeb, 0xee], 2)
        .expect(".error missing");

    assert!(info.y < warn.y && warn.y < succ.y && succ.y < err.y);
    ppm.assert_text_glyphs_readable(info, [0x0d, 0x47, 0xa1], [0xe3, 0xf2, 0xfd], 4);
    ppm.assert_text_glyphs_readable(warn, [0xe6, 0x51, 0x00], [0xff, 0xf3, 0xe0], 4);
    ppm.assert_text_glyphs_readable(succ, [0x1b, 0x5e, 0x20], [0xe8, 0xf5, 0xe9], 4);
    ppm.assert_text_glyphs_readable(err, [0xb7, 0x1c, 0x1c], [0xff, 0xeb, 0xee], 4);
}

#[test]
fn t4_app_04_nested_documentation_callouts() {
    let ws = TempWorkspace::new("t4_app_04");
    let html = r#"<!DOCTYPE html>
<html>
<head>
<style>
body { margin: 0px; background-color: #ffffff; font-size: 16px; }
#shell { padding: 20px; background-color: #fafafa; }
.section { border: 2px solid #cccccc; padding: 10px; background-color: #ffffff; color: #222222; }
.callout { margin: 12px; padding: 10px; font-size: 1.25em; background-color: #e8f4fd; }
.muted { color: #666666; }
</style>
</head>
<body>
    <div id="shell">
        <div class="section">
            <div class="callout">
                <p>Primary note at 1.25em</p>
                <p class="muted">Muted override note</p>
            </div>
        </div>
    </div>
</body>
</html>"#;
    let html_path = ws.write_file("docs_nested.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    let sec_border = ppm
        .color_bounding_box([0xcc, 0xcc, 0xcc], 2)
        .expect(".section border missing");
    let callout = ppm
        .color_bounding_box([0xe8, 0xf4, 0xfd], 2)
        .expect(".callout missing");

    assert!(
        callout.x >= sec_border.x + 12 && callout.right() <= sec_border.right() - 12,
        ".callout {callout:?} must be strictly nested inside .section {sec_border:?}"
    );
    ppm.assert_text_glyphs_readable(callout, [0x22, 0x22, 0x22], [0xe8, 0xf4, 0xfd], 4);
    ppm.assert_text_glyphs_readable(callout, [0x66, 0x66, 0x66], [0xe8, 0xf4, 0xfd], 4);
}

#[test]
fn t4_app_05_typography_and_color_palette_showcase() {
    let ws = TempWorkspace::new("t4_app_05");
    let html = "<!DOCTYPE html><html><head><style>\
body { margin: 10px; background-color: #ffffff; color: #222222; font-size: 16px; }\
h1 { color: navy; }\
h2 { color: teal; }\
h3 { color: maroon; }\
h4 { color: olive; }\
h5 { color: purple; }\
.sw1 { width: 80px; height: 20px; background-color: #f0a; }\
.sw2 { width: 80px; height: 20px; background-color: #369; }\
.sw3 { width: 80px; height: 20px; background-color: #2196f3; }\
.escaped { color: #000000; font-size: 16px; }\
</style></head><body>\
<h1>Heading One</h1>\
<h2>Heading Two</h2>\
<h3>Heading Three</h3>\
<h4>Heading Four</h4>\
<h5>Heading Five</h5>\
<div class=\"sw1\"></div><div class=\"sw2\"></div><div class=\"sw3\"></div>\
<p class=\"escaped\">&lt;div&gt; \u{2014} Palette \u{2022} Check</p>\
</body></html>";
    let html_path = ws.write_file("palette.html", html);
    let run = run_nova_headless(
        ws.path(),
        &[html_path.to_str().unwrap()],
        &[],
        HEADLESS_TIMEOUT,
    );
    let ppm = run.expect_ppm();

    assert!(
        ppm.contains_color_near([0x00, 0x00, 0x80], 4),
        "missing navy"
    );
    assert!(
        ppm.contains_color_near([0x00, 0x80, 0x80], 4),
        "missing teal"
    );
    assert!(
        ppm.contains_color_near([0x80, 0x00, 0x00], 4),
        "missing maroon"
    );
    assert!(
        ppm.contains_color_near([0x80, 0x80, 0x00], 4),
        "missing olive"
    );
    assert!(
        ppm.contains_color_near([0x80, 0x00, 0x80], 4),
        "missing purple"
    );
    assert!(
        ppm.contains_color_near([0xff, 0x00, 0xaa], 2),
        "missing #f0a"
    );
    assert!(
        ppm.contains_color_near([0x33, 0x66, 0x99], 2),
        "missing #369"
    );
    assert!(
        ppm.contains_color_near([0x21, 0x96, 0xf3], 2),
        "missing #2196f3"
    );

    let sw3 = ppm
        .color_bounding_box([0x21, 0x96, 0xf3], 2)
        .expect(".sw3 missing");
    ppm.assert_text_glyphs_readable(
        RectPx::new(0, sw3.bottom(), 600, 600 - sw3.bottom()),
        [0x00, 0x00, 0x00],
        RGB_WHITE,
        4,
    );
}

#[test]
fn t4_app_06_canonical_test_page_html_full_e2e() {
    let ws = TempWorkspace::new("t4_app_06");
    let canonical = repo_root().join("tests").join("test_page.html");
    let contents = fs::read_to_string(&canonical).expect("failed to read tests/test_page.html");
    // Write a copy under ws/tests/test_page.html so bare relative path "tests/test_page.html" works hermetically.
    ws.write_file("tests/test_page.html", &contents);

    let rel_run = run_nova_headless(ws.path(), &["tests/test_page.html"], &[], HEADLESS_TIMEOUT);
    let rel_ppm = rel_run.expect_ppm();

    let canonical_url = file_url_for_path(&canonical);
    let url_run = run_nova_headless(ws.path(), &[&canonical_url], &[], HEADLESS_TIMEOUT);
    let url_ppm = url_run.expect_ppm();
    assert_eq!(
        rel_ppm.rgb, url_ppm.rgb,
        "bare relative tests/test_page.html and file:// URL must render identically"
    );

    // 1. Metadata tags (<title>, <style>) hidden -> top 18px body margin is pure white.
    url_ppm.assert_region_has_color(RectPx::new(0, 0, 800, 18), RGB_WHITE, 0, 1.0);

    // 2. Navy <h1>Welcome to Nova</h1> readable.
    url_ppm.assert_text_glyphs_readable(RectPx::new(15, 15, 500, 70), RGB_NAVY, RGB_WHITE, 4);

    // 3. Yellow .highlight banner with readable #333333 glyphs.
    let highlight = url_ppm
        .color_bounding_box(RGB_YELLOW, 2)
        .expect(".highlight yellow banner missing");
    url_ppm.assert_text_glyphs_readable(highlight, [0x33, 0x33, 0x33], RGB_YELLOW, 4);

    // 4. #info-box (#e8f4fd fill + 2px #2196f3 border + readable #333333 text).
    let info_border = url_ppm
        .color_bounding_box([0x21, 0x96, 0xf3], 2)
        .expect("#info-box #2196f3 border missing");
    url_ppm.assert_border_ring(
        info_border,
        EdgesPx::uniform(2),
        [0x21, 0x96, 0xf3],
        [0xe8, 0xf4, 0xfd],
        4,
    );
    url_ppm.assert_text_glyphs_readable(info_border, [0x33, 0x33, 0x33], [0xe8, 0xf4, 0xfd], 4);

    // 5. Scroll down to verify .warning and .success banners at the bottom of tests/test_page.html.
    let scrolled_run = run_nova_headless(
        ws.path(),
        &[&canonical_url],
        &[("NOVA_SCROLL_Y", "250")],
        HEADLESS_TIMEOUT,
    );
    let scrolled_ppm = scrolled_run.expect_ppm();

    let warn_border = scrolled_ppm
        .color_bounding_box([0xff, 0x98, 0x00], 2)
        .expect(".warning #ff9800 border missing when scrolled");
    scrolled_ppm.assert_border_ring(
        warn_border,
        EdgesPx::uniform(1),
        [0xff, 0x98, 0x00],
        [0xff, 0xf3, 0xe0],
        4,
    );
    scrolled_ppm.assert_text_glyphs_readable(
        warn_border,
        [0xe6, 0x51, 0x00],
        [0xff, 0xf3, 0xe0],
        4,
    );

    let success_box = scrolled_ppm
        .color_bounding_box([0xe8, 0xf5, 0xe9], 2)
        .expect(".success #e8f5e9 box missing when scrolled");
    scrolled_ppm.assert_text_glyphs_readable(
        success_box,
        [0x2e, 0x7d, 0x32],
        [0xe8, 0xf5, 0xe9],
        4,
    );
}

#[test]
fn t4_app_07_winit_softbuffer_window_smoke() {
    let ws = TempWorkspace::new("t4_app_07");
    let canonical = repo_root().join("tests").join("test_page.html");
    let canonical_arg = canonical.to_string_lossy().into_owned();

    match run_nova_window_smoke(ws.path(), &canonical_arg, WINDOW_SMOKE_TIMEOUT) {
        Ok(out) => {
            assert!(
                !out.stderr.contains("panicked at"),
                "window smoke panicked: {}",
                out.stderr
            );
            assert_eq!(
                out.status_code,
                Some(0),
                "NOVA_WINDOW_SMOKE=1 must exit 0 cleanly; stdout:\n{}\nstderr:\n{}",
                out.stdout,
                out.stderr
            );
            assert!(
                out.stdout.contains("NOVA_WINDOW_SMOKE_OK")
                    || out.stdout.contains("Window rendered frame"),
                "expected NOVA_WINDOW_SMOKE_OK marker in stdout, got:\n{}",
                out.stdout
            );
        }
        Err(WindowSmokeError::NoDisplayServer(diag)) => {
            panic!("Window smoke environment check failed: {diag}");
        }
        Err(WindowSmokeError::TimedOut {
            elapsed,
            stdout,
            stderr,
        }) => {
            panic!(
                "NOVA_WINDOW_SMOKE=1 timed out after {elapsed:?} (event loop failed to exit cleanly)\nstdout:\n{stdout}\nstderr:\n{stderr}"
            );
        }
        Err(WindowSmokeError::SpawnFailed(err)) => {
            panic!("Failed to spawn window smoke process: {err}");
        }
    }
}
