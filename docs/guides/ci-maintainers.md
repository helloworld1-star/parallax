# Guide for CI maintainers

`--fail-under` turns the overall score into a gate. The process exits 3 when the
score is below the value.

```sh
parallax local --wasm contract.wasm --scenarios parallax.yaml --fail-under 0.7
```

## GitHub Actions step

```yaml
- name: Check parallelism
  run: |
    cargo install --git https://github.com/helloworld1-star/parallax --locked
    parallax local \
      --wasm target/wasm32v1-none/release/my_contract.wasm \
      --scenarios parallax.yaml --fail-under 0.7
```

The package is not on crates.io and there is no release tag yet, so pin a commit
with `--rev <sha>` for repeatable builds. This snippet is an example and has not
been run in a separate repository.

## Choosing a threshold

1. Run without `--fail-under` and read the current score.
2. Fix `--users` in the command. The score depends on it.
3. Set the threshold a little below the current score.

The overall score covers all calls in the scenario together, so keep one scenario
file per question you want to gate.

## Machine-readable output

```sh
parallax local --wasm contract.wasm --scenarios parallax.yaml --format json > parallax.json
```

See [Report and metrics](../reference/report.md).
