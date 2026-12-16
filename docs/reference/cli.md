# Command line

```text
parallax local --wasm <FILE> --scenarios <FILE> [options]
```

| Option | Default | Meaning |
|---|---|---|
| `--wasm <FILE>` | required | Compiled contract |
| `--scenarios <FILE>` | required | Scenario YAML |
| `--users <N>` | `8` | Distinct synthetic users per call, at least 2 |
| `--format table\|json` | `table` | Output format |
| `--no-warmup` | off | Skip the round that creates per-user state before measuring |
| `--fail-under <SCORE>` | none | Exit 3 if the overall score is below `SCORE` (0.0 to 1.0) |

| Exit code | Meaning |
|---|---|
| 0 | Success |
| 1 | Analysis error, such as a bad scenario or a failing call |
| 2 | Command line usage error |
| 3 | Score below `--fail-under` |

## Warm-up

By default every call runs once per user before footprints are recorded, so
entries that are created on first use already exist. Use `--no-warmup` for calls
that cannot run twice.
