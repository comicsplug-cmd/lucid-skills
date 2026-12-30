//! Lucid v1 CLI tests. Every command output is parsed back as textproto.

use lucid_core::textproto::Record;
use std::path::PathBuf;
use std::process::Command;

fn bin_path() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_lucid"))
}

fn frameworks_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .expect("runtime/cli is two levels below repo root")
        .join("frameworks")
}

fn run(args: &[&str]) -> (String, String, bool) {
    let out = Command::new(bin_path())
        .args(args)
        .output()
        .expect("failed to run lucid");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.success(),
    )
}

#[test]
fn help_is_machine_readable_and_lists_commands() {
    let (stdout, _, ok) = run(&["--help"]);
    assert!(ok);
    let r = Record::parse(&stdout).expect("help must be textproto");
    assert!(r.fields.len() >= 9);
    for cmd in [
        "index",
        "route",
        "load",
        "check",
        "gate",
        "compile",
        "install",
        "installed",
    ] {
        assert!(stdout.contains(cmd), "help should document '{cmd}'");
    }
}

#[test]
fn gate_passes_on_shipped_corpus() {
    let root = frameworks_dir();
    let (stdout, stderr, ok) = run(&["gate", "--source", root.to_str().unwrap()]);
    assert!(ok, "stderr: {stderr}");
    assert!(stdout.contains("result: \"PASS\""));
}

#[test]
fn index_has_36_entries_and_budget_3() {
    let root = frameworks_dir();
    let (stdout, _, ok) = run(&["index", "--source", root.to_str().unwrap()]);
    assert!(ok);
    assert!(stdout.contains("entry_count: 36"));
    assert!(stdout.contains("budget: 3"));
}

#[test]
fn route_is_machine_readable_and_respects_budget() {
    let root = frameworks_dir();
    let (stdout, _, ok) = run(&[
        "route",
        "render #3b5f8f text on a #f8fafb page",
        "--source",
        root.to_str().unwrap(),
    ]);
    assert!(ok);
    let mut r = Record::parse(&stdout).expect("route output must be textproto");
    assert!(stdout.contains("color-theory"));
    assert!(stdout.contains("budget: 3"));
    assert_eq!(
        r.take_string("magic").unwrap().unwrap(),
        "lucid.routereport.v1"
    );
}

#[test]
fn route_on_plain_sentence_engages_nothing() {
    let root = frameworks_dir();
    let (stdout, _, ok) = run(&[
        "route",
        "write a plain sentence about quarterly revenue",
        "--source",
        root.to_str().unwrap(),
    ]);
    assert!(ok);
    assert!(!stdout.contains("matches {"));
    assert!(!stdout.contains("rank:"));
}

#[test]
fn load_returns_core_scope_and_conventions_only() {
    let root = frameworks_dir();
    let (stdout, _, ok) = run(&[
        "load",
        "color-theory",
        "--instantiation",
        "human-trichromatic-vision",
        "--source",
        root.to_str().unwrap(),
    ]);
    assert!(ok);
    assert!(stdout.contains("magic: \"lucid.loadpayload.v1\""));
    assert!(stdout.contains("scope_marker:"));
    assert!(stdout.contains("wcag-text-contrast"));
    assert!(!stdout.contains("knowledge {"));
}

#[test]
fn check_returns_binary_verdict() {
    let root = frameworks_dir();
    let (stdout, _, ok) = run(&[
        "check",
        "color-theory",
        "wcag-text-contrast",
        "render #3b5f8f text on a #f8fafb page",
        "--source",
        root.to_str().unwrap(),
    ]);
    assert!(ok);
    assert!(stdout.contains("magic: \"lucid.checkreport.v1\""));
    assert!(stdout.contains("verdict: \"PASS\"") || stdout.contains("verdict: \"FAIL\""));
}

#[test]
fn install_writes_only_machine_readable_artifacts() {
    let root = frameworks_dir();
    let dest = std::env::temp_dir().join("lucid-v1-install-test");
    let _ = std::fs::remove_dir_all(&dest);
    let (stdout, stderr, ok) = run(&[
        "install",
        "--source",
        root.to_str().unwrap(),
        "--root",
        dest.to_str().unwrap(),
        "--router",
        "--frameworks",
        "color-theory",
    ]);
    assert!(ok, "stderr: {stderr}");
    assert!(stdout.contains("magic: \"lucid.deliveryreport.v1\""));
    assert!(dest.join("lucid-router/ROUTE.textproto").is_file());
    assert!(dest.join("lucid-router/router.pb").is_file());
    assert!(dest.join("color-theory/framework.pb").is_file());
    assert!(dest.join("color-theory/OWNERSHIP.textproto").is_file());
    let handle = std::fs::read_to_string(dest.join("color-theory/SKILL.md")).unwrap();
    assert!(handle.contains("name: \"color-theory\""));
    assert!(handle.contains("lucid: framework"));
    let rhandle = std::fs::read_to_string(dest.join("lucid-router/SKILL.md")).unwrap();
    assert!(rhandle.contains("lucid: router"));
    assert!(rhandle.contains("budget: 3"));

    let (check_out, _, ok2) = run(&[
        "check",
        "pack",
        dest.join("color-theory/framework.pb").to_str().unwrap(),
    ]);
    assert!(ok2);
    assert!(check_out.contains("verdict: \"PASS\""));

    let (route_out, _, ok3) = run(&[
        "route",
        "#3b5f8f on #f8fafb",
        "--pack",
        dest.join("color-theory/framework.pb").to_str().unwrap(),
    ]);
    assert!(ok3);
    assert!(route_out.contains("color-theory"));
}
