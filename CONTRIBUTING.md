# Contributing to Nova

## Code Style
- Follow `rustfmt` defaults.
- Run `cargo fmt` before committing.
- Run `cargo clippy` and address warnings.
- Write doc comments for all public items.

## Commit Messages
Use conventional commits:
```
feat(html): implement basic tokenizer
fix(css): correct specificity calculation
test(layout): add block layout tests
docs: update architecture document
refactor(dom): simplify node storage
perf(render): reduce allocations in display list
```

## Testing
- Write unit tests for all public functions.
- Place integration tests in `tests/`.
- Run `cargo test` before committing.
- Never commit code that breaks existing tests.

## Branch Strategy
- `main` — always buildable
- `agent/<name>` — per-agent feature branches
- Merge via coordinator review

## Dependencies
- No existing browser engine components (see ARCHITECTURE.md)
- New dependencies require justification in the commit message
- Prefer pure-Rust crates when available

## Safety
- Avoid `unsafe` unless absolutely necessary
- Document all `unsafe` blocks with safety invariants
- All parsers must handle malformed input without panicking
