#![allow(dead_code)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

static WORKSPACE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Default timeout for headless `nova-browser` invocations (catches infinite loops).
pub const HEADLESS_TIMEOUT: Duration = Duration::from_secs(4);

/// Default timeout for `winit` + `softbuffer` window smoke check.
pub const WINDOW_SMOKE_TIMEOUT: Duration = Duration::from_secs(10);

/// Canonical RGB colors used across tests.
pub const RGB_WHITE: [u8; 3] = [255, 255, 255];
pub const RGB_BLACK: [u8; 3] = [0, 0, 0];
pub const RGB_RED: [u8; 3] = [255, 0, 0];
pub const RGB_GREEN: [u8; 3] = [0, 128, 0];
pub const RGB_LIME: [u8; 3] = [0, 255, 0];
pub const RGB_BLUE: [u8; 3] = [0, 0, 255];
pub const RGB_NAVY: [u8; 3] = [0, 0, 128];
pub const RGB_YELLOW: [u8; 3] = [255, 255, 0];
pub const RGB_MAGENTA: [u8; 3] = [255, 0, 255];

/// Isolated temporary working directory cleaned up automatically on `Drop`.
pub struct TempWorkspace {
    root: PathBuf,
}

impl TempWorkspace {
    pub fn new(prefix: &str) -> Self {
        let id = WORKSPACE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = env::temp_dir().join(format!("nova_e2e_{prefix}_{}_{}", std::process::id(), id));
        fs::create_dir_all(&root).expect("failed to create temp workspace directory");
        Self { root }
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    pub fn write_file(&self, rel_path: &str, contents: &str) -> PathBuf {
        self.write_bytes(rel_path, contents.as_bytes())
    }

    pub fn write_bytes(&self, rel_path: &str, contents: &[u8]) -> PathBuf {
        let full = self.root.join(rel_path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("failed to create parent directories");
        }
        fs::write(&full, contents).expect("failed to write test file");
        full
    }

    pub fn abs_path(&self, rel_path: &str) -> String {
        self.root.join(rel_path).to_string_lossy().into_owned()
    }

    pub fn file_url(&self, rel_path: &str) -> String {
        file_url_for_path(&self.root.join(rel_path))
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Convert an absolute filesystem path into a `file://` URL, percent-encoding spaces.
pub fn file_url_for_path(path: &Path) -> String {
    let raw = path.to_string_lossy().replace(' ', "%20");
    if raw.starts_with('/') {
        format!("file://{raw}")
    } else {
        format!("file:///{raw}")
    }
}

/// Locate the BrowserEngine repository root directory.
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/ parent")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

/// Result of running `nova-browser` in headless mode.
#[derive(Debug)]
pub struct HeadlessRun {
    pub status_code: Option<i32>,
    pub success: bool,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
    pub elapsed: Duration,
    pub ppm_path: PathBuf,
    pub ppm_exists: bool,
    pub ppm: Option<PpmImage>,
    pub ppm_error: Option<String>,
}

impl HeadlessRun {
    /// Assert the subprocess exited with code 0 within timeout and produced a valid PPM.
    pub fn expect_ppm(&self) -> &PpmImage {
        assert!(
            !self.timed_out,
            "nova-browser timed out after {:?}\nstdout:\n{}\nstderr:\n{}",
            self.elapsed, self.stdout, self.stderr
        );
        assert!(
            self.success,
            "nova-browser exited with {:?} (expected 0)\nstdout:\n{}\nstderr:\n{}",
            self.status_code, self.stdout, self.stderr
        );
        if let Some(ref err) = self.ppm_error {
            panic!(
                "invalid or missing PPM at {}: {err}\nstdout:\n{}\nstderr:\n{}",
                self.ppm_path.display(),
                self.stdout,
                self.stderr
            );
        }
        self.ppm.as_ref().expect("PPM should be present")
    }
}

/// Spawn `nova-browser` with `NOVA_HEADLESS=1` and a hard timeout guard.
pub fn run_nova_headless(
    work_dir: &Path,
    args: &[&str],
    env_overrides: &[(&str, &str)],
    timeout: Duration,
) -> HeadlessRun {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nova-browser"));
    cmd.args(args)
        .current_dir(work_dir)
        .env("NOVA_HEADLESS", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    for (k, v) in env_overrides {
        cmd.env(k, v);
    }

    let start = Instant::now();
    let mut child = cmd.spawn().expect("failed to spawn nova-browser");

    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    timed_out = true;
                    let _ = child.kill();
                    break child.wait().ok();
                }
                thread::sleep(Duration::from_millis(15));
            }
            Err(e) => panic!("failed while waiting on nova-browser: {e}"),
        }
    };

