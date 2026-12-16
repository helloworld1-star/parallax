# Architecture

```text
scenario.yaml + contract.wasm
        |
   scenario        parse calls, create synthetic accounts
        |
 source::local     deploy and run calls in the Soroban host (recording mode)
        |
   footprint       decode read-only and read-write keys
        |
     graph         conflict edges and clusters
        |
   hot, advice     rank keys and match patterns
        |
     report        table or JSON
```

`source::local` calls `invoke_host_function_in_recording_mode` from
`soroban-env-host` against an in-memory ledger, and applies each call's ledger
changes so later calls see them. The ledger runs protocol 30. Recording is
sequential: each call sees the writes of the calls before it.

A new footprint source only needs to produce `TxFootprint` values. Everything
after that step is shared.
