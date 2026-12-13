# Contributing to Tessera

Thanks for helping improve Tessera. This project is a Rust desktop app plus a CLI; changes should keep both entry points working.

## Prerequisites

- Rust 1.95 or newer (the declared MSRV).
- On Linux: `libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev`.
- On Windows: a working MSVC toolchain. The release build uses the standard Rust MSVC target.

## Before opening a pull request

Run the same gates as CI:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --lib --no-default-features
cargo check --no-default-features --all-targets
cargo test --all-targets
cargo build --release
```

Keep changes focused. If behavior, CLI flags, storage formats, or documented limits change, update both READMEs and the relevant files under `docs/`. The task source of truth is `docs/tasks.md`; completed work moves to `docs/tasks-done.md`.

Public-facing metadata is part of the product: keep the GitHub description, topics, README structure, FAQ, `CITATION.cff`, `llms.txt`, Wiki and release notes consistent with the current documentation. The Wiki source lives in `docs/wiki/`; update it together with README changes. Run `python scripts/repo_seo_audit.py --baseline docs/repository-seo-baseline.json --json-out docs/repository-seo-audit.json` when changing repository positioning or public metadata; see [docs/repository-seo.md](../docs/repository-seo.md).

Version work is the exception: edit only the root `VERSION`, derive the remaining current-version surfaces, and run the version consistency check. Never hand-edit `Cargo.toml`, README, showcase or specification versions to match. See [docs/versioning.md](../docs/versioning.md).

## Commits and pull requests

- Use a short conventional prefix such as `feat:`, `fix:`, `perf:`, `docs:`, `build:`, `ci:`, or `chore:`.
- Explain the user-visible effect and the tests you ran in the pull request.
- Do not commit credentials, tokens, local configuration, build output, or machine-specific paths.
- Do not bump the version or publish a release unless the maintainer asks; releases require a fully green three-platform CI run first.

## Security

Do not report vulnerabilities in a public issue. Use the private reporting link in [SECURITY.md](SECURITY.md).

By contributing, you agree that your contribution is licensed under the repository's MIT license.
