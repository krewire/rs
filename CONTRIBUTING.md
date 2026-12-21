# Contributing to `krewire/rs`

This repository contains the modular Rust libraries for the Krewire ecosystem (`rs/<module>/<submodule>/`).

## Rules

- Keep all stored code, comments, docs, and commit messages in **English**.
- Libraries must remain independent and must not depend on `krew` or product apps.
- Respect per-module `LICENSE` files under the root **MIT License (Open-Core Default)**.
- Keep crates idiomatic with one manifest (`Cargo.toml`) per module.
- Never hardcode secrets, URLs, or credentials.

## Workflow & Quality Gates

1. Use Conventional Commits (`<type>(<scope>): <description>`).
2. Verify touched crates before pushing:
   ```bash
   cargo fmt --check
   cargo clippy --all-targets
   cargo test
   ```
3. Open a pull request against `main` with a clear summary and verification output.
