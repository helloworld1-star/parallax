# Setup and environment

## Requirements

* Rust 1.97.1, the version CI uses. Older versions are untested.
* The `wasm32v1-none` target for the example contracts.
* A C toolchain as required by Rust on your platform.

No Stellar account, RPC endpoint or secret is needed.

## Build and test

```sh
git clone https://github.com/helloworld1-star/parallax
cd parallax
rustup target add wasm32v1-none
export STELLAR_CLI_VERSION=30.0.0   # PowerShell: $env:STELLAR_CLI_VERSION='30.0.0'
cargo build --manifest-path examples/Cargo.toml --target wasm32v1-none --release --locked
cargo test --locked
```

The integration tests run the compiled example contracts, so build them first.

## Environment variables

| Variable | Used by | Meaning |
|---|---|---|
| `STELLAR_CLI_VERSION` | `soroban-sdk` build script | Needed only when building the example contracts with plain `cargo`. See below. |
| `PARALLAX_WASM_DIR` | tests | First place the tests look for the example Wasm |
| `CARGO_TARGET_DIR` | cargo and tests | Cargo output directory; tests look here when `examples/target` has no example Wasm |

The `parallax` binary reads no environment variables of its own.

### About `STELLAR_CLI_VERSION`

`soroban-sdk` 30 refuses to build Wasm unless the build system reports
stellar-cli 30 or newer, because the CLI also trims the contract's interface
description after compiling. Setting the variable lets plain `cargo` build the
examples without that step. That is fine for these local-only examples, which
Parallax analyzes by footprint. Build contracts you intend to deploy with
`stellar contract build`.

## Checks CI runs

```sh
cargo fmt --check
cargo fmt --manifest-path examples/Cargo.toml --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo clippy --manifest-path examples/Cargo.toml --target wasm32v1-none --release --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```
