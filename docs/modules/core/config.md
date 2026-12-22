# `core/config`

Crate: `krewire-config` (`core/config/`)

Recursively expands `${env:NAME}` secret references inside nested `ConfigValue` structures (`Object`, `Array`, `String`, `Number`, `Bool`, `Null`) using `krewire_env::resolve_secret_refs`.
