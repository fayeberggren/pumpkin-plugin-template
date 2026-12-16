# Pumpkin Plugin Template

Starter template for Rust WebAssembly plugins targeting [PumpkinMC](https://github.com/Pumpkin-MC/Pumpkin) (`pumpkin-plugin-api` 0.3, `wasm32-wasip3`).

## Prerequisites

Install the `wasm32-wasip3` Rust target once:

```bash
rustup target add wasm32-wasip3
```

## Using This Template

1. Create a repository from this template or clone it.
2. Update `[package]` metadata (`name`, `authors`, `description`) in `Cargo.toml`.
3. Rename `TemplatePlugin` and implement plugin behaviour in `src/lib.rs`.

`Plugin::metadata` reads `name`, `version`, `authors`, and `description` directly from `Cargo.toml`, so those fields stay in one place.

## Build

`.cargo/config.toml` sets the default build target to `wasm32-wasip3`:

```bash
cargo build --release
```

The compiled plugin component is written to:

```text
target/wasm32-wasip3/release/<crate_name_with_underscores>.wasm
```

Copy that `.wasm` file into your Pumpkin server's `plugins/` directory.

## Licence

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
