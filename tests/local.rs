//! End to end: real contract Wasm run by the Soroban host in recording mode.

mod common;

use common::{repo_path, wasm_path};
use parallax::footprint::{KeyKind, TxFootprint};
use parallax::report::{self, Report};
use parallax::scenario::Scenario;
use parallax::source::local;

const USERS: usize = 8;

fn record(example: &str, scenario: &str) -> Vec<TxFootprint> {
    let wasm = std::fs::read(wasm_path(example)).unwrap();
    let text = std::fs::read_to_string(repo_path(scenario)).unwrap();
    let scenario = Scenario::from_yaml(&text).unwrap();
    local::record(&wasm, &scenario, USERS, true).unwrap()
}

fn analyze(example: &str, scenario: &str) -> Report {
    report::build("local", USERS, &record(example, scenario))
}

#[test]
fn bad_counter_is_fully_serialized_by_instance_writes() {
    let txs = record("bad-counter", "examples/scenarios.yaml");
    assert!(txs
        .iter()
        .all(|t| t.read_write.iter().any(|k| k.kind == KeyKind::Instance)));

    let r = report::build("local", USERS, &txs);
    assert_eq!(r.parallelism_score, 0.0);
    assert_eq!(r.batches[0].largest_cluster, USERS);
    assert_eq!(r.batches[0].hot_keys[0].key.kind, KeyKind::Instance);
    assert_eq!(r.batches[0].hot_keys[0].conflict_pct, 100.0);
    assert_eq!(r.advice[0].pattern, "instance-write");
}

#[test]
fn good_counter_scores_far_higher() {
    let txs = record("good-counter", "examples/scenarios.yaml");
    // Instance and code are shared by every call but only read.
    assert!(txs.iter().all(|t| {
        t.read_only.iter().any(|k| k.kind == KeyKind::Instance)
            && t.read_only.iter().any(|k| k.kind == KeyKind::ContractCode)
            && !t.read_write.iter().any(|k| k.kind == KeyKind::Instance)
    }));

    // Only shard collisions can conflict, so at least most users stay apart.
    let r = report::build("local", USERS, &txs);
    assert!(r.parallelism_score > 0.7, "score {}", r.parallelism_score);
    assert!(r.batches[0]
        .hot_keys
        .iter()
        .all(|h| h.key.display.starts_with("Shard(")));
}

#[test]
fn fee_token_separates_mint_from_transfer() {
    // Also covers constructor arguments and repeated non-source (admin) auth.
    let r = analyze("fee-token", "examples/fee-token.yaml");
    let batch = |name: &str| r.batches.iter().find(|b| b.name == name).unwrap();

    let mint = batch("mint");
    assert_eq!(mint.parallelism_score, 0.0);
    assert_eq!(mint.hot_keys.len(), 1);
    assert_eq!(mint.hot_keys[0].key.display, "TotalSupply");

    let transfer = batch("transfer");
    assert_eq!(transfer.parallelism_score, 1.0);
    assert!(transfer.hot_keys.is_empty());

    assert!(r
        .advice
        .iter()
        .any(|a| a.pattern == "global-key-write" && a.key == "TotalSupply"));
}

#[test]
fn recording_is_deterministic() {
    let a = analyze("good-counter", "examples/scenarios.yaml");
    let b = analyze("good-counter", "examples/scenarios.yaml");
    assert_eq!(report::to_json(&a), report::to_json(&b));
}

#[test]
fn failing_call_is_reported_not_scored() {
    let wasm = std::fs::read(wasm_path("fee-token")).unwrap();
    let scenario = Scenario::from_yaml(
        "constructor: ['$admin']\ncalls:\n  - function: transfer\n    args: ['$user', '$peer', {i128: '1'}]\n",
    )
    .unwrap();
    let err = local::record(&wasm, &scenario, USERS, true).unwrap_err();
    assert!(format!("{err:#}").contains("calling `transfer` as user 0"));
}

#[test]
fn missing_constructor_arguments_fail_clearly() {
    let wasm = std::fs::read(wasm_path("fee-token")).unwrap();
    let scenario = Scenario::from_yaml("calls:\n  - function: mint\n").unwrap();
    let err = local::record(&wasm, &scenario, USERS, true).unwrap_err();
    assert!(format!("{err:#}").contains("constructor"));
}
