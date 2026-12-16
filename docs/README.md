# Parallax

Parallax is a command line tool and Rust library that finds the storage keys
which make a Soroban contract's transactions run one after another instead of in
parallel.

## The problem

Since Protocol 23
([CAP-0063](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0063.md))
validators schedule Soroban transactions into clusters that can be applied on
separate threads. Every transaction declares a *footprint*: the ledger keys it
reads and the keys it writes. Two transactions conflict when one writes a key
that the other reads or writes, and conflicting transactions cannot run at the
same time.

A counter in instance storage or a global `TotalSupply` written on every call is
enough to put all of a contract's users into one cluster. The
[Stellar storage strategies guide](https://developers.stellar.org/docs/build/guides/storage/storage-strategies)
lists a limit of 3 dependent transaction clusters on Mainnet (checked December
2026). Network settings change; `stellar network settings` shows current values.

## What Parallax does

1. Runs your compiled contract in an in-memory Soroban host for many synthetic
   users.
2. Records the footprint of every call.
3. Builds the conflict graph between users.
4. Reports the clusters, the hot keys, a parallelism score and suggestions.

It runs offline and needs no RPC endpoint, keys or funds.

## Current scope

Local analysis of one contract at a time. Analysis through Stellar RPC, analysis
of past ledgers and multi-contract scenarios are open
[Wave issues](wave-issues.md).

## Start here

* [Concepts and worked numbers](concepts.md)
* [Guide for contract developers](guides/contract-developers.md)
* [Setup and environment](developer/setup.md)
