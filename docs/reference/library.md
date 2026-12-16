# Rust library

The command line tool is a thin wrapper over the `parallax` crate. The crate is
not published and its API may change.

```rust
use parallax::{report, scenario::Scenario, source::local};

fn main() -> anyhow::Result<()> {
    let wasm = std::fs::read("contract.wasm")?;
    let scenario = Scenario::from_yaml(&std::fs::read_to_string("parallax.yaml")?)?;
    // users = 8, warm-up enabled
    let footprints = local::record(&wasm, &scenario, 8, true)?;
    let report = report::build("local", 8, &footprints);
    println!("{}", report::to_table(&report));
    Ok(())
}
```

| Module | Contents |
|---|---|
| `scenario` | YAML parsing and synthetic accounts |
| `source::local` | `record` and `LocalLedger` (deploy and call) |
| `footprint` | `TxFootprint`, `Key`, key decoding |
| `graph` | `analyze`: conflict edges and clusters |
| `hot` | hot key ranking |
| `advice` | pattern detectors |
| `report` | `build`, `to_table`, `to_json` |
