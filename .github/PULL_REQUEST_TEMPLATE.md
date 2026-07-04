## Summary

<!-- One paragraph: what & why. -->

## Type

- [ ] feat
- [ ] fix
- [ ] docs
- [ ] refactor
- [ ] test
- [ ] chore / ci

## What changed

<!-- Bullet list of concrete changes. -->

## Why

<!-- Link the issue (`Closes #N`) and explain the reasoning. -->

## How to test

<!-- Commands or manual steps a reviewer can run. -->

```
just test
cargo test -p <crate>
pio test -d firmware -e native
```

## Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace -- -D warnings` passes
- [ ] `cargo test --workspace` passes
- [ ] New ADR added if a non-trivial decision was made
- [ ] CHANGELOG.md updated under `[Unreleased]`
- [ ] Docs updated if user-facing behaviour changed