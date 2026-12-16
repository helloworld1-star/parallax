//! Hot key ranking.

use crate::footprint::{Key, TxFootprint};
use crate::graph::Analysis;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize)]
pub struct HotKey {
    pub key: Key,
    /// Transactions that write the key.
    pub writers: usize,
    /// Distinct users whose transactions write the key.
    pub writer_users: usize,
    /// Transactions that only read the key.
    pub readers: usize,
    /// Percent of transactions that write the key.
    pub write_pct: f64,
    /// Conflict edges this key causes.
    pub conflict_edges: usize,
    /// Percent of all conflict edges this key causes. An edge caused by several
    /// keys counts for each, so the column can add up to more than 100.
    pub conflict_pct: f64,
    /// Distinct scenario call labels that write the key.
    pub written_by: Vec<String>,
}

/// Rank keys that cause at least one conflict, worst first.
pub fn rank(txs: &[TxFootprint], analysis: &Analysis) -> Vec<HotKey> {
    let mut counts = vec![0usize; analysis.keys.len()];
    for e in &analysis.edges {
        for &k in &e.keys {
            counts[k] += 1;
        }
    }
    let total_edges = analysis.edges.len().max(1) as f64;
    let mut out = Vec::new();
    for (pos, id) in analysis.keys.iter().enumerate() {
        let mut key: Option<&Key> = None;
        let (mut writers, mut readers) = (0, 0);
        let mut by: BTreeSet<&str> = BTreeSet::new();
        let mut users: BTreeSet<usize> = BTreeSet::new();
        for t in txs {
            if let Some(k) = t.read_write.iter().find(|k| &k.id == id) {
                key = Some(k);
                writers += 1;
                by.insert(&t.label);
                users.insert(t.user);
            } else if let Some(k) = t.read_only.iter().find(|k| &k.id == id) {
                key = Some(k);
                readers += 1;
            }
        }
        let Some(key) = key else { continue };
        out.push(HotKey {
            key: key.clone(),
            writers,
            writer_users: users.len(),
            readers,
            write_pct: 100.0 * writers as f64 / txs.len().max(1) as f64,
            conflict_edges: counts[pos],
            conflict_pct: 100.0 * counts[pos] as f64 / total_edges,
            written_by: by.iter().map(|s| s.to_string()).collect(),
        });
    }
    out.sort_by(|a, b| {
        b.conflict_edges
            .cmp(&a.conflict_edges)
            .then_with(|| a.key.display.cmp(&b.key.display))
    });
    out
}
