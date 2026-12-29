//! v7 CLI smoke tests: gate, compile, index, binds, list, retrieve, check pack.
//!
//! These exercise the shipped `Frameworks/` tree end to end, so a framework that
//! compiles but cannot bind, or binds but cannot render, fails here.

use std::path::PathBuf;
use std::process::Command;

fn bin_path() -> PathBuf {
    // cargo test sets CARGO_BIN_EXE_<name> for each [[bin]] in the package.
    PathBuf::from(env!("CARGO_BIN_EXE_lucid-v7"))
}

fn frameworks_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("cli is one level below repo root")
        .join("Frameworks")
}

fn run(args: &[&str]) -> (String, String, bool) {
    let out = Command::new(bin_path())
        .args(args)
        .output()
        .expect("failed to run lucid-v7");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.success(),
    )
}

#[test]
fn help_documents_every_command() {
    let (stdout, _, ok) = run(&["--help"]);
    assert!(ok);
    for cmd in [
        "binds", "gate", "compile", "index", "list", "retrieve", "show", "check",
    ] {
        assert!(stdout.contains(cmd), "help should document '{cmd}'");
    }
    // The binder-first design must be stated, not just listed.
    assert!(stdout.contains("scans the compiled substrate index first"));
}

#[test]
fn unknown_command_fails() {
    let (_, stderr, ok) = run(&["nonsense"]);
    assert!(!ok);
    assert!(stderr.contains("unknown command"));
}

#[test]
fn gate_passes_on_the_shipped_corpus() {
    let dir = frameworks_dir();
    assert!(dir.is_dir(), "Frameworks/ must exist for CLI tests");
    let (stdout, stderr, ok) = run(&["gate", "--frameworks", dir.to_str().unwrap()]);
    assert!(ok, "gate failed: {stderr}{stdout}");
    assert!(stdout.contains("gate ok"));
    assert!(stdout.contains("L1+L2+L3+L4"));
}

#[test]
fn gate_reports_a_failing_framework() {
    let tmp = std::env::temp_dir().join("lucid-v7-gate-fail");
    let broken = tmp.join("broken-framework");
    std::fs::create_dir_all(broken.join("Knowledge")).ok();
    std::fs::create_dir_all(broken.join("only-component").join("Guides")).ok();
    // A manifest with no components and no triggers cannot pass L1.
    std::fs::write(
        broken.join("FRAMEWORK.textproto"),
        "id: \"broken-framework\"\ntitle: \"Broken\"\nsummary: \"s\"\nfield: FIELD_PERCEPTION\nstatus: FRAMEWORK_STATUS_DRAFT\nsubstrate: \"nothing\"\nschema_version: \"7\"\n",
    )
    .ok();
    let (stdout, stderr, ok) = run(&["gate", "--frameworks", tmp.to_str().unwrap()]);
    assert!(!ok, "gate should fail on a broken framework: {stdout}");
    assert!(
        stderr.contains("gate failed") || stdout.contains("FAIL"),
        "expected a failure report, got stdout={stdout} stderr={stderr}"
    );
    std::fs::remove_dir_all(&tmp).ok();
}

#[test]
fn compile_is_deterministic_and_writes_packs() {
    let dir = frameworks_dir();
    let out = std::env::temp_dir().join("lucid-v7-compile-out");
    std::fs::remove_dir_all(&out).ok();
    let (stdout, stderr, ok) = run(&[
        "compile",
        "--frameworks",
        dir.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--commit",
        "cli-test",
    ]);
    assert!(ok, "compile failed: {stderr}{stdout}");
    assert!(
        stdout.contains("determinism ok"),
        "compile must self-verify: {stdout}"
    );
    let pack = out.join("color-theory.framework.pb");
    assert!(
        pack.is_file(),
        "expected a compiled pack at {}",
        pack.display()
    );
    std::fs::remove_dir_all(&out).ok();
}

#[test]
fn index_lists_substrate_rows() {
    let dir = frameworks_dir();
    let (stdout, stderr, ok) = run(&["index", "--frameworks", dir.to_str().unwrap()]);
    assert!(ok, "index failed: {stderr}{stdout}");
    assert!(stdout.contains("substrate index"));
    assert!(stdout.contains("hex-color"));
    assert!(stdout.contains("contrast-text-threshold"));
}

#[test]
fn binds_reports_none_without_substrate() {
    let dir = frameworks_dir();
    let (stdout, stderr, ok) = run(&[
        "binds",
        "write a plain sentence about quarterly revenue",
        "--frameworks",
        dir.to_str().unwrap(),
    ]);
    assert!(ok, "binds failed: {stderr}{stdout}");
    assert!(stdout.contains("bind: none"));
    assert!(stdout.contains("loaded 0 guide(s)"));
}

