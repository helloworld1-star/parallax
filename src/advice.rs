//! Pattern detectors and fix suggestions.

use crate::footprint::KeyKind;
use crate::hot::HotKey;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Advice {
    /// `instance-write`, `global-key-write` or `shared-read-write`.
    pub pattern: String,
    pub key: String,
    pub functions: Vec<String>,
    pub message: String,
    pub suggestion: String,
}

pub fn detect(hot: &[HotKey]) -> Vec<Advice> {
    hot.iter()
        .filter_map(|h| {
            let fns = h.written_by.join(", ");
            match h.key.kind {
                KeyKind::Instance if h.writers > 0 => Some(Advice {
                    pattern: "instance-write".into(),
                    key: h.key.display.clone(),
                    functions: h.written_by.clone(),
                    message: format!(
                        "Instance storage is written by {fns} ({} of the transactions). Instance storage is a single ledger entry read by every call, so every call to the contract conflicts with these writes.",
                        h.writers
                    ),
                    suggestion: "Move mutable data out of instance storage into persistent or temporary keys scoped per user, and keep instance storage for rarely changed configuration.".into(),
                }),
                KeyKind::Persistent | KeyKind::Temporary if h.writer_users >= 2 => Some(Advice {
                    pattern: "global-key-write".into(),
                    key: h.key.display.clone(),
                    functions: h.written_by.clone(),
                    message: format!(
                        "Key `{}` is written by {} different users in {fns}. A shared key serializes those calls.",
                        h.key.display, h.writer_users
                    ),
                    suggestion: "Shard the value into N buckets selected by user (for example a hash of the address modulo N) and aggregate on read, or keep a per-user value and compute totals off-chain. If this key is already a shard, use more shards.".into(),
                }),
                KeyKind::Persistent | KeyKind::Temporary | KeyKind::Account | KeyKind::Trustline
                    if h.writers > 0 && h.readers > 0 =>
                {
                    Some(Advice {
                        pattern: "shared-read-write".into(),
                        key: h.key.display.clone(),
                        functions: h.written_by.clone(),
                        message: format!(
                            "Key `{}` is written by {fns} and read by {} other transactions, which cannot run at the same time as the write.",
                            h.key.display, h.readers
                        ),
                        suggestion: "Avoid writing shared configuration or pool state in hot paths; write it in a rare admin call or split it into per-user keys.".into(),
                    })
                }
                _ if h.writers >= 2 => Some(Advice {
                    pattern: "global-key-write".into(),
                    key: h.key.display.clone(),
                    functions: h.written_by.clone(),
                    message: format!("Key `{}` is written by {} transactions.", h.key.display, h.writers),
                    suggestion: "Avoid writing a shared account or trustline in every call; for pool accounts consider per-user accounting.".into(),
                }),
                _ => None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::footprint::Key;

    fn hot(kind: KeyKind, writers: usize, readers: usize) -> HotKey {
        HotKey {
            key: Key {
                id: "00".into(),
                kind,
                display: "k".into(),
            },
            writers,
            writer_users: writers,
            readers,
            write_pct: 0.0,
            conflict_edges: 1,
            conflict_pct: 100.0,
            written_by: vec!["f".into()],
        }
    }

    #[test]
    fn classifies_patterns() {
        let patterns: Vec<_> = detect(&[
            hot(KeyKind::Instance, 4, 0),
            hot(KeyKind::Persistent, 3, 0),
            hot(KeyKind::Temporary, 1, 3),
            hot(KeyKind::Account, 2, 0),
        ])
        .into_iter()
        .map(|a| a.pattern)
        .collect();
        assert_eq!(
            patterns,
            [
                "instance-write",
                "global-key-write",
                "shared-read-write",
                "global-key-write"
            ]
        );
    }
}
