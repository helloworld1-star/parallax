# Wave issues

Open tasks, each sized for one contributor in a one-week Wave sprint.
Points: Trivial 100, Medium 150, High 200.

Every task starts from the same setup and must keep CI green:

```sh
export STELLAR_CLI_VERSION=30.0.0
cargo build --manifest-path examples/Cargo.toml --target wasm32v1-none --release --locked
cargo test --locked
```

`scripts/create-issues.sh` turns each `## ` section of this page into a GitHub
issue, so keep the layout: a commit-style title, the `Complexity` and `Type`
lines, then `### Summary`, `### Acceptance Criteria` and `### Tech Stack`.

---

## feat(analyze): footprints from Stellar RPC simulation

- Complexity: High
- Type: feature

### Summary

Local mode runs a contract against synthetic state. Teams with a contract on
testnet also want footprints computed against its on-chain state.

Add `parallax analyze --contract C... --scenarios f.yaml --rpc-url URL`. Build an
unsigned `InvokeHostFunction` transaction per call and user, send it to
`simulateTransaction`, take the footprint from `transactionData` and reuse
`report::build`. Synthetic users do not exist on chain, so add a scenario field
listing existing `G...` addresses to use as `$user`. Nothing is signed or
submitted.

Affected files: `src/source/rpc.rs` (new), `src/source/mod.rs`, `src/main.rs`,
`src/footprint.rs`, `src/scenario.rs`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] Table and JSON output work and report `mode: "rpc"`.
- [ ] A simulation error names the call and the user.
- [ ] The RPC URL comes only from the flag; no URL is built into the library.
- [ ] Unit tests decode a real recorded response checked into `tests/fixtures/`.
- [ ] An opt-in test (`#[ignore]`) runs against testnet and its command is documented.

### Tech Stack

Rust, Stellar RPC `simulateTransaction`, `stellar-xdr` types from `soroban-env-host`.

## feat(history): analyze recent ledgers from getLedgers

- Complexity: High
- Type: feature

### Summary

Footprints of transactions that were really submitted show how much of a
contract's traffic had to run sequentially.

Add `parallax history --contract C... --ledgers N --rpc-url URL`. Page through
`getLedgers`, decode `LedgerCloseMeta`, take the declared footprint of every
Soroban transaction that invokes the contract, analyze each ledger separately
and aggregate. Use the transaction source account as the "user".

Affected files: `src/source/history.rs` (new), `src/source/mod.rs`,
`src/main.rs`, `src/graph.rs`, `src/report.rs`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] `LedgerCloseMetaV2` parallel phases (stages and clusters) are decoded.
- [ ] The report shows per-ledger and aggregate largest cluster and hot keys.
- [ ] A request outside the RPC retention window gives a clear error.
- [ ] Decoding is tested with a real ledger fixture.

### Tech Stack

Rust, Stellar RPC `getLedgers`, XDR `LedgerCloseMeta` (CAP-0063).

## feat(scenario): deploy several contracts and a Stellar Asset Contract

- Complexity: High
- Type: feature

### Summary

Most DeFi contracts call a token. A scenario currently deploys one contract.

Add a `contracts:` section that deploys extra Wasm files or a Stellar Asset
Contract (with its issuer and any classic ledger entries it needs), with
placeholders such as `$contract.token` usable in arguments. Hot keys of other
contracts must show which contract they belong to.

Affected files: `src/scenario.rs`, `src/source/local.rs`, `src/footprint.rs`,
`examples/`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] A new example that moves a token into a shared pool reports the pool balance as a hot key.
- [ ] Hot keys name the contract they belong to.
- [ ] Existing scenarios work unchanged.

### Tech Stack

Rust, `soroban-env-host` recording mode, Stellar Asset Contract, `soroban-sdk` examples.

## feat(graph): stage-aware scheduling estimate

- Complexity: Medium
- Type: feature

### Summary

The parallelism score treats a connected component as fully sequential.
CAP-0063 also has sequential *stages*, so one writer and many readers can take
two steps.

Add a second metric, `critical_path`, from a greedy staged schedule that honours
the conflict rule and an optional `--max-clusters` limit. Keep the existing
score unchanged.

Affected files: `src/graph.rs`, `src/report.rs`, `src/main.rs`,
`docs/reference/report.md`.

Test command: `cargo test --locked graph`

### Acceptance Criteria