    let elapsed = start.elapsed();
    let output = child.wait_with_output().ok();
    let (stdout, stderr) = match output {
        Some(o) => (
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        ),
        None => (String::new(), String::new()),
    };

    let expected_name = if args.is_empty() {
        "nova_output.ppm"
    } else {
        "output.ppm"
    };
    let ppm_path = work_dir.join(expected_name);
    let ppm_exists = ppm_path.exists();

    let (ppm, ppm_error) = if ppm_exists {
        match fs::read(&ppm_path) {
            Ok(bytes) => match PpmImage::parse(&bytes) {
                Ok(img) => (Some(img), None),
                Err(e) => (None, Some(e)),
            },
            Err(e) => (None, Some(format!("failed reading PPM: {e}"))),
        }
    } else {
        (
            None,
            Some(format!("PPM file not created at {}", ppm_path.display())),
        )
    };

    HeadlessRun {
        status_code: status.and_then(|s| s.code()),
        success: status.is_some_and(|s| s.success()) && !timed_out,
        timed_out,
        stdout,
        stderr,
        elapsed,
        ppm_path,
        ppm_exists,
        ppm,
        ppm_error,
    }
}

#[derive(Debug)]
pub struct WindowSmokeOutput {
    pub status_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub elapsed: Duration,
}

#[derive(Debug)]
pub enum WindowSmokeError {
    NoDisplayServer(String),
    TimedOut {
        elapsed: Duration,
        stdout: String,
        stderr: String,
    },
    SpawnFailed(String),
}

/// Probe `DISPLAY` / `WAYLAND_DISPLAY` or `xvfb-run` and run `NOVA_WINDOW_SMOKE=1`.
pub fn run_nova_window_smoke(
    work_dir: &Path,
    html_arg: &str,
    timeout: Duration,
) -> Result<WindowSmokeOutput, WindowSmokeError> {
    let has_display = env::var_os("DISPLAY").is_some_and(|v| !v.is_empty())
        || env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());

    let bin = env!("CARGO_BIN_EXE_nova-browser");
    let mut cmd = if has_display {
        let mut c = Command::new(bin);
        c.arg(html_arg);
        c
    } else {
        let has_xvfb = Command::new("xvfb-run")
            .arg("--help")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !has_xvfb {
            return Err(WindowSmokeError::NoDisplayServer(
                "No DISPLAY, WAYLAND_DISPLAY, or xvfb-run found for winit+softbuffer window smoke test"
                    .to_string(),
            ));
        }
        let mut c = Command::new("xvfb-run");
        c.args(["-a", bin, html_arg]);
        c
    };

    cmd.current_dir(work_dir)
        .env("NOVA_WINDOW_SMOKE", "1")
        .env_remove("NOVA_HEADLESS")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let start = Instant::now();
    let mut child = cmd
        .spawn()
        .map_err(|e| WindowSmokeError::SpawnFailed(e.to_string()))?;

    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    timed_out = true;
                    let _ = child.kill();
                    break child.wait().ok();
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(WindowSmokeError::SpawnFailed(e.to_string())),
        }
    };

    let elapsed = start.elapsed();
    let output = child.wait_with_output().ok();
    let (stdout, stderr) = match output {
        Some(o) => (
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        ),
        None => (String::new(), String::new()),
    };

    if timed_out {
        return Err(WindowSmokeError::TimedOut {
            elapsed,
            stdout,
            stderr,
        });
    }

    Ok(WindowSmokeOutput {
        status_code: status.and_then(|s| s.code()),
        stdout,
        stderr,
        elapsed,
    })
}

/// Integer pixel rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RectPx {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl RectPx {
    pub const fn new(x: u32, y: u32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn right(&self) -> u32 {
        self.x.saturating_add(self.w)
    }

    pub const fn bottom(&self) -> u32 {
        self.y.saturating_add(self.h)
    }

    pub fn contains(&self, px: u32, py: u32) -> bool {
        px >= self.x && px < self.right() && py >= self.y && py < self.bottom()
    }
}

