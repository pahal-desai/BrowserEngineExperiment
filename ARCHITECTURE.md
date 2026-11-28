# Nova Browser Engine — Architecture

## Overview

Nova is an independent browser engine built from scratch in Rust. It does not
fork, embed, or wrap any existing browser engine (Blink, Gecko, WebKit). Every
component — HTML parsing, DOM, CSS, style computation, layout, rendering — is
implemented by Nova.

## High-Level Pipeline

```
Input (HTML/CSS/JS) → Network → HTML Parser → DOM Tree → CSS Parser
    → Style Resolution → Layout Tree → Display List → Renderer → Window
```

## Crate Architecture

Nova is organized as a Cargo workspace with the following crates:

| Crate | Purpose | Owner |
|-------|---------|-------|
| `nova-core` | Shared types, error handling, string interning, arena allocators | Coordinator |
| `nova-html` | HTML tokenizer and tree builder (§13 of HTML spec) | Agent 1 |
| `nova-dom` | DOM node types, tree structure, document APIs | Agent 1 |
| `nova-css` | CSS tokenizer, parser, selector matching | Agent 2 |
| `nova-style` | Style resolution, cascade, inheritance, computed values | Agent 2 |
| `nova-layout` | Box generation, block/inline layout, positioning | Agent 3 |
| `nova-render` | Display list, painting, rasterization | Agent 4 |
| `nova-network` | Resource loading, URL handling, (future: HTTP/TLS) | Agent 5 |
| `nova-js` | JavaScript integration bridge (future) | Agent 5 |
| `nova-browser` | Main executable, window, event loop, integration | Coordinator |
| `nova-tests` | Integration tests | All |

## Design Principles

1. **Memory Safety**: Rust's ownership model prevents use-after-free and data races.
2. **Modularity**: Each crate has a minimal public API; crates depend only on what they need.
3. **Incremental**: Design for incremental parsing, styling, and layout from the start.
4. **Testability**: Every module has unit tests; integration tests cover the full pipeline.
5. **No Unsafe by Default**: `unsafe` requires documented justification and review.

## Dependency Policy

External dependencies are permitted only for infrastructure concerns:

| Category | Allowed | Examples |
|----------|---------|----------|
| Windowing | Yes | `winit` |
| 2D Graphics | Yes | `tiny-skia`, `softbuffer` |
| GPU (future) | Yes | `wgpu` |
| Image Decoding | Yes | `image` |
| TLS/HTTP | Yes | `rustls`, `ureq` |
| Fonts | Yes | `fontdb`, `rustybuzz` |
| Text Shaping | Yes | `cosmic-text` |
| JS Runtime | Yes | `boa_engine` or similar |
| HTML/CSS Engine | **NO** | No WebKit, Blink, Gecko, Servo, html5ever |

**Rule**: We do NOT use any existing HTML parser, CSS parser, DOM implementation,
layout engine, or rendering engine. We build all of these ourselves.

## Data Flow

### Phase 1: Parsing
```
HTML bytes → Tokenizer → Tree Builder → DOM Tree
CSS bytes  → CSS Tokenizer → CSS Parser → Stylesheet (rules)
```

### Phase 2: Styling
```
DOM Tree + Stylesheets → Style Resolution → Styled Tree (computed values)
```

### Phase 3: Layout
```
Styled Tree → Box Generation → Layout Tree (with positions + dimensions)
```

### Phase 4: Rendering
```
Layout Tree → Display List → Painter → Pixel Buffer → Window
```

## Security Model

- All web content is untrusted input.
- Parsers are designed to handle malformed input gracefully (no panics, no UB).
- Future: process isolation, origin isolation, resource limits.
- Rust eliminates entire classes of memory vulnerabilities.

## Cross-Crate Interfaces

Key shared types live in `nova-core`:

- `NodeId` — arena index for DOM nodes
- `Atom` — interned string for tag names, attribute names
- `CssValue` — enum of CSS value types
- `Rect`, `Point`, `Size` — geometry primitives
- `Color` — RGBA color
- `Error` / `Result` — unified error handling
