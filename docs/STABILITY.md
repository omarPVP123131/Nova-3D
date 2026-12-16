# Stability Policy — Nova 3D

## Versioning

Nova 3D follows [Semantic Versioning 2.0](https://semver.org/):

- **Major** (1.0 → 2.0): breaking API changes. Migration guide provided.
- **Minor** (1.0 → 1.1): new features, backward-compatible.
- **Patch** (1.0.0 → 1.0.1): bug fixes only.

Until 1.0, breaking changes may occur in 0.x releases (documented in
`CHANGELOG.md`).

## Deprecation

- Deprecated items are marked `#[deprecated]` with a migration note.
- They remain for at least one minor release before removal.

## MSRV (Minimum Supported Rust Version)

The minimum supported Rust version is **not yet verified**. Rust 1.70 is not
compatible with the currently locked `image` 0.25.10, which declares Rust 1.88.
This version has been tested here with Rust 1.100.1; a minimum-version CI
check is still required before publishing an MSRV guarantee.

## API Linting

- `cargo clippy -D warnings` must pass on every PR.
- `cargo fmt --check` must pass.
- Public API items must have rustdoc comments.

## Testing Gates

- All 170+ tests must pass.
- Golden visual regression hash must be updated only after visual review.
- Performance budgets must be met (see `tests/perf_budget.rs`).

## Breaking Change Process

1. Open an RFC issue describing the change.
2. Deprecate the old API.
3. Provide the new API alongside.
4. Remove the old API in the next major or after 2 minor releases.
