# Krewire Rust (`krewire/rs`)

> **Modular, zero-dependency Rust crates for the Krewire polyglot SDLC ecosystem.**

## Crates
- `krewire-errors` (`core/errors`): `KrewireError` and `ErrorCode`
- `krewire-env` (`core/env`): `${env:NAME}` secret reference resolver
- `krewire-security` (`security/http`): `safe_path` traversal guard and `is_private_host` SSRF guard

## Quality Gates
```bash
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
```
