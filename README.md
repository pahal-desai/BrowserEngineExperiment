# Nova Browser Engine

An independent browser engine built from scratch in Rust.

**Nova does not fork, embed, or wrap Chromium, Gecko, WebKit, or any other
existing browser engine.** Every component — HTML parsing, DOM, CSS parsing,
style resolution, layout, and rendering — is implemented by Nova.

## Status

🚧 **Early Development** — Working toward Milestone 1: Minimal Rendering Engine

## Building

```bash
# Install Rust (if not installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build all crates
cargo build

# Run tests
cargo test

# Run the browser
cargo run --bin nova-browser -- path/to/page.html
```

## Architecture

Nova is organized as a Cargo workspace:

| Crate | Purpose |
|-------|---------|
| `nova-core` | Shared types, geometry, colors, interned strings |
| `nova-html` | HTML tokenizer and tree builder |
| `nova-dom` | DOM node types and tree structure |
| `nova-css` | CSS tokenizer and parser |
| `nova-style` | Style resolution, cascade, computed values |
| `nova-layout` | Box generation, block/inline layout |
| `nova-render` | Display list, painting, rasterization |
| `nova-network` | Resource loading, URL handling |
| `nova-js` | JavaScript integration (future) |
| `nova-browser` | Main executable, window, event loop |

See [ARCHITECTURE.md](ARCHITECTURE.md) for the full design document.

## Project Documents

- [ARCHITECTURE.md](ARCHITECTURE.md) — System design and data flow
- [ROADMAP.md](ROADMAP.md) — Development milestones
- [AGENTS.md](AGENTS.md) — Agent team assignments
- [CONTRIBUTING.md](CONTRIBUTING.md) — How to contribute
- [BENCHMARKS.md](BENCHMARKS.md) — Performance measurement

## License

MIT
