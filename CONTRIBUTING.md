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
   cargo run --release -p nova3d-demo --bin nova-demo -- --ascii --size 200x120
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

## Change policy

Before modifying a function, explain the goal and add tests that check the
change and its limits. For visual changes, verify CPU and GPU when possible,
document the adapter, and distinguish physical-GPU from software rendering.
Never update a reference image just to make a test pass. Do not include
build artifacts, private data, credentials, or unnecessary generated files
in a contribution. The `audio` feature needs the platform audio dev
libraries; some ignored tests require extra conditions.
