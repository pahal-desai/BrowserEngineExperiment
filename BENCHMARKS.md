# Nova Browser Engine — Benchmarks

## Methodology

All benchmarks are run on the same hardware with the same workload.
We report median of 10 runs with warmup.

## Metrics Tracked

| Metric | Unit | Target |
|--------|------|--------|
| Startup time | ms | < 100ms |
| HTML parse time | ms/KB | Measure and improve |
| DOM construction | ms | Measure and improve |
| CSS parse time | ms/KB | Measure and improve |
| Style resolution | ms | Measure and improve |
| Layout time | ms | Measure and improve |
| Paint time | ms | Measure and improve |
| Total page load | ms | Measure and improve |
| Memory usage | MB | Minimize |
| Frame time | ms | < 16ms (60fps) |

## Current Results

_No benchmarks run yet. Results will be added after Milestone 1._

## Comparison Targets

We aim to compare against:
- Chromium/Blink (via Chromium's own benchmarks)
- Firefox/Gecko
- WebKit/Safari

**Rule**: We only report comparisons we can reproduce. No unsubstantiated claims.

## Benchmark Suite

Located in `benches/` using Rust's built-in benchmark framework or `criterion`.

### Planned benchmarks:
- `bench_html_tokenizer` — tokenize various HTML documents
- `bench_html_tree_builder` — build DOM from tokens
- `bench_css_parser` — parse CSS stylesheets
- `bench_selector_matching` — match selectors against DOM
- `bench_style_resolution` — compute styles for a styled tree
- `bench_layout` — layout a document
- `bench_paint` — generate display list and rasterize
- `bench_full_pipeline` — end-to-end HTML to pixels
