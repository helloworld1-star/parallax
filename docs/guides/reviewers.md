# Guide for reviewers and auditors

## Reading a report

* Start with the `all calls` batch, then compare the per-call batches.
* The hot key table lists only keys that cause at least one conflict.
* `WRITE%` is the share of transactions writing the key.
* `CONFLICT%` is the share of conflicting pairs the key contributes to. A pair can
  have several keys, so the column can add up to more than 100.

## Questions to ask

* Do the scenario's calls match how the contract is used?
* Are shared recipients modelled with a fixed address where they exist?
* Was `--users` large enough to show shard collisions?
* Does a call depend on on-chain data that a fresh local ledger does not have?

## What a report does not tell you

A high score says the recorded footprints rarely overlap. It says nothing about
correctness or security, and it is not a throughput forecast. See the model
limits in [Concepts](../concepts.md#what-the-model-leaves-out).
