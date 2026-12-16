//! The `parallax` binary: output formats and exit codes.

mod common;

use common::{repo_path, wasm_path};
use std::process::{Command, Output};

fn run(example: &str, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_parallax"))
        .arg("local")
        .arg("--wasm")
        .arg(wasm_path(example))
        .arg("--scenarios")
        .arg(repo_path("examples/scenarios.yaml"))
        .args(extra)
        .output()
        .unwrap()
}

#[test]
fn table_output() {
    let out = run("bad-counter", &[]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("instance-write"), "{text}");
    assert!(text.contains("Overall parallelism score: 0.00"), "{text}");
}

#[test]
fn json_output() {
    let out = run("bad-counter", &["--format", "json", "--users", "4"]);
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["schema_version"], 1);
    assert_eq!(json["users"], 4);
    assert_eq!(json["batches"][0]["largest_cluster"], 4);
}

#[test]
fn fail_under_sets_exit_code() {
    assert_eq!(
        run("bad-counter", &["--fail-under", "0.5"]).status.code(),
        Some(3)
    );
    assert_eq!(
        run("good-counter", &["--fail-under", "0.5"]).status.code(),
        Some(0)
    );
}

#[test]
fn errors_exit_with_one_or_usage() {
    assert_eq!(run("bad-counter", &["--users", "1"]).status.code(), Some(1));
    // clap rejects an out-of-range threshold with its usage exit code.
    assert_eq!(
        run("bad-counter", &["--fail-under", "1.5"]).status.code(),
        Some(2)
    );
}
