# Guide for contract developers

## 1. Build your contract

```sh
stellar contract build
```

`soroban-sdk` 30 needs stellar-cli 30 or newer. Parallax runs protocol 30.

## 2. Describe typical calls

```yaml
constructor: ["$admin"]
calls:
  - function: mint
    args: ["$user", {i128: "100"}]
  - function: transfer
    args: ["$user", "$peer", {i128: "1"}]
```

`$user` is a different account for each synthetic user. `$peer` is a recipient
paired with that user. See [Scenario files](../reference/scenario.md).

## 3. Run

```sh
parallax local --wasm path/to/contract.wasm --scenarios parallax.yaml
```

## 4. Act on the hot keys

| What you see | What to try |
|---|---|
| `instance-write` | Move changing data to persistent or temporary keys. Keep instance storage for rarely changed configuration. |
| `global-key-write` | Split the value into shards chosen by user, or keep per-user values and total them on read or off chain. |
| `shared-read-write` | Move the write to a rare admin call, or split the state per user. |

Sharding adds reads when you aggregate, so check resource costs after a change.

## 5. Model shared recipients

`$peer` keeps recipients separate. To test a pool or fee collector that everyone
pays, pass `"$admin"` or a fixed `{address: ...}` as the recipient.

## Raise the user count

```sh
parallax local --wasm contract.wasm --scenarios parallax.yaml --users 64
```

More users reveal collisions between shards.
