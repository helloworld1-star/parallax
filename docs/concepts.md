# Concepts and worked numbers

## Footprints and conflicts

A footprint has two lists: `read_only` and `read_write`.

| Transaction A | Transaction B | Conflict |
|---|---|---|
| reads `K` | reads `K` | no |
| writes `K` | reads `K` | yes |
| writes `K` | writes `K` | yes |

The contract instance and code entries appear in every call's footprint. They
cause no conflict while they are only read.

## Clusters

Draw one node per transaction and an edge between each conflicting pair. Each
connected group is a **cluster** and is applied sequentially. Conflicts are
transitive: if A conflicts with B and B with C, all three share a cluster even
when A and C touch no common key.

## The numbers

| Metric | Formula |
|---|---|
| parallelism score | `1 - (largest_cluster - 1) / (txs - 1)` |
| conflict rate | conflicting pairs / pairs from different users |
| ideal speedup | `txs / largest_cluster` |

### Eight users, one shared key

Every transaction writes the same key.

* pairs: 8 x 7 / 2 = 28, all conflicting, so conflict rate 100%
* largest cluster 8
* score `1 - 7/7` = 0.00
* ideal speedup 8 / 8 = 1.00x

### Eight users, four share a key

* conflicting pairs: 4 x 3 / 2 = 6 of 28, so conflict rate 21%
* largest cluster 4
* score `1 - 3/7` = 0.57
* ideal speedup 8 / 4 = 2.00x

### Two functions, one hot

The `fee-token` example runs `mint` and `transfer` for 8 users each, 16
transactions. Only `mint` writes `TotalSupply`.

| Batch | Txs | Largest cluster | Score | Ideal speedup |
|---|---|---|---|---|
| `mint` | 8 | 8 | 0.00 | 1.00x |
| `transfer` | 8 | 1 | 1.00 | 8.00x |
| all calls | 16 | 8 | 0.53 | 2.00x |

## Sharding

The `good-counter` example keeps one counter per user and splits the total into
64 shards chosen from the address. Two users conflict only when they land in the
same shard. More concurrent users means more collisions, so sharding lowers
contention without removing it.

## What the model leaves out

* **Stages.** CAP-0063 can place transactions in sequential stages, so one writer
  and many readers may execute faster than a single cluster suggests.
* **Cluster limit and cost.** `ideal speedup` assumes unlimited threads and equal
  cost per transaction. The network caps the number of clusters per stage.
* **Same user.** Transactions of one synthetic user never form edges.

The score compares designs of a contract. It does not predict throughput.

## Project Thruput

[Project Thruput](https://stellar.org/blog/foundation-news/introducing-stellar-project-thruput)
is a separate SDF technology preview on FutureNet with its own execution model,
where compatible changes to shared state are merged. Parallax models the
footprint rules of CAP-0063, not Project Thruput.
