# Krewire Rust Libraries (`rs/`)

> Layer 5 **Krewire Libraries** — zero-dependency Rust workspace crates structured as `rs/<module>/<submodule>/`, MIT licensed.

## Workspace Crates

| Crate | Path | Description |
|---|---|---|
| `core/errors` | `core/errors/` | Structured error types |
| `core/env` | `core/env/` | Environment parsing and `${env:NAME}` resolution |
| `core/config` | `core/config/` | Recursive `${env:NAME}` configuration secret expansion |
| `core/log` | `core/log/` | Leveled structured JSON logger |
| `security/http` | `security/http/` | HTTP security and URL/path guards |
| `security/validation` | `security/validation/` | Field and range validation utilities |
| `mcp` | `mcp/` | JSON-RPC 2.0 MCP message builders |

## Registry

```toml
# .cargo/config.toml
[registries.krewire]
index = "sparse+https://pkg.krewire.com/rs/index/"
```

## Build & Test

```bash
cargo test --workspace
```

## Documentation

- [docs/index.md](docs/index.md) — Documentation hub
- [docs/getting-started.md](docs/getting-started.md) — Quick start
- [docs/modules/index.md](docs/modules/index.md) — Crate reference
