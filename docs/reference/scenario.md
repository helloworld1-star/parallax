# Scenario files

```yaml
constructor: ["$admin"]      # optional: arguments of __constructor
setup:                       # optional: run once from the admin account, not analyzed
  - function: configure
    args: [10]
calls:                       # each runs once per user and is analyzed
  - name: pay                # optional label, defaults to the function name
    function: transfer
    args: ["$user", "$peer", {i128: "1"}]
```

`configure` is an illustration: use your contract's function names. Unknown
top-level or step fields are rejected, and call names must be unique.
`constructor` cannot use `$user` or `$peer`.

## Arguments

| Argument | Becomes |
|---|---|
| `"$user"` | the synthetic user making the call, also the transaction source |
| `"$peer"` | a recipient account paired with that user; it never sends |
| `"$admin"` | one fixed admin address |
| `5`, `true`, `abc`, `[..]` | `u32`, `bool`, `Symbol`, `Vec` |
| `{u32: 1}`, `{i32: -1}`, `{u64: 1}`, `{i64: 1}` | that integer type |
| `{u128: "1"}`, `{i128: "-1"}` | 128-bit integers, written as strings |
| `{symbol: a}`, `{string: "text"}`, `{bytes: "00ff"}`, `{bool: true}` | that type |
| `{address: "G..."}`, `{address: "C..."}` | a fixed address |

Structs and maps are not supported yet. Authorization is recorded automatically,
so no signatures are needed.
