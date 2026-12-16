# Report and metrics

## Batches

With more than one call you get one batch per call and an `all calls` batch. The
overall score and `--fail-under` use `all calls`.

## JSON

`--format json` prints:

| Field | Meaning |
|---|---|
| `schema_version` | currently `1` |
| `mode` | `local` |
| `users` | synthetic users per call |
| `parallelism_score` | score of the `all calls` batch |
| `batches[]` | `name`, `tx_count`, `clusters`, `largest_cluster`, `conflict_rate`, `parallelism_score`, `ideal_speedup`, `hot_keys[]` |
| `batches[].hot_keys[]` | `key` (`id`, `kind`, `display`), `writers`, `writer_users`, `readers`, `write_pct`, `conflict_edges`, `conflict_pct`, `written_by[]` |
| `advice[]` | `pattern`, `key`, `functions`, `message`, `suggestion` |

Scores and rates run from 0 to 1. Fields ending in `_pct` run from 0 to 100.
`key.id` is the hex XDR of the ledger key. `key.kind` is `instance`,
`persistent`, `temporary`, `contract_code`, `account`, `trustline` or `other`.

## Patterns

| Pattern | Trigger |
|---|---|
| `instance-write` | a call writes the contract instance entry and that causes a conflict |
| `global-key-write` | one key is written by two or more users |
| `shared-read-write` | a key is written by one user and read by others |

Advice is derived from the `all calls` batch.
