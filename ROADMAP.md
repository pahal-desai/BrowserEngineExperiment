# Nova Browser Engine — Roadmap

## Milestone 0: Repository & Architecture ✅
- [x] Inspect repository state
- [x] Choose Rust as implementation language
- [x] Design crate architecture
- [x] Create ARCHITECTURE.md
- [x] Create ROADMAP.md
- [x] Create AGENTS.md
- [x] Define shared interfaces in nova-core
- [x] Set up Cargo workspace
- [x] Initialize Git repository
- [x] First commit

## Milestone 1: Minimal Rendering Engine
Goal: Open a window and render a simple HTML page with styled rectangles and text.

### HTML & DOM (Agent 1)
- [ ] HTML tokenizer (basic tags, attributes, text)
- [ ] Tree builder (create DOM from tokens)
- [ ] DOM node types (Element, Text, Document)
- [ ] DOM tree traversal
- [ ] Unit tests for tokenizer and tree builder

### CSS & Style (Agent 2)
- [ ] CSS tokenizer
- [ ] CSS parser (basic selectors: type, class, id)
- [ ] Selector matching
- [ ] Style resolution (cascade, specificity)
- [ ] Computed value resolution
- [ ] Support properties: display, width, height, margin, padding, color, background-color, font-size
- [ ] Unit tests

### Layout (Agent 3)
- [ ] Box generation from styled DOM
- [ ] Block layout (vertical stacking)
- [ ] Width and height calculation
- [ ] Margin, padding, border
- [ ] Basic text measurement
- [ ] Unit tests

### Rendering (Agent 4)
- [ ] Display list generation from layout tree
- [ ] Software rasterizer (rectangles, text)
- [ ] Window creation and pixel buffer display
- [ ] Basic paint loop
- [ ] Unit tests

### Networking & Integration (Agent 5)
- [ ] File-based resource loading (file:// URLs)
- [ ] URL parsing
- [ ] Main executable pipeline integration
- [ ] Unit tests

### Integration
- [ ] End-to-end: HTML file → window with rendered content
- [ ] Integration tests
- [ ] Benchmarks (parse time, layout time, render time)

## Milestone 2: Webpage Fundamentals (Future)
- External stylesheets (`<link>`)
- Image loading and display
- Text wrapping and line breaking
- Inline layout
- Links (anchor elements)
- Scrolling
- Basic forms

## Milestone 3: JavaScript (Future)
- Integrate Boa or similar JS engine
- DOM API bridge (document.getElementById, etc.)
- Event handling (onclick, etc.)
- Script loading

## Milestone 4: Performance (Future)
- Incremental parsing
- Incremental style recalculation
- Incremental layout
- Display list caching
- GPU acceleration research
- Benchmarking suite

## Milestone 5: Compatibility (Future)
- HTML parsing edge cases
- CSS selector completeness
- Web Platform Tests integration
- Real-world webpage testing
