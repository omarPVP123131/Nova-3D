# Contributing to Nova 3D

Thanks for helping build Nova 3D! This engine is developed with a strict
**"no blind changes"** policy: every change is documented, tested, and verified.

## Workflow

1. **Open an issue** describing the change (bug, feature, phase from `ROADMAP.md`).
2. **Work directly on `main`** (directiva del propietario, 2026-11-29): sin ramas; main siempre lo más actualizado.
3. **Implement** the change with tests (see _Testing_ below).
4. **Verify locally** — all of these must pass:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --release --all-targets -- -D warnings
   cargo test --release
   cargo test --release -- --ignored   # heavy benchmarks
   ```

5. **Run a visual check headlessly** when touching rendering:

   ```bash
   cargo run --release -- --ascii --size 200x120
   ```

   Confirm the ASCII preview and the golden hash (visual regression test) are sane.
6. **Open a PR** referencing the issue / roadmap phase.

## Testing expectations

- Unit tests live inline (`#[cfg(test)] mod tests`) or in `tests/`.
- New rendering features must keep `tests/regression.rs` green unless the visual
  change is intended (then update `SHOWCASE_HASH` with the value printed).
- Performance-sensitive code should keep `tests/perf_budget.rs` under its floors.

## Style

- `cargo fmt` is authoritative.
- Public API must have rustdoc comments.
- No `unwrap`/`expect` in production paths — return `Result` / degrade gracefully.

## Roadmap

Phases and status live in `ROADMAP.md` (generated from `tools/roadmap_gen.py`).
Mark a phase done only when it is implemented, tested, and verified.
