# Contributing

## Setup

You need Rust (CI uses 1.97.1) and the Wasm target:

```sh
rustup target add wasm32v1-none
# soroban-sdk 30 needs stellar-cli major >= 30 (or this env when using cargo):
export STELLAR_CLI_VERSION=30.0.0   # PowerShell: $env:STELLAR_CLI_VERSION='30.0.0'
cargo build --manifest-path examples/Cargo.toml --target wasm32v1-none --release --locked
cargo test --locked
```

The integration tests run the compiled example contracts, so build them first.
Tests look in `PARALLAX_WASM_DIR` if set, then
`examples/target`, then `CARGO_TARGET_DIR`.

## Before opening a pull request

Run what CI runs (`.github/workflows/ci.yml`):

```sh
export STELLAR_CLI_VERSION=30.0.0
cargo fmt --check
cargo fmt --manifest-path examples/Cargo.toml --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo clippy --manifest-path examples/Cargo.toml --target wasm32v1-none --release --locked -- -D warnings
cargo test --locked
```

## Guidelines

- One focused change per pull request, with [Conventional Commit](https://www.conventionalcommits.org) messages.
- Say `Closes #<issue>` in the pull request.
- Analysis changes need a test. If they depend on host behaviour, test with real
  contract Wasm, not hand-written footprints only.
- If you change the model (what conflicts, how the score is computed), update the
  README and `src/graph.rs` docs.
- Never commit keys or `.env` files.

Open work is listed in [docs/wave-issues.md](docs/wave-issues.md).
