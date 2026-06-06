# agent-config-store

A small, dependency-light key-value configuration store for LLM agents, written in Rust. Values are stored as JSON ([`serde_json::Value`]) under string keys, and read back through typed accessors with optional defaults.

It is designed for the common agent-runtime need of holding loosely-typed settings — model name, max turns, temperature, debug flags, and arbitrary nested data — in one place, while reading them out with the concrete type you expect at the call site.

## Features

- Type-erased storage backed by `serde_json::Value` — set any value that converts into a JSON value.
- Typed getters: `get_str`, `get_int`, `get_float`, `get_bool`, plus `get` for the raw `Value`.
- Defaulting getters: `get_str_or`, `get_int_or`, `get_float_or`, `get_bool_or`.
- Key management: `contains`, `remove`, `keys` (returned sorted), `len`, `is_empty`.
- `merge` two stores (the other store wins on conflicting keys).
- JSON interop: `to_json` and `from_json` for round-tripping a configuration. Non-object JSON input yields an empty store.
- `Debug`, `Default`, and `Clone` derived; clones are independent.

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
agent-config-store = "0.1"
```

Or from a local checkout / git:

```toml
[dependencies]
agent-config-store = { git = "https://github.com/MukundaKatta/agent-config-store-rs" }
```

## Usage

```rust
use agent_config_store::ConfigStore;

let mut cfg = ConfigStore::new();
cfg.set("max_turns", 10i64);
cfg.set("model", "claude-opus-4-7");
cfg.set("temperature", 0.7f64);
cfg.set("debug", true);

assert_eq!(cfg.get_int("max_turns"), Some(10));
assert_eq!(cfg.get_str("model"), Some("claude-opus-4-7"));

// Defaults when a key is absent or the wrong type.
assert_eq!(cfg.get_int_or("retries", 3), 3);
assert_eq!(cfg.get_str_or("model", "fallback"), "claude-opus-4-7");
```

### Merging and JSON round-trips

```rust
use agent_config_store::ConfigStore;

let mut base = ConfigStore::new();
base.set("model", "claude-opus-4-7");
base.set("max_turns", 5i64);

let mut overrides = ConfigStore::new();
overrides.set("max_turns", 12i64); // wins on conflict

base.merge(&overrides);
assert_eq!(base.get_int("max_turns"), Some(12));

// Serialize to a JSON object and load it back.
let snapshot = base.to_json();
let restored = ConfigStore::from_json(&snapshot);
assert_eq!(restored.get_str("model"), Some("claude-opus-4-7"));
```

## Tech stack

- Language: Rust (2021 edition)
- Dependency: [`serde_json`](https://crates.io/crates/serde_json)

## Development

```bash
cargo build
cargo test
```

The crate ships with a unit test suite covering the typed accessors, defaults, key management, merge semantics, and JSON round-tripping.

## License

Licensed under the MIT License.
