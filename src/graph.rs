//! Conflict graph and clustering.
//!
//! Semantics (simplified from CAP-0063): two transactions conflict when one of
//! them writes a ledger key that the other reads or writes. Read-only/read-only
//! sharing never conflicts. Connected components of the conflict graph are the
//! clusters that stellar-core must run sequentially; different clusters can run
//! in parallel. Simplifications: every transaction costs the same, the network's
//! `ledgerMaxDependentTxClusters` limit is ignored, transactions of the same
//! synthetic user never form edges, and CAP-0063 *stages* are not modelled. A
//! scheduler may place a writer and its readers in different stages and still
//! run the readers together, so one-writer/many-reader keys score lower than
//! under a staged schedule.

use crate::footprint::TxFootprint;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Serialize)]
pub struct Edge {
    pub a: usize,
    pub b: usize,
    /// Indices into [`Analysis::keys`] that cause this edge.
    pub keys: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    pub tx_count: usize,
    /// Every key that causes at least one conflict, as key ids.
    pub keys: Vec<String>,
    pub edges: Vec<Edge>,
    /// Clusters as lists of transaction indices, largest first.
    pub clusters: Vec<Vec<usize>>,
    pub largest_cluster: usize,
    /// Conflicting pairs divided by cross-user pairs (0.0 to 1.0).
    pub conflict_rate: f64,
    /// `1 - (largest_cluster - 1) / (tx_count - 1)`. 1.0 means fully parallel,
    /// 0.0 means every transaction is in one cluster.
    pub parallelism_score: f64,
    /// `tx_count / largest_cluster`: ideal speedup with unlimited threads.
    pub ideal_speedup: f64,
}

struct Dsu(Vec<usize>);

impl Dsu {
    fn find(&mut self, x: usize) -> usize {
        let mut r = x;
        while self.0[r] != r {
            r = self.0[r];
        }
        let mut c = x;
        while self.0[c] != r {
            let n = self.0[c];
            self.0[c] = r;
            c = n;
        }
        r
    }
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.0[ra] = rb;
        }
    }
}

pub fn analyze(txs: &[TxFootprint]) -> Analysis {
    let n = txs.len();
    // key id -> (writers, readers)
    let mut index: BTreeMap<&str, (Vec<usize>, Vec<usize>)> = BTreeMap::new();
    for (i, t) in txs.iter().enumerate() {
        for k in &t.read_write {
            index.entry(&k.id).or_default().0.push(i);
        }
        for k in &t.read_only {
            // A key listed as both is a write.
            if !t.writes(&k.id) {
                index.entry(&k.id).or_default().1.push(i);
            }
        }
    }

    let mut pair_keys: BTreeMap<(usize, usize), BTreeSet<usize>> = BTreeMap::new();
    let mut key_ids: Vec<String> = Vec::new();
    let mut key_pos: HashMap<&str, usize> = HashMap::new();
    for (id, (writers, readers)) in &index {
        let mut cause = |a: usize, b: usize| {
            if a == b || txs[a].user == txs[b].user {
                return;
            }
            let pos = *key_pos.entry(id).or_insert_with(|| {
                key_ids.push(id.to_string());
                key_ids.len() - 1
            });
            pair_keys
                .entry((a.min(b), a.max(b)))
                .or_default()
                .insert(pos);
        };
        for (wi, &w) in writers.iter().enumerate() {
            for &w2 in &writers[wi + 1..] {
                cause(w, w2);
            }
            for &r in readers {
                cause(w, r);
            }
        }
    }

    let mut dsu = Dsu((0..n).collect());
    let mut edges = Vec::with_capacity(pair_keys.len());
    for ((a, b), keys) in pair_keys {
        dsu.union(a, b);
        edges.push(Edge {
            a,
            b,
            keys: keys.into_iter().collect(),
        });
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        let r = dsu.find(i);
        groups.entry(r).or_default().push(i);
    }
    let mut clusters: Vec<Vec<usize>> = groups.into_values().collect();
    clusters.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));
    let largest = clusters.first().map_or(0, Vec::len);

    let total_pairs = n * n.saturating_sub(1) / 2;
    let mut per_user: HashMap<usize, usize> = HashMap::new();
    for t in txs {
        *per_user.entry(t.user).or_default() += 1;
    }
    let same_user_pairs: usize = per_user.values().map(|c| c * (c - 1) / 2).sum();
    let cross = total_pairs - same_user_pairs;
    let conflict_rate = if cross == 0 {
        0.0
    } else {
        edges.len() as f64 / cross as f64
    };
    let parallelism_score = if n <= 1 {
        1.0
    } else {
        1.0 - (largest as f64 - 1.0) / (n as f64 - 1.0)
    };
    let ideal_speedup = if largest == 0 {
        1.0
    } else {
        n as f64 / largest as f64
    };

    Analysis {
        tx_count: n,
        keys: key_ids,
        edges,
        clusters,
        largest_cluster: largest,
        conflict_rate,
        parallelism_score,
        ideal_speedup,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::footprint::{Key, KeyKind};

    fn key(id: &str) -> Key {
        Key {
            id: id.into(),
            kind: KeyKind::Persistent,
            display: id.into(),
        }
    }
    fn tx(user: usize, ro: &[&str], rw: &[&str]) -> TxFootprint {
        TxFootprint {
            label: "f".into(),
            user,
            read_only: ro.iter().map(|k| key(k)).collect(),
            read_write: rw.iter().map(|k| key(k)).collect(),
        }
    }

    #[test]
    fn read_read_does_not_conflict() {
        let a = analyze(&[
            tx(0, &["code", "inst"], &["u0"]),
            tx(1, &["code", "inst"], &["u1"]),
        ]);
        assert!(a.edges.is_empty());
        assert_eq!(a.largest_cluster, 1);
        assert_eq!(a.parallelism_score, 1.0);
        assert_eq!(a.ideal_speedup, 2.0);
    }

    #[test]
    fn write_write_conflicts_and_clusters() {
        let txs = [
            tx(0, &[], &["g"]),
            tx(1, &[], &["g"]),
            tx(2, &[], &["g"]),
            tx(3, &[], &["solo"]),
        ];
        let a = analyze(&txs);
        assert_eq!(a.edges.len(), 3);
        assert_eq!(a.largest_cluster, 3);
        assert_eq!(a.clusters.len(), 2);
        assert!((a.parallelism_score - (1.0 - 2.0 / 3.0)).abs() < 1e-9);
        assert!((a.conflict_rate - 0.5).abs() < 1e-9);
    }

    #[test]
    fn write_read_conflicts() {
        let a = analyze(&[tx(0, &["cfg"], &[]), tx(1, &[], &["cfg"])]);
        assert_eq!(a.edges.len(), 1);
        assert_eq!(a.parallelism_score, 0.0);
    }

    #[test]
    fn same_user_never_conflicts() {
        let a = analyze(&[tx(0, &[], &["g"]), tx(0, &[], &["g"])]);
        assert!(a.edges.is_empty());
    }

    #[test]
    fn transitive_chain_forms_one_cluster() {
        let a = analyze(&[
            tx(0, &[], &["x"]),
            tx(1, &[], &["x", "y"]),
            tx(2, &[], &["y"]),
        ]);
        assert_eq!(a.largest_cluster, 3);
    }
}
