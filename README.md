# Krewire Rust Libraries (`rs/`)

> Layer 5 **Krewire Libraries** — zero-dependency Rust workspace mirroring `go/`'s 18-module architecture, MIT licensed.

## Workspace Modules (18 domains, 23 crates)

| Module | Crate Path | Description |
|---|---|---|
| `ai` | `ai/` | AI message and role contracts |
| `app` | `app/` | Composite application lifecycle container |
| `async` | `async/` | Retry helpers and feature flags |
| `cache` | `cache/` | In-memory TTL cache store |
| `config` | `config/` (`krewire-config-loader`) | Defaults and `KRW_*` env config loader |
| `core` | `core/{bridge,errors,env,config,log}/` | Bridge, errors, env, secret expansion, JSON logger |
| `data` | `data/` | Repository contract and in-memory store |
| `infra` | `infra/` | Declarative deployment plan and state drift diff |
| `mcp` | `mcp/` | JSON-RPC 2.0 MCP message builders |
| `messaging` | `messaging/` | Event log and pub/sub contracts |
| `observability` | `observability/` | Health probe registry and counters |
| `runtime` | `runtime/` | Topological workgraph DAG planner |
| `security` | `security/{http,validation}/` | HTTP security, URL/path checks, validation |
| `testing` | `testing/` | Assertion helpers and deterministic fake clock |
| `tui` | `tui/` | Terminal output modes and ANSI stripping |
| `ui` | `ui/` | Safe HTML escaping and element rendering |
| `util` | `util/` | Slug and currency helpers |
| `web` | `web/` | Web and HTTP adapter utilities |

## Build & Test

```bash
cargo test --workspace
```

## Documentation

- [docs/index.md](docs/index.md) — Documentation hub
- [docs/getting-started.md](docs/getting-started.md) — Quick start
- [docs/modules/index.md](docs/modules/index.md) — Crate reference
