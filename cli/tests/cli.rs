#![forbid(unsafe_code)]
//! End-to-end tests of the `lucid` binary against the embedded pilot corpus (cli + rust).

use serde_json::Value;
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::thread;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn corpus_dir() -> PathBuf {
    repo_root().join("corpus")
}

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lucid"))
}

fn run_in(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let out = bin()
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("spawn lucid");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn run(args: &[&str]) -> (i32, String, String) {
    run_in(args, &repo_root())
}

fn run_env(args: &[&str], envs: &[(&str, &str)], removes: &[&str]) -> (i32, String, String) {
    let mut c = bin();
    c.current_dir(repo_root());
    for k in removes {
        c.env_remove(k);
    }
    for (k, v) in envs {
        c.env(k, v);
    }
    let out = c.args(args).output().expect("spawn lucid");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn tmpdir(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("lucid-test-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("create temp dir");
    p
}

/// Isolate harness detection: empty home, no harness env overrides, no PATH probes.
fn isolated_env(home: &Path) -> (Vec<(String, String)>, Vec<String>) {
    let envs = vec![
        ("HOME".to_string(), home.to_string_lossy().to_string()),
        (
            "USERPROFILE".to_string(),
            home.to_string_lossy().to_string(),
        ),
        (
            "LOCALAPPDATA".to_string(),
            home.join("appdata").to_string_lossy().to_string(),
        ),
        (
            "XDG_STATE_HOME".to_string(),
            home.join("state").to_string_lossy().to_string(),
        ),
        (
            "XDG_CONFIG_HOME".to_string(),
            home.join("config").to_string_lossy().to_string(),
        ),
        (
            "PATH".to_string(),
            home.join("emptybin").to_string_lossy().to_string(),
        ),
    ];
    let removes = vec![
        "WORKBUDDY_CONFIG_DIR".to_string(),
        "CLAUDE_CONFIG_DIR".to_string(),
        "CODEX_HOME".to_string(),
    ];
    (envs, removes)
}

fn run_isolated(args: &[&str], home: &Path) -> (i32, String, String) {
    let (envs, removes) = isolated_env(home);
    let env_refs: Vec<(&str, &str)> = envs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let rm_refs: Vec<&str> = removes.iter().map(|s| s.as_str()).collect();
    run_env(args, &env_refs, &rm_refs)
}

fn collect_files(root: &Path) -> BTreeSet<String> {
    fn walk(dir: &Path, base: &Path, out: &mut BTreeSet<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel);
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(root, root, &mut out);
    out
}

fn norm(s: &str) -> String {
    s.replace("\r\n", "\n")
}

// ---- version / help ------------------------------------------------------

#[test]
fn version_prints_corpus_hash() {
    let (code, out, _) = run(&["--version"]);
    assert_eq!(code, 0);
    let out = out.trim();
    assert!(out.starts_with("lucid 4.0.0 (corpus "), "got: {}", out);
    let hash = out.trim_end_matches(')').rsplit(' ').next().unwrap();
    assert_eq!(hash.len(), 12);
    assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn help_lists_commands() {
    let (code, out, _) = run(&["--help"]);
    assert_eq!(code, 0);
    for cmd in [
        "brief",
        "route",
        "guide",
        "laws",
        "law",
        "domain",
        "src",
        "list",
        "doctor",
        "install",
        "uninstall",
        "update",
        "compile",
        "gate",
        "next",
        "release-audit",
        "export",
    ] {
        assert!(out.contains(cmd), "help missing {}", cmd);
    }
}

#[test]
fn unknown_command_and_flag_fail() {
    let (code, _, err) = run(&["frobnicate"]);
    assert_eq!(code, 1);
    assert!(err.contains("unknown command"));
    let (code, _, err) = run(&["brief", "x", "--bogus"]);
    assert_eq!(code, 1);
    assert!(err.contains("unknown flag --bogus"));
}

// ---- gate / compile parity ------------------------------------------------

#[test]
fn gate_passes_with_known_budget_numbers() {
    let store = corpus_dir();
    let store = store.to_str().unwrap();
    let (code, out, _) = run(&["gate", store]);
    assert_eq!(code, 0, "{}", out);
    assert!(out.contains("cli      PASS  7 components · 22 laws · 7 guides · 4 sources · skill body 374/700 tok · max law 136/140 tok (Composable by Design) · max guide 959/1600 tok (command-design/design-subcommand-tree)"), "{}", out);
    assert!(out.contains("rust     PASS  7 components · 22 laws · 9 guides · 12 sources · skill body 412/700 tok · max law 139/140 tok (Borrow Before Clone) · max guide 788/1600 tok (errors/result-and-question-mark)"), "{}", out);
    assert!(out.contains("gate: PASS ("), "{}", out);
    assert!(out.contains("0 error(s), 0 warning(s))"), "{}", out);
}

#[test]
fn gate_json_envelope_matches_python_shape() {
    let store = corpus_dir();
    let store = store.to_str().unwrap();
    let (code, out, _) = run(&["gate", store, "--json"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["ok"], true);
    assert_eq!(v["command"], "gate");
    let domains = v["data"]["domains"].as_array().unwrap();
    assert!(domains.len() >= 2);
    let cli = domains
        .iter()
        .find(|d| d["domain"] == "cli")
        .expect("cli domain");
    assert_eq!(cli["skill_body_tok"], 374);
    assert_eq!(cli["max_law_tok"], 136);
    assert_eq!(cli["max_guide_tok"], 959);
    let rust = domains
        .iter()
        .find(|d| d["domain"] == "rust")
        .expect("rust domain");
    assert_eq!(rust["skill_body_tok"], 412);
    assert_eq!(v["data"]["errors"].as_array().unwrap().len(), 0);
    assert_eq!(v["data"]["warnings"].as_array().unwrap().len(), 0);
}

#[test]
fn gate_fails_closed_on_broken_record() {
    let tmp = tmpdir("gate-broken");
    let store = tmp.join("store");
    copy_dir(&corpus_dir().join("cli"), &store.join("cli"));
    let laws_path = store.join("cli").join("laws.jsonl");
    let text = std::fs::read_to_string(&laws_path).unwrap();
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    let mut first: Value = serde_json::from_str(&lines[0]).unwrap();
    first["law"] = Value::String("Use a timeout for everything here.".into());
    first["src"] = serde_json::json!(["nope"]);
    lines[0] = serde_json::to_string(&first).unwrap();
    std::fs::write(&laws_path, lines.join("\n") + "\n").unwrap();
    let store_s = store.to_str().unwrap();
    let (code, out, _) = run(&["gate", store_s]);
    assert_eq!(code, 1);
    assert!(
        out.contains("law reads as an imperative tip, not a declarative invariant"),
        "{}",
        out
    );
    assert!(out.contains("src 'nope' does not resolve"), "{}", out);
    assert!(out.contains("gate: FAIL"));
    // compile --check is the budget/reference check (same split as compile.py vs gate.py):
    // law-text and src rules are gate rules, so the compile check still passes here.
    let (code, out, _) = run(&["compile", store_s, "--check"]);
    assert_eq!(code, 0, "{}", out);
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn compile_check_fails_on_budget_overflow() {
    let tmp = tmpdir("budget-broken");
    let store = tmp.join("store");
    copy_dir(&corpus_dir().join("rust"), &store.join("rust"));
    let guides_path = store.join("rust").join("guides.jsonl");
    let text = std::fs::read_to_string(&guides_path).unwrap();
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    let mut first: Value = serde_json::from_str(&lines[0]).unwrap();
    first["code"] = serde_json::json!([["text", "word ".repeat(4000)]]);
    lines[0] = serde_json::to_string(&first).unwrap();
    std::fs::write(&guides_path, lines.join("\n") + "\n").unwrap();
    let store_s = store.to_str().unwrap();
    let (code, out, _) = run(&["compile", store_s, "--check"]);
    assert_eq!(code, 1);
    assert!(out.contains("ERROR  rust: guide "), "{}", out);
    assert!(out.contains("tok > 1600"), "{}", out);
    let (code, out, _) = run(&["gate", store_s]);
    assert_eq!(code, 1);
    assert!(out.contains("tok > 1600"), "{}", out);
    assert!(out.contains("gate: FAIL"));
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn compile_check_passes_and_reports_budgets() {
    let store = corpus_dir();
    let store = store.to_str().unwrap();
    let (code, out, _) = run(&["compile", store, "--check"]);
    assert_eq!(code, 0, "{}", out);
    assert!(out.contains("skill body 374/700 tok"), "{}", out);
    assert!(out.contains("skill body 412/700 tok"), "{}", out);
    assert!(out.contains("compile check: PASS ("), "{}", out);
    assert!(out.contains("0 error(s), 0 warning(s))"), "{}", out);
}

#[test]
fn compile_output_is_byte_identical_to_checked_in_payloads() {
    let tmp = tmpdir("compile");
    let store = corpus_dir();
    let (code, out, err) = run(&[
        "compile",
        store.to_str().unwrap(),
        "--out",
        tmp.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{}\n{}", out, err);
    let expected_root = repo_root().join("out");
    let expected = collect_files(&expected_root);
    let actual = collect_files(&tmp);
    assert_eq!(expected, actual, "compiled file set differs from out/");
    for rel in &expected {
        let a = norm(&std::fs::read_to_string(expected_root.join(rel)).unwrap());
        let b = norm(&std::fs::read_to_string(tmp.join(rel)).unwrap());
        assert_eq!(a, b, "payload differs: {}", rel);
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

// ---- query commands --------------------------------------------------------

#[test]
fn brief_routes_cli_query() {
    let (code, out, _) = run(&["brief", "my cli hangs waiting for confirmation in CI"]);
    assert_eq!(code, 0);
    assert!(
        out.contains("lucid brief | \"my cli hangs waiting for confirmation in CI\""),
        "{}",
        out
    );
    assert!(
        out.contains("domain: cli | component: Arguments | match: "),
        "{}",
        out
    );
    assert!(out.contains(
        "LAWS cli/Arguments — apply by default; break only on purpose, name the law + reason"
    ));
    assert!(out.contains("Flags Over Prompts | law: "));
    assert!(out
        .contains("GUIDES\narguments/never-prompt-in-scripts = Never let a prompt hang a script"));
    assert!(out.contains("NEXT: lucid guide show cli/arguments/never-prompt-in-scripts"));
    assert!(out.contains("OTHER: "));
}

#[test]
fn brief_routes_rust_query() {
    let (code, out, _) = run(&[
        "brief",
        "borrow checker complains about two mutable borrows",
    ]);
    assert_eq!(code, 0);
    assert!(
        out.contains("domain: rust | component: Borrowing | match: "),
        "{}",
        out
    );
    assert!(out.contains("Borrow Before Clone | law: "));
    assert!(out.contains("NEXT: lucid guide show rust/borrowing/resolve-conflicting-borrows"));
}

#[test]
fn brief_no_match_exits_3() {
    let (code, out, _) = run(&["brief", "make the settings form less of a wall"]);
    assert_eq!(code, 3);
    assert_eq!(out.trim(), "no lucid guide matches; proceed without lucid");
    let (code, out, _) = run(&["brief", "make the settings form less of a wall", "--json"]);
    assert_eq!(code, 3);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["ok"], false);
    assert_eq!(v["command"], "brief");
    assert_eq!(
        v["data"]["message"],
        "no lucid guide matches; proceed without lucid"
    );
}

#[test]
fn brief_json_envelope() {
    let (code, out, _) = run(&["brief", "exit code for failed command", "--json"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["ok"], true);
    assert_eq!(v["command"], "brief");
    assert_eq!(v["data"]["domain"], "cli");
    assert_eq!(v["data"]["component"], "Exit Codes");
    assert_eq!(
        v["data"]["next"],
        "lucid guide show cli/exit-codes/exit-code-table"
    );
    assert!(v["data"]["laws"]
        .as_str()
        .unwrap()
        .starts_with("Zero Is Success | law: "));
    assert_eq!(v["data"]["guides"][0]["id"], "exit-codes/exit-code-table");
}

#[test]
fn route_and_guide_search() {
    let (code, out, _) = run(&[
        "route",
        "design a subcommand tree for my tool",
        "--limit",
        "2",
    ]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(
        lines[0].starts_with("cli/command-design/design-subcommand-tree  "),
        "{}",
        out
    );

    let (code, out, _) = run(&["guide", "search", "stdout pipes"]);
    assert_eq!(code, 0);
    assert!(out.lines().next().unwrap().starts_with("cli/output-streams/stdout-vs-stderr = Keep stdout for the answer, stderr for the conversation"), "{}", out);

    let (code, out, _) = run(&["guide", "search", "borrow", "--domain", "rust"]);
    assert_eq!(code, 0);
    assert!(out.lines().all(|l| l.starts_with("rust/")), "{}", out);

    let (code, _, err) = run(&["guide", "search", "borrow", "--domain", "nope"]);
    assert_eq!(code, 1);
    assert!(err.contains("unknown domain 'nope'"));
}

#[test]
fn guide_show_payload_sections() {
    let (code, out, _) = run(&["guide", "show", "cli/output-streams/stdout-vs-stderr"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("cli/output-streams/stdout-vs-stderr | Keep stdout for the answer, stderr for the conversation\n"));
    assert!(out.contains("principles: Primary to Stdout, Messaging to Stderr, Clean Pipes, Decoration Opt-Out, Composable by Design | updated: 2026-12-15"));
    for marker in [
        "WHEN: ",
        "DO:\n",
        "CODE rust:\n```rust\n",
        "PITFALLS:\n",
        "VERIFY:\n",
        "SRC: clig",
    ] {
        assert!(out.contains(marker), "missing {} in payload", marker);
    }
    let (code, _, err) = run(&["guide", "show", "cli/nope"]);
    assert_eq!(code, 1);
    assert!(err.contains("unknown guide 'nope'"));
}

#[test]
fn laws_law_domain_src_list() {
    let (code, out, _) = run(&["laws", "cli/Exit Codes"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("cli/Exit Codes | 4 laws | guides: exit-codes/exit-code-table\n"));
    assert_eq!(out.lines().count(), 5);
    assert!(out.contains("\nZero Is Success | law: Exit code zero is the only success signal; every other code names a failure. | why: "));

    let (code, out, _) = run(&["law", "cli/Exit Codes/Zero Is Success"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Zero Is Success | law: "));
    assert!(out.contains("| guides: exit-codes/exit-code-table | src: clig"));
    let (code, _, err) = run(&["law", "cli/Exit Codes/Nope"]);
    assert_eq!(code, 1);
    assert!(err.contains("unknown law 'Nope'"));

    let (code, out, _) = run(&["domain", "cli"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("---\nname: cli\nlucid: domain\nagent_created: true\ndescription: |\n"));
    assert!(out.contains(
        "\nCOMPONENTS\nArguments: Flags Over Prompts, Required Means Guided, Version and Help\n"
    ));
    assert!(out.contains("\nGUIDES\n"));

    let (code, out, _) = run(&["src", "cli/clig"]);
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 1);
    assert!(out.starts_with("clig | practitioner | https://clig.dev/ | \"Never require a prompt."));
    let (code, out, _) = run(&["src", "cli/clig", "--all"]);
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 18);

    let (code, out, _) = run(&["list", "domains"]);
    assert_eq!(code, 0);
    let domains: Vec<&str> = out.lines().collect();
    assert!(
        domains.contains(&"cli") && domains.contains(&"rust"),
        "{}",
        out
    );
    assert!(
        domains.windows(2).all(|w| w[0] <= w[1]),
        "domains are sorted: {}",
        out
    );
    let (_, out, _) = run(&["list", "components"]);
    assert!(out.lines().count() >= 14);
    let (_, out, _) = run(&["list", "guides"]);
    assert!(out.lines().count() >= 16);
}

#[test]
fn payload_token_budgets_hold() {
    use lucid_core::token::tok;
    let budget = |args: &[&str], max: usize, label: &str| {
        let (code, out, err) = run(args);
        assert_eq!(code, 0, "{} failed: {}", label, err);
        let t = tok(&out);
        assert!(t <= max, "{} payload {} tok > {} tok budget", label, t, max);
    };
    budget(
        &["brief", "my cli hangs waiting for confirmation in CI"],
        1500,
        "brief cli",
    );
    budget(
        &[
            "brief",
            "borrow checker complains about two mutable borrows",
        ],
        1500,
        "brief rust",
    );
    budget(
        &[
            "route",
            "my cli hangs waiting for confirmation in CI",
            "--limit",
            "5",
        ],
        120,
        "route",
    );
    budget(
        &["guide", "search", "cli output command flags stdout pipes"],
        300,
        "guide search",
    );
    budget(&["laws", "cli/Exit Codes"], 1000, "laws");
    budget(&["law", "cli/Exit Codes/Zero Is Success"], 140, "law");
    budget(&["domain", "cli"], 700, "domain cli");
    budget(&["domain", "rust"], 700, "domain rust");
    budget(&["src", "cli/clig"], 120, "src");
    let (_, out, _) = run(&["list", "guides"]);
    for g in out.lines() {
        budget(&["guide", "show", g], 1600, &format!("guide {}", g));
    }
}

#[test]
fn session_state_tracks_changes() {
    let tmp = tmpdir("session");
    let state = tmp.join("sessions");
    let state_s = state.to_string_lossy().to_string();
    let envs = [("LUCID_STATE_DIR", state_s.as_str())];
    let (code, out, _) = run_env(
        &["brief", "exit code for failed command", "--session", "demo"],
        &envs,
        &[],
    );
    assert_eq!(code, 0);
    assert!(
        out.contains("SESSION: new (primary exit-codes/exit-code-table)"),
        "{}",
        out
    );
    assert!(state.join("demo.json").is_file());
    let (code, out, _) = run_env(
        &[
            "brief",
            "my cli hangs waiting for confirmation in CI",
            "--session",
            "demo",
        ],
        &envs,
        &[],
    );
    assert_eq!(code, 0);
    assert!(out.contains("SESSION: primary_changed exit-codes/exit-code-table -> arguments/never-prompt-in-scripts"), "{}", out);
    assert!(
        out.contains("promoted: arguments/never-prompt-in-scripts"),
        "{}",
        out
    );
    assert!(
        out.contains("demoted: exit-codes/exit-code-table"),
        "{}",
        out
    );
    let (code, _, err) = run_env(&["brief", "exit code", "--session", "../evil"], &envs, &[]);
    assert_eq!(code, 1);
    assert!(err.contains("invalid session id"));
    let _ = std::fs::remove_dir_all(&tmp);
}

// ---- doctor / install / uninstall -----------------------------------------

#[test]
fn doctor_reports_isolated_machine_as_empty() {
    let tmp = tmpdir("doctor");
    let home = tmp.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let (code, out, _) = run_isolated(&["doctor"], &home);
    assert_eq!(code, 0, "{}", out);
    assert!(out.starts_with("lucid 4.0.0 (corpus "), "{}", out);
    assert!(
        out.contains("corpus: ") && out.contains(" domains · ") && out.contains(" guides · "),
        "{}",
        out
    );
    assert!(
        out.contains("workbuddy  -                        not found"),
        "{}",
        out
    );
    assert!(out.contains("lucid on PATH: no"), "{}", out);
    assert!(out.contains("legacy leftovers: none"), "{}", out);
    let (code, out, _) = run_isolated(&["doctor", "--json"], &home);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert!(v["data"]["domains"].as_u64().unwrap() >= 2);
    assert!(v["data"]["guides"].as_u64().unwrap() >= 16);
    assert_eq!(v["data"]["on_path"], false);
    assert_eq!(v["data"]["corpus_hash"].as_str().unwrap().len(), 64);
    assert!(v["data"]["harnesses"]
        .as_array()
        .unwrap()
        .iter()
        .all(|h| h["found"] == false));
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn install_without_harness_exits_4() {
    let tmp = tmpdir("install-none");
    let home = tmp.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let (code, out, err) = run_isolated(&["install"], &home);
    assert_eq!(code, 4);
    assert!(err.contains("no harness detected"), "{}", err);
    assert!(out.contains("scanning for harnesses..."));
    let _ = std::fs::remove_dir_all(&tmp);
}

fn write_skill(path: &Path, fm: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        path,
        format!(
            "---\nname: {}\n{}\n---\nbody\n",
            path.parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy(),
            fm
        ),
    )
    .unwrap();
}

#[test]
fn install_migrates_legacy_keeps_foreign_and_uninstalls() {
    let tmp = tmpdir("install");
    let cfg = tmp.join("cfg");
    let root = cfg.join("skills");
    write_skill(
        &root.join("lucid").join("SKILL.md"),
        "lucid: router\nlucid_version: 3.8.1",
    );
    write_skill(&root.join("ui").join("SKILL.md"), "lucid: domain");
    write_skill(&root.join("lucid-cli").join("SKILL.md"), "lucid: router");
    write_skill(
        &root.join("lucid-updater").join("SKILL.md"),
        "lucid: updater",
    );
    write_skill(
        &root.join("foreign").join("SKILL.md"),
        "description: not lucid",
    );
    std::fs::create_dir_all(root.join("notes")).unwrap();
    std::fs::create_dir_all(cfg.join("index")).unwrap();
    std::fs::write(cfg.join("index").join("lucid.db"), b"x").unwrap();
    std::fs::create_dir_all(cfg.join("retrieval")).unwrap();
    std::fs::write(cfg.join("retrieval").join("symptoms.tsv"), b"x").unwrap();

    let root_s = root.to_string_lossy().to_string();
    let home = tmp.join("home");
    std::fs::create_dir_all(&home).unwrap();

    // dry run changes nothing
    let (code, out, _) = run_isolated(&["install", "--dir", &root_s, "--dry-run"], &home);
    assert_eq!(code, 0, "{}", out);
    assert!(out.contains("would install lucid skill ->"), "{}", out);
    assert!(out.contains("dry run — nothing written."), "{}", out);
    assert!(root.join("ui").is_dir());
    assert!(cfg.join("index").join("lucid.db").is_file());

    // real install
    let (code, out, _) = run_isolated(&["install", "--dir", &root_s], &home);
    assert_eq!(code, 0, "{}", out);
    assert!(out.contains("installing lucid skill ->"), "{}", out);
    assert!(
        out.contains("migrated: removed 3 legacy lucid skill folders from"),
        "{}",
        out
    );
    assert!(out.contains("migrated: removed legacy index"), "{}", out);
    assert!(
        out.contains("migrated: removed legacy retrieval table"),
        "{}",
        out
    );
    assert!(
        out.contains("done — restart the harness to reload skills."),
        "{}",
        out
    );
    let skill = std::fs::read_to_string(root.join("lucid").join("SKILL.md")).unwrap();
    assert!(
        skill.contains("lucid: router\nlucid_version: 4.0.0\n"),
        "{}",
        skill
    );
    assert!(skill.contains("lucid brief \"<task>\""), "{}", skill);
    assert!(!root.join("ui").exists());
    assert!(!root.join("lucid-cli").exists());
    assert!(!root.join("lucid-updater").exists());
    assert!(
        root.join("foreign").join("SKILL.md").is_file(),
        "foreign skill must survive"
    );
    assert!(root.join("notes").is_dir(), "non-skill folder must survive");
    assert!(!cfg.join("index").join("lucid.db").exists());
    assert!(!cfg.join("retrieval").exists());

    // idempotent second run: no legacy folders left to remove
    let (code, out, _) = run_isolated(&["install", "--dir", &root_s], &home);
    assert_eq!(code, 0, "{}", out);
    assert!(!out.contains("migrated: removed"), "{}", out);

    // uninstall removes only the router-owned folder
    let (code, out, _) = run_isolated(&["uninstall", "--dir", &root_s], &home);
    assert_eq!(code, 0, "{}", out);
    assert!(out.contains("removed "), "{}", out);
    assert!(!root.join("lucid").exists());
    assert!(root.join("foreign").join("SKILL.md").is_file());
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn install_with_updater_keeps_updater_skill() {
    let tmp = tmpdir("install-updater");
    let root = tmp.join("skills");
    write_skill(
        &root.join("lucid-updater").join("SKILL.md"),
        "lucid: updater\nlucid_version: 3.8.1",
    );
    let root_s = root.to_string_lossy().to_string();
    let home = tmp.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let (code, out, _) = run_isolated(&["install", "--dir", &root_s, "--with-updater"], &home);
    assert_eq!(code, 0, "{}", out);
    let updater = std::fs::read_to_string(root.join("lucid-updater").join("SKILL.md")).unwrap();
    assert!(
        updater.contains("lucid: updater\nlucid_version: 4.0.0\n"),
        "{}",
        updater
    );
    assert!(updater.contains("lucid next <store>"), "{}", updater);
    assert!(root.join("lucid").join("SKILL.md").is_file());
    let _ = std::fs::remove_dir_all(&tmp);
}

// ---- update / release-audit against a mock release server ------------------

fn spawn_mock_releases() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let asset = lucid::update::asset_name().unwrap().to_string();
    let good_sums = format!(
        "{}  {}\n",
        lucid::update::sha256_hex(b"lucid-new-binary"),
        asset
    );
    let bad_sums = format!("{}  {}\n", "0".repeat(64), asset);
    let release = |tag: &str, complete: bool, sums: &str| -> Value {
        let mut assets = Vec::new();
        if complete {
            for name in [
                "lucid-x86_64-linux",
                "lucid-aarch64-linux",
                "lucid-x86_64-windows.exe",
                "lucid-aarch64-macos",
                "lucid-x86_64-macos",
            ] {
                assets.push(serde_json::json!({
                    "name": name,
                    "size": 1234,
                    "browser_download_url": format!("{}/dl/{}?tag={}", base, name, tag)
                }));
            }
            assets.push(serde_json::json!({
                "name": "SHA256SUMS",
                "size": 64,
                "browser_download_url": format!("{}/dl/SHA256SUMS?tag={}", base, tag)
            }));
        }
        serde_json::json!({
            "tag_name": tag,
            "draft": false,
            "prerelease": false,
            "assets": assets,
            "_sums": sums
        })
    };
    let releases = Arc::new(vec![
        release("v4.2.0", true, &bad_sums),
        release("v4.1.0", true, &good_sums),
        release("v4.0.0", true, &good_sums),
        release("v3.9.0", true, &good_sums),
        release("v3.0.0", false, ""),
    ]);
    let rels = releases.clone();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let rels = rels.clone();
            thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let target = req
                    .lines()
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("/")
                    .to_string();
                let (path, query) = match target.split_once('?') {
                    Some((p, q)) => (p.to_string(), q.to_string()),
                    None => (target.clone(), String::new()),
                };
                let tag = query
                    .split('&')
                    .find_map(|kv| kv.strip_prefix("tag="))
                    .unwrap_or("v4.2.0")
                    .to_string();
                let (status, body): (&str, Vec<u8>) = if path == "/releases/latest" {
                    ("200 OK", serde_json::to_vec(&rels[0]).unwrap())
                } else if path == "/releases" {
                    ("200 OK", serde_json::to_vec(&rels[..]).unwrap())
                } else if let Some(t) = path.strip_prefix("/releases/tags/") {
                    match rels.iter().find(|r| r["tag_name"] == t) {
                        Some(r) => ("200 OK", serde_json::to_vec(r).unwrap()),
                        None => ("404 Not Found", b"{}".to_vec()),
                    }
                } else if path == "/dl/SHA256SUMS" {
                    let r = rels
                        .iter()
                        .find(|r| r["tag_name"] == tag)
                        .unwrap_or(&rels[0]);
                    (
                        "200 OK",
                        r["_sums"].as_str().unwrap_or("").as_bytes().to_vec(),
                    )
                } else if path.starts_with("/dl/") {
                    ("200 OK", b"lucid-new-binary".to_vec())
                } else {
                    ("404 Not Found", b"{}".to_vec())
                };
                let head = format!(
                    "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    status,
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
                let _ = stream.flush();
            });
        }
    });
    base
}

#[test]
fn release_audit_and_update_checks_against_mock_api() {
    let base = spawn_mock_releases();
    let tmp = tmpdir("update");
    let home = tmp.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let (envs, removes) = isolated_env(&home);
    let mut all_envs: Vec<(String, String)> = envs;
    all_envs.push(("LUCID_UPDATE_API".to_string(), base.clone()));
    let env_refs: Vec<(&str, &str)> = all_envs
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let rm_refs: Vec<&str> = removes.iter().map(|s| s.as_str()).collect();

    // release-audit: v4.2.0 is latest and highest, all assets present, v3.0.0 legacy empty allowed
    let (code, out, err) = run_env(
        &["release-audit", "--repo", "mock/mock"],
        &env_refs,
        &rm_refs,
    );
    assert_eq!(code, 0, "{}\n{}", out, err);
    assert!(
        out.contains("ok    latest-resolves        v4.2.0"),
        "{}",
        out
    );
    assert!(out.contains("ok    latest-is-highest"), "{}", out);
    assert!(out.contains("ok    latest-assets"), "{}", out);
    assert!(out.contains("ok    releases-have-assets"), "{}", out);
    assert!(out.contains("ok    assets-nonzero"), "{}", out);
    assert!(out.contains("ok    binary-not-ahead"), "{}", out);
    assert!(out.contains("release-audit: PASS (6/6 checks)"), "{}", out);

    // update --check: latest is newer than the binary
    let (code, out, err) = run_env(&["update", "--check"], &env_refs, &rm_refs);
    assert_eq!(code, 0, "{}\n{}", out, err);
    assert!(
        out.contains("update available: v4.0.0 -> v4.2.0"),
        "{}",
        out
    );

    // update --check --version 4.0.0: up to date
    let (code, out, _) = run_env(
        &["update", "--check", "--version", "4.0.0"],
        &env_refs,
        &rm_refs,
    );
    assert_eq!(code, 0);
    assert!(
        out.contains("up to date: v4.0.0 (latest v4.0.0)"),
        "{}",
        out
    );

    // downgrade refused without --force
    let (code, _, err) = run_env(&["update", "--version", "3.9.0"], &env_refs, &rm_refs);
    assert_eq!(code, 1);
    assert!(
        err.contains("refusing downgrade 4.0.0 -> v3.9.0"),
        "{}",
        err
    );

    // checksum mismatch aborts before touching the binary
    let (code, _, err) = run_env(&["update", "--version", "4.2.0"], &env_refs, &rm_refs);
    assert_eq!(code, 1);
    assert!(err.contains("checksum mismatch for"), "{}", err);
    let _ = std::fs::remove_dir_all(&tmp);
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        let dest = to.join(e.file_name());
        if p.is_dir() {
            copy_dir(&p, &dest);
        } else {
            std::fs::copy(&p, &dest).unwrap();
        }
    }
}
