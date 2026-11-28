# Nova Browser Engine — Agent Assignments

## Team Structure

### Coordinator (Main Agent)
**Responsibilities**: Repository architecture, shared interfaces (`nova-core`),
task assignment, integration, code review, build stability, test coverage,
Git coordination, performance measurement.

**Owned files**: `Cargo.toml` (workspace root), `nova-core/`, `nova-browser/`,
`ARCHITECTURE.md`, `ROADMAP.md`, `AGENTS.md`, `CONTRIBUTING.md`, `README.md`

---

### Agent 1 — HTML & DOM
**Branch**: `agent/html-dom`
**Crates**: `nova-html`, `nova-dom`

**Milestone 1 tasks**:
1. Implement HTML tokenizer (tag open/close, attributes, text, comments)
2. Implement tree builder (insert nodes, handle nesting)
3. Define DOM node types (Document, Element, Text, Comment)
4. Implement DOM tree (parent, children, siblings traversal)
5. Write comprehensive unit tests
6. Document public API

**File ownership**: `crates/nova-html/`, `crates/nova-dom/`

---

### Agent 2 — CSS & Style
**Branch**: `agent/css-style`
**Crates**: `nova-css`, `nova-style`

**Milestone 1 tasks**:
1. Implement CSS tokenizer
2. Parse selectors (type, class, id, universal)
3. Parse declarations (property: value)
4. Parse rule blocks
5. Implement selector matching against DOM
6. Implement cascade and specificity
7. Compute style values (inheritance, initial values)
8. Support core properties: display, width, height, margin, padding,
   border, color, background-color, font-size
9. Write unit tests

**File ownership**: `crates/nova-css/`, `crates/nova-style/`

---

### Agent 3 — Layout
**Branch**: `agent/layout`
**Crate**: `nova-layout`

**Milestone 1 tasks**:
1. Generate box tree from styled DOM
2. Implement block formatting context
3. Calculate widths (auto, percentage, fixed)
4. Calculate heights
5. Apply margins, padding, borders
6. Basic text measurement (monospace approximation initially)
7. Position boxes
8. Write unit tests

**File ownership**: `crates/nova-layout/`

---

### Agent 4 — Rendering
**Branch**: `agent/rendering`
**Crate**: `nova-render`

**Milestone 1 tasks**:
1. Build display list from layout tree
2. Implement software rasterizer (rect fill, text draw)
3. Create window with `winit` + `softbuffer`
4. Implement basic paint/present loop
5. Write unit tests

**File ownership**: `crates/nova-render/`

---

### Agent 5 — Networking & JavaScript
**Branch**: `agent/network-js`
**Crates**: `nova-network`, `nova-js`

**Milestone 1 tasks**:
1. Implement URL parsing
2. Implement file:// resource loading
3. Load and return HTML content as bytes
4. Write unit tests
5. (JS deferred to Milestone 3)

**File ownership**: `crates/nova-network/`, `crates/nova-js/`

---

## Coordination Rules

1. **No cross-editing**: Agents only modify files in their owned directories.
2. **Interface changes**: Any change to `nova-core` types requires coordinator approval.
3. **Merge flow**: Agents commit to their branches; coordinator merges to `main`.
4. **Build gate**: All merges must pass `cargo build` and `cargo test`.
5. **Commit style**: Use conventional commits (`feat(html):`, `fix(css):`, etc.)