#[test]
fn binds_engages_on_hex_literals_without_colour_vocabulary() {
    let dir = frameworks_dir();
    let (stdout, stderr, ok) = run(&[
        "binds",
        "render #3b5f8f text on a #f8fafb page",
        "--frameworks",
        dir.to_str().unwrap(),
    ]);
    assert!(ok, "binds failed: {stderr}{stdout}");
    assert!(stdout.contains("bind: engaged"));
    assert!(stdout.contains("contrast-text-threshold"));
    assert!(stdout.contains("text-clears-4-5-to-1"));
    // The scan cost line must be present so the two-stage design is visible.
    assert!(stdout.contains("scanned"));
    assert!(stdout.contains("index row(s)"));
}

#[test]
fn binds_needs_artifact_text() {
    let dir = frameworks_dir();
    let (_, stderr, ok) = run(&["binds", "--frameworks", dir.to_str().unwrap()]);
    assert!(!ok);
    assert!(stderr.contains("needs artifact text"));
}

#[test]
fn binds_reads_a_compiled_pack() {
    let dir = frameworks_dir();
    let out = std::env::temp_dir().join("lucid-v7-bind-pack");
    std::fs::remove_dir_all(&out).ok();
    let (_, _, ok) = run(&[
        "compile",
        "--frameworks",
        dir.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--commit",
        "cli-test",
    ]);
    assert!(ok);

    let pack = out.join("color-theory.framework.pb");
    let (stdout, stderr, ok) = run(&[
        "binds",
        "accent oklch(45% 0.14 225deg) on #f8fafb",
        "--pack",
        pack.to_str().unwrap(),
    ]);
    assert!(ok, "binds against a pack failed: {stderr}{stdout}");
    assert!(stdout.contains("bind: engaged"));
    std::fs::remove_dir_all(&out).ok();
}

#[test]
fn list_shows_components_and_guides() {
    let dir = frameworks_dir();
    let (stdout, stderr, ok) = run(&["list", "--frameworks", dir.to_str().unwrap()]);
    assert!(ok, "list failed: {stderr}{stdout}");
    assert!(stdout.contains("color-theory"));
    assert!(stdout.contains("contrast-relations"));
    assert!(stdout.contains("contrast-text-threshold"));
}

#[test]
fn retrieve_renders_obligations_and_knowledge() {
    let dir = frameworks_dir();
    let (stdout, stderr, ok) = run(&[
        "retrieve",
        "contrast-text-threshold",
        "--frameworks",
        dir.to_str().unwrap(),
    ]);
    assert!(ok, "retrieve failed: {stderr}{stdout}");
    assert!(stdout.contains("## Obligations"));
    assert!(stdout.contains("text-clears-4-5-to-1"));
    assert!(stdout.contains("**Violation:**"));
    assert!(stdout.contains("**Consequence:**"));
    assert!(stdout.contains("## Verification"));
    assert!(stdout.contains("**Limit:**"));
    assert!(stdout.contains("## Knowledge"));
    // The verbatim quote must be rendered, not paraphrased.
    assert!(stdout.contains("contrast ratio of at least 4.5:1"));
}

#[test]
fn retrieve_rejects_an_unknown_guide() {
    let dir = frameworks_dir();
    let (_, stderr, ok) = run(&[
        "retrieve",
        "no-such-guide",
        "--frameworks",
        dir.to_str().unwrap(),
    ]);
    assert!(!ok);
    assert!(stderr.contains("no guide with id"));
}

#[test]
fn show_renders_a_knowledge_record() {
    let dir = frameworks_dir();
    let (stdout, stderr, ok) = run(&[
        "show",
        "wcag-contrast-minimum",
        "--frameworks",
        dir.to_str().unwrap(),
    ]);
    assert!(ok, "show failed: {stderr}{stdout}");
    assert!(stdout.contains("wcag-contrast-minimum"));
    assert!(stdout.contains("4.5:1"));
}

#[test]
fn check_pack_verifies_the_envelope() {
    let dir = frameworks_dir();
    let out = std::env::temp_dir().join("lucid-v7-check-out");
    std::fs::remove_dir_all(&out).ok();
    let (_, _, ok) = run(&[
        "compile",
        "--frameworks",
        dir.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--commit",
        "cli-test",
    ]);
    assert!(ok);

    let pack = out.join("color-theory.framework.pb");
    let (stdout, stderr, ok) = run(&["check", "pack", pack.to_str().unwrap()]);
    assert!(ok, "check pack failed: {stderr}{stdout}");
    assert!(stdout.contains("result: PASS"));
    assert!(stdout.contains("lucid.frameworkpack.v7"));
    std::fs::remove_dir_all(&out).ok();
}

#[test]
fn check_pack_rejects_a_corrupt_file() {
    let tmp = std::env::temp_dir().join("lucid-v7-corrupt.framework.pb");
    std::fs::write(&tmp, b"not a framework pack").ok();
    let (_, _, ok) = run(&["check", "pack", tmp.to_str().unwrap()]);
    assert!(!ok, "a corrupt pack must be rejected");
    std::fs::remove_dir_all(&tmp).ok();
}

// ---------------------------------------------------------------------------
// install: the summoning surface
// ---------------------------------------------------------------------------

