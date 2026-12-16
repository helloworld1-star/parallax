//! Report assembly and rendering.

use crate::advice::{self, Advice};
use crate::footprint::TxFootprint;
use crate::graph::{self, Analysis};
use crate::hot::{self, HotKey};
use serde::Serialize;
use std::fmt::Write;

/// Version of the JSON report layout. Bump it when a field changes meaning or is removed.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Serialize)]
pub struct Batch {
    pub name: String,
    pub tx_count: usize,
    pub clusters: usize,
    pub largest_cluster: usize,
    pub conflict_rate: f64,
    pub parallelism_score: f64,
    pub ideal_speedup: f64,
    pub hot_keys: Vec<HotKey>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub schema_version: u32,
    pub mode: String,
    pub users: usize,
    /// Score of the batch containing all calls.
    pub parallelism_score: f64,
    pub batches: Vec<Batch>,
    pub advice: Vec<Advice>,
}

fn batch(name: &str, txs: &[TxFootprint]) -> (Batch, Analysis) {
    let a = graph::analyze(txs);
    let hot_keys = hot::rank(txs, &a);
    (
        Batch {
            name: name.to_string(),
            tx_count: a.tx_count,
            clusters: a.clusters.len(),
            largest_cluster: a.largest_cluster,
            conflict_rate: a.conflict_rate,
            parallelism_score: a.parallelism_score,
            ideal_speedup: a.ideal_speedup,
            hot_keys,
        },
        a,
    )
}

/// Build a report from recorded footprints. One batch per call label plus an
/// `all calls` batch when there is more than one label.
pub fn build(mode: &str, users: usize, txs: &[TxFootprint]) -> Report {
    let mut labels: Vec<&str> = Vec::new();
    for t in txs {
        if !labels.contains(&t.label.as_str()) {
            labels.push(&t.label);
        }
    }
    let mut batches = Vec::new();
    if labels.len() > 1 {
        for l in &labels {
            let sub: Vec<_> = txs.iter().filter(|t| t.label == *l).cloned().collect();
            batches.push(batch(l, &sub).0);
        }
    }
    let (all, _) = batch("all calls", txs);
    let score = all.parallelism_score;
    let advice = advice::detect(&all.hot_keys);
    batches.push(all);
    Report {
        schema_version: SCHEMA_VERSION,
        mode: mode.to_string(),
        users,
        parallelism_score: score,
        batches,
        advice,
    }
}

pub fn to_json(r: &Report) -> String {
    serde_json::to_string_pretty(r).expect("report serializes")
}

pub fn to_table(r: &Report) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "Parallax report ({} mode, {} users)", r.mode, r.users);
    for b in &r.batches {
        let _ = writeln!(s, "\n== {} ==", b.name);
        let _ = writeln!(
            s,
            "txs {}  clusters {}  largest cluster {}  conflict rate {:.0}%  ideal speedup {:.2}x",
            b.tx_count,
            b.clusters,
            b.largest_cluster,
            b.conflict_rate * 100.0,
            b.ideal_speedup
        );
        let _ = writeln!(s, "parallelism score: {:.2}", b.parallelism_score);
        if b.hot_keys.is_empty() {
            let _ = writeln!(s, "no hot keys: no cross-user conflicts found");
            continue;
        }
        let _ = writeln!(
            s,
            "{:<28} {:<10} {:>7} {:>9} {:>10}",
            "KEY", "STORAGE", "WRITE%", "CONFLICT%", "WRITTEN BY"
        );
        for h in &b.hot_keys {
            let _ = writeln!(
                s,
                "{:<28} {:<10} {:>6.0}% {:>8.0}%  {}",
                truncate(&h.key.display, 28),
                h.key.kind.label(),
                h.write_pct,
                h.conflict_pct,
                h.written_by.join(", ")
            );
        }
    }
    if !r.advice.is_empty() {
        let _ = writeln!(s, "\nSuggestions");
        for a in &r.advice {
            let _ = writeln!(
                s,
                "- [{}] {}\n  Fix: {}",
                a.pattern, a.message, a.suggestion
            );
        }
    }
    let _ = writeln!(s, "\nOverall parallelism score: {:.2}", r.parallelism_score);
    s
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}...", s.chars().take(n - 3).collect::<String>())
    }
}