- [ ] One writer plus seven readers gives a critical path of 2.
- [ ] Eight writers of one key give a critical path of 8.
- [ ] `--max-clusters` limits how many transactions run at once in a stage.
- [ ] The heuristic is documented.

### Tech Stack

Rust, graph scheduling, CAP-0063.

## feat(report): Markdown output for pull requests

- Complexity: Medium
- Type: feature

### Summary

Reviewers want the hot key table in the pull request, not only in a CI log.

Add `--format md` with the per-batch summary, hot key table and suggestions.
Escape pipes and backticks in key names.

Affected files: `src/report.rs`, `src/main.rs`, `tests/cli.rs`,
`docs/reference/cli.md`.

Test command: `cargo test --locked --test cli`

### Acceptance Criteria

- [ ] `--format md` prints GitHub-flavoured Markdown.
- [ ] A golden-file test covers the `fee-token` example.
- [ ] Key names containing `|` or a backtick do not break the table.
- [ ] README and CLI reference list the new format.

### Tech Stack

Rust, `clap`, Markdown.

## feat(footprint): name hot keys from the contract spec

- Complexity: Medium
- Type: feature

### Summary

Keys are printed from their raw `ScVal`. The Wasm's `contractspecv0` section
holds enum and struct names, so output could say `DataKey::Balance(GABC...)` and
show the fields of struct keys instead of `{...}`.

Affected files: `src/footprint.rs`, `src/source/local.rs`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] `fee-token` keys print with their enum name.
- [ ] A key that matches no type, or several types, keeps the current formatting.
- [ ] Struct keys show their fields.

### Tech Stack

Rust, XDR `ScSpecEntry`.

## feat(scenario): struct and map arguments

- Complexity: Medium
- Type: feature

### Summary

Functions that take a `#[contracttype]` struct cannot be called from a scenario.

Add a `{map: {field: value}}` form that produces a sorted `ScVal::Map` with
`Symbol` keys and allows placeholders inside. Cover tagged enum variants with the
existing list syntax and document it.

Affected files: `src/scenario.rs`, `examples/`, `docs/reference/scenario.md`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] Unit tests cover key ordering and nested placeholders.
- [ ] One integration test calls an example function that takes a struct.
- [ ] The scenario reference documents the form.

### Tech Stack

Rust, `serde_yaml_ng`, XDR `ScVal`.

## test(report): publish and check a JSON Schema for the report

- Complexity: Trivial
- Type: test

### Summary

CI integrations need a machine-checkable description of `--format json`.

Add `docs/report.schema.json` for `schema_version` 1 and validate real CLI output
against it.

Affected files: `docs/report.schema.json` (new), `tests/cli.rs`,
`docs/reference/report.md`.

Test command: `cargo test --locked --test cli`

### Acceptance Criteria

- [ ] A test validates real CLI output against the schema.
- [ ] The test fails if a field is added without updating the schema.

### Tech Stack

Rust, JSON Schema.

## feat(cli): ignore expected hot keys with --ignore-key

- Complexity: Trivial
- Type: feature

### Summary

Some shared writes are intentional and should not keep failing `--fail-under`.

Add a repeatable `--ignore-key <DISPLAY>` option that removes matching keys from
the footprints before analysis and lists what was ignored in both output formats.

Affected files: `src/main.rs`, `src/report.rs`, `docs/reference/cli.md`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] Ignoring `TotalSupply` on `fee-token` gives an overall score of 1.00.
- [ ] A name that matches no key produces a warning on stderr.
- [ ] Table and JSON output list the ignored keys.

### Tech Stack

Rust, `clap`.

## ci(examples): build example contracts with stellar-cli 30

- Complexity: Trivial
- Type: ci

### Summary

`soroban-sdk` 30 expects its Wasm to be built by stellar-cli 30 or newer. CI
currently builds the examples with `cargo` and sets `STELLAR_CLI_VERSION`, which
passes the SDK's version check but skips the CLI's contract spec processing.

Install a pinned stellar-cli release in CI, build the examples with
`stellar contract build`, and keep the `cargo` route documented.

Affected files: `.github/workflows/ci.yml`, `tests/common/mod.rs`,
`docs/developer/setup.md`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] CI installs an exact stellar-cli version and verifies what it downloads.
- [ ] Examples are built with `stellar contract build` and the integration tests use that output.
- [ ] `STELLAR_CLI_VERSION` is no longer set by the workflow.

### Tech Stack

GitHub Actions, stellar-cli, `soroban-sdk`.