fn fresh_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("lucid-v7-install-{tag}"));
    std::fs::remove_dir_all(&root).ok();
    root
}

#[test]
fn install_writes_skill_md_and_pack() {
    let root = fresh_root("basic");
    let (stdout, stderr, ok) = run(&[
        "install",
        "--frameworks",
        "color-theory",
        "--source",
        frameworks_dir().to_str().unwrap(),
        "--root",
        root.to_str().unwrap(),
        "--commit",
        "cli-test",
    ]);
    assert!(ok, "install failed: {stderr}{stdout}");

    let skill_md = root.join("color-theory").join("SKILL.md");
    let pack = root.join("color-theory").join("framework.pb");
    assert!(skill_md.is_file(), "SKILL.md is the summoning surface");
    assert!(pack.is_file(), "the binary pack must ship alongside");

    let text = std::fs::read_to_string(&skill_md).expect("read SKILL.md");
    assert!(text.starts_with("---\n"), "harness needs frontmatter");
    assert!(text.contains("name: color-theory"));
    // The description is what a harness matches a task against, so it must carry
    // trigger phrases rather than only a summary.
    assert!(text.contains("Trigger for:"));
    assert!(text.contains("DO NOT trigger for:"));
    // The bind command must be the first thing the body states.
    assert!(text.contains("## Bind first"));
    let bind_at = text
        .find("lucid-v7 binds")
        .or_else(|| text.find("lucid binds"));
    assert!(bind_at.is_some(), "body must give the bind command");

    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn install_refuses_a_foreign_skill_folder() {
    let root = fresh_root("foreign");
    let target = root.join("color-theory");
    std::fs::create_dir_all(&target).ok();
    std::fs::write(target.join("SKILL.md"), "# someone else's skill\n").ok();

    let (_, stderr, ok) = run(&[
        "install",
        "--frameworks",
        "color-theory",
        "--source",
        frameworks_dir().to_str().unwrap(),
        "--root",
        root.to_str().unwrap(),
        "--commit",
        "cli-test",
    ]);
    assert!(!ok, "a foreign skill folder must be refused");
    assert!(stderr.contains("refusing to overwrite foreign skill"));

    // The foreign file must be untouched.
    let text = std::fs::read_to_string(target.join("SKILL.md")).expect("read");
    assert_eq!(text, "# someone else's skill\n");
    assert!(!target.join("framework.pb").exists());

    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn install_rejects_an_unknown_framework_name() {
    let root = fresh_root("unknown");
    let (_, stderr, ok) = run(&[
        "install",
        "--frameworks",
        "no-such-framework",
        "--source",
        frameworks_dir().to_str().unwrap(),
        "--root",
        root.to_str().unwrap(),
        "--commit",
        "cli-test",
    ]);
    assert!(!ok, "a typo must not install nothing and report success");
    assert!(stderr.contains("no framework folder"));
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn install_needs_a_selection_flag() {
    let root = fresh_root("noselect");
    let (_, stderr, ok) = run(&[
        "install",
        "--source",
        frameworks_dir().to_str().unwrap(),
        "--root",
        root.to_str().unwrap(),
    ]);
    assert!(!ok);
    assert!(stderr.contains("needs --frameworks"));
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn installed_lists_what_is_on_disk() {
    let root = fresh_root("list");
    let (_, _, ok) = run(&[
        "install",
        "--frameworks",
        "color-theory",
        "--source",
        frameworks_dir().to_str().unwrap(),
        "--root",
        root.to_str().unwrap(),
        "--commit",
        "cli-test",
    ]);
    assert!(ok);

    let (stdout, stderr, ok) = run(&["installed", "--root", root.to_str().unwrap()]);
    assert!(ok, "installed failed: {stderr}{stdout}");
    assert!(stdout.contains("color-theory"));
    assert!(stdout.contains("perceived light"));
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn installed_pack_binds_and_retrieves() {
    let root = fresh_root("roundtrip");
    let (_, _, ok) = run(&[
        "install",
        "--frameworks",
        "color-theory",
        "--source",
        frameworks_dir().to_str().unwrap(),
        "--root",
        root.to_str().unwrap(),
        "--commit",
        "cli-test",
    ]);
    assert!(ok);

    let pack = root.join("color-theory").join("framework.pb");
    let pack_str = pack.to_str().unwrap();

    let (stdout, stderr, ok) = run(&["binds", "render #3b5f8f on #f8fafb", "--pack", pack_str]);
    assert!(
        ok,
        "bind against an installed pack failed: {stderr}{stdout}"
    );
    assert!(stdout.contains("bind: engaged"));
    assert!(stdout.contains("contrast-text-threshold"));

    let (stdout, stderr, ok) = run(&["retrieve", "contrast-text-threshold", "--pack", pack_str]);
    assert!(
        ok,
        "retrieve against an installed pack failed: {stderr}{stdout}"
    );
    assert!(stdout.contains("## Obligations"));
    std::fs::remove_dir_all(&root).ok();
}
