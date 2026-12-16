# Parallax

[![CI](https://github.com/helloworld1-star/parallax/actions/workflows/ci.yml/badge.svg)](https://github.com/helloworld1-star/parallax/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

Find the storage conflicts that stop a Soroban contract's transactions from
running in parallel.

## Why it matters for Stellar

Since Protocol 23 ([CAP-0063](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0063.md))
Soroban transactions are scheduled into clusters that can be applied in parallel.
Two transactions conflict when one **writes** a ledger key that the other reads or
writes, and conflicting transactions have to run one after another. A single
counter in instance storage, or a global `TotalSupply` written on every call, is
enough to serialize all of a contract's users.

Parallax runs your compiled contract for many synthetic users, records each
call's footprint and tells you which keys cause conflicts and what to change. It
runs offline: no RPC endpoint, keys or network.

It models the footprint rules of CAP-0063. SDF's
[Project Thruput](https://stellar.org/blog/foundation-news/introducing-stellar-project-thruput)
preview on FutureNet uses a different execution model, which Parallax does not
model.

It is a drop-in developer tool: you bring your own contract Wasm and scenarios,
and nothing is hosted.

Documentation: [docs/](docs/README.md).

## Status

Local mode works (0.1.0, unreleased). Analyzing a deployed contract over RPC and
historical ledger analysis are open tasks; see [Limitations](#limitations) and
[docs/wave-issues.md](docs/wave-issues.md).

## Install

Requires a Rust toolchain (built and tested with 1.97.1; older versions are
untested). Parallax is not published to crates.io.

```sh
git clone https://github.com/helloworld1-star/parallax
cd parallax
cargo install --path . --locked
```

## Quick start

`soroban-sdk` 30 requires stellar-cli major version 30+ for wasm builds. Prefer
`stellar contract build`, or set `STELLAR_CLI_VERSION=30.0.0` when using `cargo`
directly (on PowerShell: `$env:STELLAR_CLI_VERSION='30.0.0'`).

```sh
rustup target add wasm32v1-none
STELLAR_CLI_VERSION=30.0.0 cargo build --manifest-path examples/Cargo.toml \
  --target wasm32v1-none --release --locked

parallax local \
  --wasm examples/target/wasm32v1-none/release/parallax_example_bad_counter.wasm \
  --scenarios examples/scenarios.yaml
```

Output (`bad-counter` writes instance storage on every call):

```text
Parallax report (local mode, 8 users)

== all calls ==
txs 8  clusters 1  largest cluster 8  conflict rate 100%  ideal speedup 1.00x
parallelism score: 0.00
KEY                          STORAGE     WRITE% CONFLICT% WRITTEN BY
instance                     instance      100%      100%  increment

Suggestions
- [instance-write] Instance storage is written by increment (8 of the transactions). Instance storage is a single ledger entry read by every call, so every call to the contract conflicts with these writes.
  Fix: Move mutable data out of instance storage into persistent or temporary keys scoped per user, and keep instance storage for rarely changed configuration.

Overall parallelism score: 0.00
```

The same scenario against `good-counter` (a per-user counter plus a total split
into 64 shards) ends with:

```text
Parallax report (local mode, 8 users)

== all calls ==
txs 8  clusters 8  largest cluster 1  conflict rate 0%  ideal speedup 8.00x
parallelism score: 1.00
no hot keys: no cross-user conflicts found

Overall parallelism score: 1.00
```

With 8 users and 64 shards there is usually no collision. Raise `--users` (or
shrink the shard count) and shard keys start to appear as hot keys: sharding
lowers contention, it does not remove it.

For your own contract, build it (`stellar contract build`), describe a few
typical calls in YAML and point `--wasm` at the result.

## CLI reference

```text
parallax local --wasm <FILE> --scenarios <FILE> [options]
```

| Option | Default | Meaning |
|---|---|---|
| `--wasm <FILE>` | required | Compiled contract |
| `--scenarios <FILE>` | required | Scenario YAML |
| `--users <N>` | `8` | Distinct synthetic users per call (at least 2) |
| `--format table\|json` | `table` | Output format |
| `--no-warmup` | off | Skip the round that creates per-user state before measuring |
| `--fail-under <SCORE>` | none | Exit 3 if the overall score is below `SCORE` (0.0 to 1.0) |

Exit codes: `0` success, `1` analysis error (bad scenario, failing call), `2`
command line usage error, `3` score below `--fail-under`.

RPC (`analyze`) and historical (`history`) modes are not implemented yet; see
[Limitations](#limitations).

## Scenario file

```yaml
constructor: ["$admin"]      # optional: arguments of __constructor
setup:                       # optional: run once, from the admin account, not analyzed
  - function: configure
    args: [10]
calls:                       # each is run once per user and analyzed
  - name: pay                # optional label, defaults to the function name
    function: transfer
    args: ["$user", "$peer", {i128: "1"}]
```

| Argument | Becomes |
|---|---|
| `"$user"` | the synthetic user making the call (also the transaction source) |
| `"$peer"` | a recipient account paired with that user; it never sends |
| `"$admin"` | one fixed admin address |
| `5`, `true`, `abc`, `[..]` | `u32`, `bool`, `Symbol`, `Vec` |
| `{u32: 1}`, `{i32: -1}`, `{u64: 1}`, `{i64: 1}` | that integer type |
| `{u128: "1"}`, `{i128: "-1"}` | 128-bit integers, as strings |
| `{symbol: a}`, `{string: "text"}`, `{bytes: "00ff"}`, `{bool: true}` | that type |
| `{address: "G..."}` or `{address: "C..."}` | a fixed address |

Structs and maps are not supported yet. Authorization is recorded automatically,
as in RPC simulation, so no signatures are needed.

`$peer` keeps recipients disjoint on purpose. To model everyone paying the same
account (a pool or fee collector), pass `"$admin"` or a fixed `{address: ...}`.

## How the numbers are computed

1. The contract is uploaded and created in an in-memory ledger, using the same
   host entry point as RPC simulation
   (`soroban-env-host` `invoke_host_function_in_recording_mode`).
2. Every call runs once per user (warm-up), then again per user while the
   footprints are recorded.
3. Two transactions of **different users** conflict if one has a key in its
   read-write set that the other has in either set. Read/read sharing, such as the
   contract instance and code, never conflicts.
4. Connected components of that graph are the **clusters** that run sequentially.

| Metric | Definition |
|---|---|
| parallelism score | `1 - (largest_cluster - 1) / (txs - 1)`; 1.00 is fully parallel, 0.00 is one cluster |
| conflict rate | conflicting pairs / pairs of different users' transactions |
| ideal speedup | `txs / largest_cluster` |
| WRITE% | share of transactions that write the key |
| CONFLICT% | share of conflicting pairs the key takes part in causing; can sum above 100% |

With more than one call, you get a section per call plus an `all calls` section.
The overall score, and `--fail-under`, use `all calls`.

## JSON output

`--format json` prints `schema_version` (currently `1`), `mode`, `users`,
`parallelism_score`, `batches` (each with `name`, `tx_count`, `clusters`,
`largest_cluster`, `conflict_rate`, `parallelism_score`, `ideal_speedup`,
`hot_keys`) and `advice` (`pattern`, `key`, `functions`, `message`,
`suggestion`). Rates and scores are fractions from 0 to 1; `*_pct` fields are 0
to 100.

## Patterns detected

| Pattern | Trigger |
|---|---|
| `instance-write` | a call writes the contract instance entry |
| `global-key-write` | one key is written by two or more users |
| `shared-read-write` | a key is written by one user and read by others |

## Examples

| Contract | Scenario | Shows |
|---|---|---|
| [`bad-counter`](examples/bad-counter/src/lib.rs) | `examples/scenarios.yaml` | instance writes serialize every call |
| [`good-counter`](examples/good-counter/src/lib.rs) | `examples/scenarios.yaml` | per-user keys and sharded totals |
| [`fee-token`](examples/fee-token/src/lib.rs) | `examples/fee-token.yaml` | `transfer` is parallel, `mint` is not because of `TotalSupply` |

## Library use

The CLI is a thin wrapper over the `parallax` library:
`Scenario::from_yaml`, `source::local::record` (returns one footprint per
transaction) and `report::build`. The API is not stable yet.

## Compatibility

| Component | Version |
|---|---|
| Soroban host | `soroban-env-host` 30.0.1, ledger protocol 30 |
| Example contracts | `soroban-sdk` 30.0.0, `wasm32v1-none` |
| Networks | none needed |

## Limitations

- **Local mode only.** No RPC simulation of deployed contracts and no historical
  ledger analysis.
- **One contract.** The scenario cannot deploy a second contract or a Stellar
  Asset Contract, so contracts that call a token or another contract cannot be
  analyzed yet.
- **Fresh, synthetic state.** State comes only from the constructor, setup and
  warm-up. Footprints that depend on real on-chain data can differ.
- **Footprints are recorded one call after another**, each seeing the previous
  writes.
- **Stages are not modelled.** CAP-0063 lets a scheduler split transactions into
  sequential stages, so a key with one writer and many readers gets a lower score
  here than a staged schedule would give it.
- Every transaction is weighted equally (no CPU instruction weighting), and the
  network limit on clusters per stage is ignored. The score is a relative design
  signal, not a throughput prediction.
- Same-user transactions never count as conflicting.
- No testnet run is part of this repository: local mode does not use a network.

## Security

Parallax does not sign or send transactions and needs no secrets. Analyzed Wasm
runs inside the Soroban host. See [SECURITY.md](SECURITY.md).

## Related projects

[soroban-footprint-conflict](https://github.com/ClusterLatch/soroban-footprint-conflict)
analyzes the footprints of a batch of transaction envelopes you supply. Parallax
produces footprints by running contract Wasm against a scenario.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the open tasks in
[docs/wave-issues.md](docs/wave-issues.md). Changes are listed in
[CHANGELOG.md](CHANGELOG.md).

## Maintainer

[@helloworld1-star](https://github.com/helloworld1-star)

## Contributors

[![Contributors](https://contrib.rocks/image?repo=helloworld1-star/parallax)](https://github.com/helloworld1-star/parallax/graphs/contributors)

## License

[Apache-2.0](LICENSE)