/// Pixel border widths per edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgesPx {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl EdgesPx {
    pub const fn new(top: u32, right: u32, bottom: u32, left: u32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    pub const fn uniform(width: u32) -> Self {
        Self {
            top: width,
            right: width,
            bottom: width,
            left: width,
        }
    }
}

/// Parsed binary `P6` PPM image.
#[derive(Debug, Clone)]
pub struct PpmImage {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<[u8; 3]>,
}

impl PpmImage {
    /// Parse a strict binary `P6` PPM image (`maxval == 255`, exact `3 * w * h` payload).
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let mut idx = 0usize;

        let magic = next_ppm_token(bytes, &mut idx)?;
        if magic != "P6" {
            return Err(format!("expected P6 magic, got '{magic}'"));
        }

        let width_str = next_ppm_token(bytes, &mut idx)?;
        let height_str = next_ppm_token(bytes, &mut idx)?;
        let maxval_str = next_ppm_token(bytes, &mut idx)?;

        let width: u32 = width_str
            .parse()
            .map_err(|_| format!("invalid PPM width '{width_str}'"))?;
        let height: u32 = height_str
            .parse()
            .map_err(|_| format!("invalid PPM height '{height_str}'"))?;
        let maxval: u32 = maxval_str
            .parse()
            .map_err(|_| format!("invalid PPM maxval '{maxval_str}'"))?;

        if width == 0 || height == 0 {
            return Err(format!(
                "PPM dimensions must be non-zero, got {width}x{height}"
            ));
        }
        if maxval != 255 {
            return Err(format!("expected PPM maxval 255, got {maxval}"));
        }

        if idx >= bytes.len() || !bytes[idx].is_ascii_whitespace() {
            return Err("expected single whitespace separator after PPM maxval".to_string());
        }
        idx += 1;

