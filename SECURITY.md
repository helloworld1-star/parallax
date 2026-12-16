# Security

## Reporting

Report vulnerabilities privately through GitHub's "Report a vulnerability"
button on this repository's Security tab. Do not open a public issue.

## Scope

- Parallax is an offline analysis tool. It does not sign or send transactions,
  open network connections or read private keys.
- Contract Wasm you analyze is executed inside the Soroban host
  (`soroban-env-host`) with its default budget, not as native code.
- The report is advisory. A high score does not mean a contract is safe or
  correct, and sharding storage can introduce bugs of its own.
- The example contracts exist to show conflict patterns. They are not audited
  and must not be deployed with real value.
