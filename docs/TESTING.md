# Testing strategy — Nova 3D

The engine is guarded by five layers of tests so regressions fail loudly and CI
stays green. Goal: **a change that breaks rendering or gameplay never merges
silently**.

```bash
cargo test --release                 # fast suite (~40 tests, a few seconds)
cargo test --release -- --ignored    # heavy stress/benchmark scenarios
cargo test --release -- --nocapture  # see perf numbers & debug prints
```

## 1. Unit tests (`src/`, `#[cfg(test)] mod unit_tests`)

Per-module correctness on the public API:

- **math** — vectors, matrices, quaternions (inverse, transforms, look_at, perspective).
- **color** — arithmetic, clamping, byte round-trip.
- **texture** — checker generation, nearest/bilinear sampling, repeat wrapping.
- **mesh** — normal recomputation, triangle iteration.
- **obj** — quad/face triangulation, negative indices, auto-normals.
- **clip** — fully-inside (unchanged), fully-behind-near (empty), straddling (output stays inside the frustum).
- **rasterizer** — viewport projection maps the center to the screen center, depth 0.5.
- **shader** — front vs back face, point-light attenuation.
- **primitives** — exact triangle/vertex counts.
- **ecs** — swap-remove integrity, resource lifecycle, generational safety, determinism.

## 2. Property tests (`proptest`)

Randomized, shrinking-enabled invariants:

- `mat4_inverse_roundtrip` — for any TRS matrix, `M * M⁻¹ == I` and `M⁻¹ * M == I`.
- `vec3_normalize_is_unit` — `normalize(v).length() ≈ 1`.
- `quat_matrix_is_orthonormal` — quaternion → matrix columns are unit & orthogonal.

## 3. Integration / stress tests (`tests/`)

- **`ecs_stress.rs`** — 100k entities moving; 2k-entity churn with generational
  recycling (stale handles must never resurrect); ECS determinism; `#[ignore]`d
  1M-entity iteration.
- **`render_integration.rs`** — end-to-end: showcase frame is non-blank & varied,
  correct dimensions, OBJ test asset loads as 12 triangles, and ECS entities
  render through `scene_from_world`.

## 4. Performance budgets (`tests/perf_budget.rs`)

Generous floors that catch catastrophic slowdowns without CI flakiness:

- ECS throughput > **5M** entity-updates/sec.
- 320×240 showcase render < **2000 ms**.
- `#[ignore]`d: 720p render, 500k×100-tick ECS bench.

## 5. Visual regression & determinism (`tests/regression.rs`)

- **Determinism** — the showcase frame hashes identically across repeated runs
  (proves the rayon band-parallel renderer is race-free).
- **Golden hash** — the showcase frame is hashed with FNV-1a and compared to a
  constant (`SHOWCASE_HASH`). **One changed pixel fails the build.**

### Updating the golden hash

When you intentionally change rendering, the test prints the new hash:

```
assertion `left == right` failed: ...
If this is intended, set SHOWCASE_HASH to 1125688505321152992 and re-run.
```

Edit `tests/regression.rs`, set the constant, commit. Reviewers see the changed
hash and verify the visual diff is expected.

## CI

`.github/workflows/ci.yml` runs on every push/PR:

1. `cargo fmt --all -- --check`
2. `cargo clippy --release --all-targets -- -D warnings`
3. `cargo test --release`
4. `cargo test --release -- --ignored`
5. A render smoke test (writes a PNG)

## Numbers (reference machine, this sandbox)

| Scenario | Result |
|---|---|
| ECS 50k × 1000 ticks | ~165 ms (~300M entity·tick/s) |
| ECS 500k × 100 ticks | ~424M updates/sec |
| Iterate 1M entities | ~0.9 ms |
| Render 320×240 showcase | ~10 ms |
| Render 1280×720 showcase | ~95 ms |
| Full test suite | ~40 tests, < 1 s |

## Command matrix (ES)

`cargo test --locked -j1`
`cargo test --locked -j1 --no-default-features`
`cargo test --locked -j1 --features gpu`
`cargo test --locked -j1 --features gpu,audio`
`cargo test --locked -j1 --test flat_controller --test demo_tecnica_mvp --test demo_audio`
`cargo run --locked -j1 --example demo_tecnica_mvp -- --auto --auto-double --frames=150 --capture-dir=salida-demo-cpu`
`cargo run --locked -j1 --features gpu --example demo_tecnica_mvp -- --gpu --auto --auto-double --frames=150 --capture-dir=salida-demo-gpu`
