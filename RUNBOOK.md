# Nova 3D — Release Runbook

## Pre-release checklist
1. `cargo fmt --all -- --check`
2. `cargo clippy --release --all-targets -- -D warnings`
3. `cargo test --release`
4. `cargo test --release -- --ignored` (heavy benchmarks)
5. Verify golden hash in `tests/regression.rs` is stable.
6. Update `CHANGELOG.md` with all changes since last release.
7. Bump version in `Cargo.toml` per SemVer.

## Creating a release
```bash
git tag -a v0.X.Y -m "Release v0.X.Y"
cargo build --release
# Platform-specific packaging (MSI/DMG/AppImage) per M13-177.
```

## Hotfix process
1. Branch from the release tag.
2. Apply the minimal fix + test.
3. Tag as `v0.X.Y+1`.
4. Cherry-pick to `main`.

## Upgrade guide
- Document breaking changes in `CHANGELOG.md` + `STABILITY.md`.
- Provide migration code snippets.
- Deprecate old API for at least one minor release before removal.

## Incident response
- Reproduce via `--ascii` headless render + golden hash.
- Use `Profile` to identify the slow stage.
- Bisect with `git bisect` + `cargo test --release`.