        let expected_len = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px| px.checked_mul(3))
            .ok_or_else(|| "PPM pixel count overflow".to_string())?;
        let payload = &bytes[idx..];
        if payload.len() != expected_len {
            return Err(format!(
                "PPM payload length mismatch: expected {expected_len} bytes for {width}x{height}, got {}",
                payload.len()
            ));
        }

        let (chunks, remainder) = payload.as_chunks::<3>();
        debug_assert!(remainder.is_empty());
        let rgb = chunks.to_vec();

        Ok(Self { width, height, rgb })
    }

    pub fn full_rect(&self) -> RectPx {
        RectPx::new(0, 0, self.width, self.height)
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        assert!(
            x < self.width && y < self.height,
            "pixel ({x}, {y}) out of bounds"
        );
        self.rgb[(y * self.width + x) as usize]
    }

    pub fn clip_rect(&self, rect: RectPx) -> RectPx {
        let x0 = rect.x.min(self.width);
        let y0 = rect.y.min(self.height);
        let x1 = rect.right().min(self.width);
        let y1 = rect.bottom().min(self.height);
        RectPx::new(x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0))
    }

    pub fn count_color_in_rect(
        &self,
        rect: RectPx,
        target_rgb: [u8; 3],
        tol: u8,
    ) -> (usize, usize) {
        let clipped = self.clip_rect(rect);
        let total = (clipped.w as usize) * (clipped.h as usize);
        let mut matches = 0usize;
        for py in clipped.y..clipped.bottom() {
            for px in clipped.x..clipped.right() {
                if color_near(self.pixel(px, py), target_rgb, tol) {
                    matches += 1;
                }
            }
        }
        (matches, total)
    }

    pub fn count_color_total(&self, target_rgb: [u8; 3], tol: u8) -> usize {
        self.count_color_in_rect(self.full_rect(), target_rgb, tol)
            .0
    }

    pub fn contains_color_near(&self, target_rgb: [u8; 3], tol: u8) -> bool {
        self.rgb.iter().any(|&px| color_near(px, target_rgb, tol))
    }

    pub fn color_bounding_box(&self, target_rgb: [u8; 3], tol: u8) -> Option<RectPx> {
        self.color_bounding_box_in(self.full_rect(), target_rgb, tol)
    }

    pub fn color_bounding_box_in(
        &self,
        region: RectPx,
        target_rgb: [u8; 3],
        tol: u8,
    ) -> Option<RectPx> {
        let clipped = self.clip_rect(region);
        let mut min_x = u32::MAX;
        let mut min_y = u32::MAX;
        let mut max_x = 0u32;
        let mut max_y = 0u32;
        let mut found = false;

        for py in clipped.y..clipped.bottom() {
            for px in clipped.x..clipped.right() {
                if color_near(self.pixel(px, py), target_rgb, tol) {
                    found = true;
                    min_x = min_x.min(px);
                    min_y = min_y.min(py);
                    max_x = max_x.max(px);
                    max_y = max_y.max(py);
                }
            }
        }

        if found {
            Some(RectPx::new(
                min_x,
                min_y,
                max_x - min_x + 1,
                max_y - min_y + 1,
            ))
        } else {
            None
        }
    }

    pub fn non_bg_bounding_box(&self, bg_rgb: [u8; 3], tol: u8) -> Option<RectPx> {
        self.non_bg_bounding_box_in(self.full_rect(), bg_rgb, tol)
    }

    pub fn non_bg_bounding_box_in(
        &self,
        region: RectPx,
        bg_rgb: [u8; 3],
        tol: u8,
    ) -> Option<RectPx> {
        let clipped = self.clip_rect(region);
        let mut min_x = u32::MAX;
        let mut min_y = u32::MAX;
        let mut max_x = 0u32;
        let mut max_y = 0u32;
        let mut found = false;

        for py in clipped.y..clipped.bottom() {
            for px in clipped.x..clipped.right() {
                if !color_near(self.pixel(px, py), bg_rgb, tol) {
                    found = true;
                    min_x = min_x.min(px);
                    min_y = min_y.min(py);
                    max_x = max_x.max(px);
                    max_y = max_y.max(py);
                }
            }
        }

        if found {
            Some(RectPx::new(
                min_x,
                min_y,
                max_x - min_x + 1,
                max_y - min_y + 1,
            ))
        } else {
            None
        }
    }

    pub fn region_foreground_ratio(&self, region: RectPx, bg_rgb: [u8; 3], tol: u8) -> f32 {
        let (bg_matches, total) = self.count_color_in_rect(region, bg_rgb, tol);
        if total == 0 {
            return 0.0;
        }
        (total - bg_matches) as f32 / total as f32
    }

    pub fn assert_region_has_color(
        &self,
        rect: RectPx,
        target_rgb: [u8; 3],
        tol: u8,
        min_ratio: f32,
    ) {
        let (matches, total) = self.count_color_in_rect(rect, target_rgb, tol);
        assert!(
            total > 0,
            "empty rect {rect:?} in {}x{} image",
            self.width,
            self.height
        );
        let ratio = matches as f32 / total as f32;
        assert!(
            ratio >= min_ratio,
            "expected >= {:.2}% of {rect:?} to be {:?} (±{tol}), got {:.2}% ({matches}/{total})",
            min_ratio * 100.0,
            target_rgb,
            ratio * 100.0
        );
    }

    pub fn assert_border_ring(
        &self,
        outer_rect: RectPx,
        edges: EdgesPx,
        border_rgb: [u8; 3],
        interior_bg: [u8; 3],
        tol: u8,
    ) {
        if edges.top > 0 {
            self.assert_region_has_color(
                RectPx::new(outer_rect.x, outer_rect.y, outer_rect.w, edges.top),
                border_rgb,
                tol,
                0.80,
            );
        }
        if edges.bottom > 0 {
            self.assert_region_has_color(
                RectPx::new(
                    outer_rect.x,
                    outer_rect.bottom().saturating_sub(edges.bottom),
                    outer_rect.w,
                    edges.bottom,
                ),
                border_rgb,
                tol,
                0.80,
            );
        }
        if edges.left > 0 {
            self.assert_region_has_color(
                RectPx::new(outer_rect.x, outer_rect.y, edges.left, outer_rect.h),
                border_rgb,
                tol,
                0.80,
            );
        }
        if edges.right > 0 {
            self.assert_region_has_color(
                RectPx::new(
                    outer_rect.right().saturating_sub(edges.right),
                    outer_rect.y,
                    edges.right,
                    outer_rect.h,
                ),
                border_rgb,
                tol,
                0.80,
            );
        }

        let inner_w = outer_rect.w.saturating_sub(edges.left + edges.right);
        let inner_h = outer_rect.h.saturating_sub(edges.top + edges.bottom);
        if inner_w > 0 && inner_h > 0 {
            let interior = RectPx::new(
                outer_rect.x + edges.left,
                outer_rect.y + edges.top,
                inner_w,
                inner_h,
            );
            self.assert_region_has_color(interior, interior_bg, tol, 0.50);
            if !color_near(border_rgb, interior_bg, tol) {
                let (border_in_interior, total) =
                    self.count_color_in_rect(interior, border_rgb, tol);
                let ratio = border_in_interior as f32 / total.max(1) as f32;
                assert!(
                    ratio < 0.30,
                    "border color {border_rgb:?} leaked into interior {interior:?}: {:.2}%",
                    ratio * 100.0
                );
            }
            if edges.left == 0 && !color_near(border_rgb, interior_bg, tol) {
                let left_strip = RectPx::new(outer_rect.x, outer_rect.y + edges.top, 1, inner_h);
                let (matches, total) = self.count_color_in_rect(left_strip, border_rgb, tol);
                assert!(
                    matches * 10 <= total,
                    "expected no left border when left=0, found {matches}/{total} border pixels"
                );
            }
            if edges.top == 0 && !color_near(border_rgb, interior_bg, tol) {
                let top_strip = RectPx::new(outer_rect.x + edges.left, outer_rect.y, inner_w, 1);
                let (matches, total) = self.count_color_in_rect(top_strip, border_rgb, tol);
                assert!(
                    matches * 10 <= total,
                    "expected no top border when top=0, found {matches}/{total} border pixels"
                );
            }
            if edges.right == 0 && !color_near(border_rgb, interior_bg, tol) {
                let right_strip = RectPx::new(
                    outer_rect.right().saturating_sub(1),
                    outer_rect.y + edges.top,
                    1,
                    inner_h,
                );
                let (matches, total) = self.count_color_in_rect(right_strip, border_rgb, tol);
                assert!(
                    matches * 10 <= total,
                    "expected no right border when right=0, found {matches}/{total} border pixels"
                );
            }
            if edges.bottom == 0 && !color_near(border_rgb, interior_bg, tol) {
                let bottom_strip = RectPx::new(
                    outer_rect.x + edges.left,
                    outer_rect.bottom().saturating_sub(1),
                    inner_w,
                    1,
                );
                let (matches, total) = self.count_color_in_rect(bottom_strip, border_rgb, tol);
                assert!(
                    matches * 10 <= total,
                    "expected no bottom border when bottom=0, found {matches}/{total} border pixels"
                );
            }
        }
    }

    /// Verify readable glyph strokes exist in `region` and reject solid-rectangle placeholders.
    pub fn assert_text_glyphs_readable(
        &self,
        region: RectPx,
        fg_rgb: [u8; 3],
        bg_rgb: [u8; 3],
        tol: u8,
    ) {
        let ink_bbox = self
            .color_bounding_box_in(region, fg_rgb, tol)
            .unwrap_or_else(|| {
                panic!(
                    "expected foreground text ink {fg_rgb:?} (±{tol}) inside {region:?}, found none"
                )
            });

        assert!(
            ink_bbox.w >= 4 && ink_bbox.h >= 4,
            "glyph ink bounding box too small ({ink_bbox:?}) in {region:?}"
        );

        let (fg_count, area) = self.count_color_in_rect(ink_bbox, fg_rgb, tol);
        let (bg_count, _) = self.count_color_in_rect(ink_bbox, bg_rgb, tol);
        let ink_ratio = fg_count as f32 / area as f32;
        let bg_ratio = bg_count as f32 / area as f32;

        assert!(
            fg_count >= 12 && ink_ratio >= 0.02,
            "insufficient text ink in {ink_bbox:?}: fg_count={fg_count}, ratio={ink_ratio:.3}"
        );
        assert!(
            ink_ratio <= 0.85 && bg_ratio >= 0.15,
            "text in {ink_bbox:?} appears to be a solid block placeholder (ink_ratio={ink_ratio:.3}, bg_ratio={bg_ratio:.3})"
        );

        // Count horizontal + vertical stroke transitions and check for genuine glyph structure
        // (either >=2 disjoint vertical ink segments in a column or varying column extents,
        // which solid-rectangle placeholders never exhibit).
        let mut transitions = 0usize;
        for py in ink_bbox.y..ink_bbox.bottom() {
            let mut prev_ink = false;
            for px in ink_bbox.x..ink_bbox.right() {
                let is_ink = color_near(self.pixel(px, py), fg_rgb, tol);
                if px > ink_bbox.x && is_ink != prev_ink {
                    transitions += 1;
                }
                prev_ink = is_ink;
            }
        }

        let mut has_multi_segment_col = false;
        let mut first_col_span: Option<(u32, u32)> = None;
        let mut has_varying_col_extents = false;

        for px in ink_bbox.x..ink_bbox.right() {
            let mut prev_ink = false;
            let mut segments = 0usize;
            let mut col_min_y = u32::MAX;
            let mut col_max_y = 0u32;

            for py in ink_bbox.y..ink_bbox.bottom() {
                let is_ink = color_near(self.pixel(px, py), fg_rgb, tol);
                if is_ink {
                    col_min_y = col_min_y.min(py);
                    col_max_y = col_max_y.max(py);
                    if !prev_ink {
                        segments += 1;
                    }
                }
                if py > ink_bbox.y && is_ink != prev_ink {
                    transitions += 1;
                }
                prev_ink = is_ink;
            }

            if segments >= 2 {
                has_multi_segment_col = true;
            }
            if segments > 0 {
                let span = (col_min_y, col_max_y);
                match first_col_span {
                    None => first_col_span = Some(span),
                    Some(first) if first != span => has_varying_col_extents = true,
                    _ => {}
                }
            }
        }

        assert!(
            transitions >= 8,
            "expected >= 8 glyph stroke transitions in {ink_bbox:?}, got {transitions}"
        );
        assert!(
            has_multi_segment_col || has_varying_col_extents,
            "text in {ink_bbox:?} has uniform single-segment columns (solid-rect placeholder)"
        );
    }

    pub fn assert_no_color_outside(&self, allowed_rect: RectPx, forbidden_rgb: [u8; 3], tol: u8) {
        let mut leaked = 0usize;
        let mut sample = None;
        for py in 0..self.height {
            for px in 0..self.width {
                if !allowed_rect.contains(px, py)
                    && color_near(self.pixel(px, py), forbidden_rgb, tol)
                {
                    leaked += 1;
                    if sample.is_none() {
                        sample = Some((px, py));
                    }
                }
            }
        }
        assert_eq!(
            leaked, 0,
            "found {leaked} pixels matching {forbidden_rgb:?} (±{tol}) outside {allowed_rect:?}, first at {sample:?}"
        );
    }

    pub fn assert_uniform_color(&self, rgb: [u8; 3], tol: u8) {
        for py in 0..self.height {
            for px in 0..self.width {
                let actual = self.pixel(px, py);
                assert!(
                    color_near(actual, rgb, tol),
                    "expected uniform {rgb:?} (±{tol}), found {actual:?} at ({px}, {py})"
                );
            }
        }
    }
}

pub fn color_near(a: [u8; 3], b: [u8; 3], tol: u8) -> bool {
    a[0].abs_diff(b[0]) <= tol && a[1].abs_diff(b[1]) <= tol && a[2].abs_diff(b[2]) <= tol
}

fn next_ppm_token(bytes: &[u8], idx: &mut usize) -> Result<String, String> {
    loop {
        while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
        if *idx < bytes.len() && bytes[*idx] == b'#' {
            while *idx < bytes.len() && bytes[*idx] != b'\n' && bytes[*idx] != b'\r' {
                *idx += 1;
            }
        } else {
            break;
        }
    }

    let start = *idx;
    while *idx < bytes.len() && !bytes[*idx].is_ascii_whitespace() && bytes[*idx] != b'#' {
        *idx += 1;
    }

    if *idx == start {
        return Err("unexpected EOF while reading PPM header token".to_string());
    }

    String::from_utf8(bytes[start..*idx].to_vec())
        .map_err(|_| "non-UTF8 bytes in PPM header".to_string())
}
