//! End-to-end L3 tests against the real `lucid` binary. Verifies binary-only
//! runtime (never reads `.textproto` or `Domains/`), explicit install selectors,
//! draft opt-in, large-output temp file handling, and pure-Rust `check` commands.

use lucid_core::v6::{
    Artifact, ArtifactKind, Check, Component, Domain, DomainStatus, EvidenceRef, Guide, Medium,
    Principle, Source, SourceKind, Step, DEFAULT_PRECEDENCE,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("lucid-cli-l3-{tag}-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

fn run_lucid(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lucid"))
        .args(args)
        .output()
        .expect("run lucid binary")
}

fn assert_ok(out: &Output) -> String {
    assert!(
        out.status.success(),
        "lucid failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn sample_domain(id: &str, title: &str, status: DomainStatus, long_steps: bool) -> Domain {
    let n_steps = if long_steps { 60 } else { 2 };
    let steps = (0..n_steps)
        .map(|i| Step {
            instruction: format!(
                "Record manifold pressure reading {i} before opening valve on assembly {i} and log the dial position carefully for audit trail verification"
            ),
            condition: "always".into(),
            expected: format!("Pressure entry {i} matches the calibration sheet tolerance table row"),
        })
        .collect();
    Domain {
        id: id.into(),
        title: title.into(),
        description: format!("{title} craft procedures. DO NOT trigger for software."),
        theme: "software".into(),
        status,
        precedence: DEFAULT_PRECEDENCE.into(),
        workflow: "1. Inspect gauge. 2. Apply procedure. 3. Log result.".into(),
        primary_medium: Medium::Procedure,
        triggers: vec!["manifold gauge".into()],
        aliases: Vec::new(),
        exclusions: Vec::new(),
        related_domains: Vec::new(),
        standards: vec![Source {
            id: "gauge-manual".into(),
            kind: SourceKind::Standard,
            title: "Industrial Manifold Gauge Standard".into(),
            url: "https://example.org/gauge".into(),
            locator: "Section 2.4".into(),
            quote: "Manifold pressure differentials must be logged before and after every valve adjustment cycle.".into(),
            path: String::new(),
            retrieved_at: "2026-12-20".into(),
            sha256: String::new(),
        }],
        practitioner_notes: Vec::new(),
        components: vec![Component {
            id: "pressure-control".into(),
            title: "Pressure Control".into(),
            summary: "Manifold pressure regulation.".into(),
            boundary: "Excludes hydraulic pump rebuilds.".into(),
            depends_on: Vec::new(),
            entry_principle: "p-manifold-zero".into(),
            principles: vec![Principle {
                id: "p-manifold-zero".into(),
                name: "Manifold Zero Law".into(),
                law: "Keep manifold gauge zeroed before every valve adjustment.".into(),
                why: "Drifted zero offsets hide pressure surges that crack seals.".into(),
                how: "Close the bypass valve and turn the zeroing screw to zero.".into(),
                scope: "Applies to mechanical differential manifolds on benches.".into(),
                break_allowed: false,
                deliberate_break: None,
                evidence: vec![EvidenceRef {
                    source_id: "gauge-manual".into(),
                    relevance: "Section 2.4 defines zeroing sequence and tolerance limits.".into(),
                }],
                related_guides: Vec::new(),
                guides: vec![Guide {
                    id: "g-manifold-zero".into(),
                    principle_id: "p-manifold-zero".into(),
                    variant: String::new(),
                    title: format!("{title} manifold zero procedure"),
                    when: "When gauge dial reads non-zero at rest".into(),
                    when_not: "Do not adjust during active pressure testing".into(),
                    prerequisites: vec!["Closed bypass valve".into()],
                    steps,
                    artifacts: vec![Artifact {
                        kind: ArtifactKind::WorkedExample,
                        label: "Zeroing log".into(),
                        language: String::new(),
                        body: "Before: dial read 0.3 bar at rest.\nAfter: dial read 0.0 bar after two screw turns.".into(),
                        path: String::new(),
                    }],
                    fallbacks: Vec::new(),
                    pitfalls: vec!["Leaving bypass open masks zero drift".into()],
                    verify: vec![Check {
                        method: "gauge dial check".into(),
                        pass_condition: "Dial reads 0.00 bar twice".into(),
                        limit: "Does not calibrate internal spring linearity".into(),
                        command: String::new(),
                    }],
                    sources: vec!["gauge-manual".into()],
                    see_also: Vec::new(),
                }],
            }],
        }],
        schema_version: "6".into(),
    }
}

/// Write canonical v6 folder layout so `load_domain` can read it.
fn write_domain(root: &Path, d: &Domain) -> PathBuf {
    let dir = root.join(&d.id);
    let mut dm = d.clone();
    dm.components = Vec::new();
    dm.standards = Vec::new();
    write(&dir.join("DOMAIN.textproto"), dm.to_textproto().as_bytes());
    for s in &d.standards {
        write(
            &dir.join("Standards").join(format!("{}.textproto", s.id)),
            s.to_textproto().as_bytes(),
        );
    }
    let c = &d.components[0];
    let mut cm = c.clone();
    cm.principles = Vec::new();
    write(
        &dir.join(&c.id).join("COMPONENT.textproto"),
        cm.to_textproto().as_bytes(),
    );
    for p in &c.principles {
        let pdir = dir.join(&c.id).join("Principles").join(&p.id);
        let mut pm = p.clone();
        pm.guides = Vec::new();
        write(
            &pdir.join("PRINCIPLE.textproto"),
            pm.to_textproto().as_bytes(),
        );
        for g in &p.guides {
            write(
                &pdir.join("Guides").join(format!("{}.textproto", g.id)),
                g.to_textproto().as_bytes(),
            );
        }
    }
    dir
}

#[test]
fn binary_only_runtime_install_search_retrieve_list_index_show_and_large_output() {
    let tmp = TempDir::new("e2e");
    let domains_root = tmp.path().join("Domains");
    // Use draft status for the minimal fixture so L3/L4 content substance is not required by compile.
    let mut draft = sample_domain("gauge-draft", "Gauge Draft", DomainStatus::Draft, true);
    draft.standards[0].quote = "short".into();
    write_domain(&domains_root, &draft);

    // 1. `gate` default (L1/L2 on drafts) succeeds; explicit `--tier L3` on draft fails.
    assert_ok(&run_lucid(&[
        "gate",
        "--domains",
        domains_root.to_str().unwrap(),
    ]));
    let forced = run_lucid(&[
        "gate",
        "--domains",
        domains_root.to_str().unwrap(),
        "--tier",
        "L3",
    ]);
    assert!(
        !forced.status.success(),
        "explicit --tier L3 on bad draft must fail"
    );

    // 2. `install` without a selector fails; with --domains path-like value fails with hint.
    let skills_root = tmp.path().join("skills");
    let no_sel = run_lucid(&[
        "install",
        "--source",
        domains_root.to_str().unwrap(),
        "--root",
        skills_root.to_str().unwrap(),
    ]);
    assert!(!no_sel.status.success());
    let path_like = run_lucid(&[
        "install",
        "--source",
        domains_root.to_str().unwrap(),
        "--domains",
        domains_root.to_string_lossy().replace('\\', "/").as_str(),
        "--root",
        skills_root.to_str().unwrap(),
    ]);
    assert!(!path_like.status.success());

    // 3. Install router + updater only (explicit --router, no domain skills).
    let router_only = tmp.path().join("router-only");
    assert_ok(&run_lucid(&[
        "install",
        "--router",
        "--source",
        domains_root.to_str().unwrap(),
        "--root",
        router_only.to_str().unwrap(),
    ]));
    assert!(router_only.join("lucid/SKILL.md").is_file());
    assert!(router_only.join("lucid-updater/SKILL.md").is_file());
    assert!(!router_only.join("gauge-draft").exists());

    // 4. Install explicit domain with --include-draft plus router; skip updater with --no-updater.
    let domains_arg = domains_root.to_str().unwrap();
    let skills_arg = skills_root.to_str().unwrap();
    assert_ok(&run_lucid(&[
        "install",
        "--domains",
        "gauge-draft",
        "--include-draft",
        "--router",
        "--no-updater",
        "--source",
        domains_arg,
        "--root",
        skills_arg,
    ]));
    let pack_path = skills_root.join("gauge-draft/skill.pb");
    let skill_md_path = skills_root.join("gauge-draft/SKILL.md");
    assert!(pack_path.is_file() && skill_md_path.is_file());
    assert!(!skills_root.join("gauge-draft/DOMAIN.textproto").exists());
    assert!(!skills_root.join("lucid-updater").exists());
    let skill_md = fs::read_to_string(&skill_md_path).unwrap();
    assert!(skill_md.contains("lucid: domain") && skill_md.contains("g-manifold-zero"));

    // 5. Delete source tree entirely and drop decoy .textproto + Domains/ next to packs.
    // Runtime must work purely from skill.pb.
    fs::remove_dir_all(&domains_root).unwrap();
    write(
        &skills_root.join("Domains/gauge-draft/DOMAIN.textproto"),
        b"not valid textproto {{{",
    );
    let pack_str = pack_path.to_str().unwrap();

    let search = assert_ok(&run_lucid(&[
        "search",
        "manifold gauge",
        "--pack",
        pack_str,
    ]));
    assert!(
        search.contains("g-manifold-zero"),
        "search output: {search}"
    );

    let retrieve = assert_ok(&run_lucid(&[
        "retrieve",
        "g-manifold-zero",
        "--pack",
        pack_str,
    ]));
    assert!(retrieve.contains("PRINCIPLE:") && retrieve.contains("Manifold Zero Law"));
    // Large output (>9 KB) also writes full text to a temp file and prints Read-tool instruction.
    assert!(
        retrieve.contains("Full output written to"),
        "expected large-output notice: {}",
        &retrieve[..retrieve.len().min(500)]
    );

    let list = assert_ok(&run_lucid(&["list", "--pack", pack_str]));
    assert!(list.contains("pressure-control") && list.contains("g-manifold-zero"));

    let show = assert_ok(&run_lucid(&[
        "show",
        "principle",
        "gauge-draft/pressure-control/p-manifold-zero",
        "--pack",
        pack_str,
    ]));
    assert!(show.contains("g-manifold-zero"));

    let index = assert_ok(&run_lucid(&[
        "index",
        "--root",
        skills_arg,
        "--include-draft",
    ]));
    assert!(index.contains("gauge-draft"), "index output: {index}");

    // 6. `check` prose and pack subcommands return non-zero on findings, zero on clean input.
    let clean_prose = tmp.path().join("clean.txt");
    write(
        &clean_prose,
        b"Close the bypass valve and record the gauge dial reading.\n",
    );
    assert_ok(&run_lucid(&[
        "check",
        "prose",
        clean_prose.to_str().unwrap(),
    ]));

    let bad_prose = tmp.path().join("bad.txt");
    write(&bad_prose, b"Leverage a seamless workflow.\n");
    let bad_check = run_lucid(&["check", "prose", bad_prose.to_str().unwrap()]);
    assert!(!bad_check.status.success());
    assert!(String::from_utf8_lossy(&bad_check.stdout).contains("keepWhen:"));

    assert_ok(&run_lucid(&["check", "pack", pack_str]));
    let corrupt = tmp.path().join("corrupt.skill.pb");
    write(&corrupt, b"not a valid skill pack");
    assert!(!run_lucid(&["check", "pack", corrupt.to_str().unwrap()])
        .status
        .success());
}

#[test]
fn compile_is_deterministic_and_default_install_excludes_draft() {
    let tmp = TempDir::new("det");
    let domains_root = tmp.path().join("Domains");
    let d1 = sample_domain("alpha-gauge", "Alpha Gauge", DomainStatus::Draft, false);
    write_domain(&domains_root, &d1);

    let out1 = tmp.path().join("out1");
    let out2 = tmp.path().join("out2");
    assert_ok(&run_lucid(&[
        "compile",
        "--source",
        domains_root.to_str().unwrap(),
        "--out",
        out1.to_str().unwrap(),
    ]));
    assert_ok(&run_lucid(&[
        "compile",
        "--source",
        domains_root.to_str().unwrap(),
        "--out",
        out2.to_str().unwrap(),
    ]));
    assert_eq!(
        fs::read(out1.join("alpha-gauge.skill.pb")).unwrap(),
        fs::read(out2.join("alpha-gauge.skill.pb")).unwrap()
    );

    // `--all` on all-draft corpus installs zero domain folders by default, then
    // `--include-draft` installs the draft pack.
    let skills_all = tmp.path().join("skills-all");
    let r1 = assert_ok(&run_lucid(&[
        "install",
        "--all",
        "--no-updater",
        "--source",
        domains_root.to_str().unwrap(),
        "--root",
        skills_all.to_str().unwrap(),
    ]));
    assert!(
        r1.contains("0 domain(s)"),
        "expected 0 default active installs: {r1}"
    );
    assert!(!skills_all.join("alpha-gauge").exists());

    assert_ok(&run_lucid(&[
        "install",
        "--all",
        "--include-draft",
        "--no-updater",
        "--source",
        domains_root.to_str().unwrap(),
        "--root",
        skills_all.to_str().unwrap(),
    ]));
    assert!(skills_all.join("alpha-gauge/skill.pb").is_file());
}

#[test]
fn install_domain_id_matching_a_local_directory_name_succeeds() {
    // Regression: running `lucid install --domains cli` from the repo root used to
    // fail because `Path::new("cli").is_dir()` matched the `cli/` crate folder.
    let tmp = TempDir::new("cwd-collision");
    let domains_root = tmp.path().join("Domains");
    let d = sample_domain("cli", "CLI Sample", DomainStatus::Draft, false);
    write_domain(&domains_root, &d);
    // Create a sibling folder literally named `cli` in cwd.
    fs::create_dir_all(tmp.path().join("cli")).unwrap();

    let skills_root = tmp.path().join("out-skills");
    let out = Command::new(env!("CARGO_BIN_EXE_lucid"))
        .current_dir(tmp.path())
        .args([
            "install",
            "--domains",
            "cli",
            "--include-draft",
            "--no-updater",
            "--source",
            domains_root.to_str().unwrap(),
            "--root",
            skills_root.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(skills_root.join("cli/skill.pb").is_file());
}

#[test]
fn search_next_hint_prints_concrete_pack_path_and_no_placeholder() {
    // Use an active domain compiled from the repo source tree into a temp dir.
    let tmp = std::env::temp_dir().join(format!("lucid-hint-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    assert_ok(&run_lucid(&[
        "install",
        "--domains",
        "art-history",
        "--source",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../Domains"),
        "--root",
        tmp.to_str().unwrap(),
        "--no-updater",
    ]));
    let s = run_lucid(&[
        "search",
        "formal elements line colour",
        "--root",
        tmp.to_str().unwrap(),
        "--top",
        "3",
    ]);
    let stdout = String::from_utf8_lossy(&s.stdout);
    assert!(
        s.status.success(),
        "search failed: {}",
        String::from_utf8_lossy(&s.stderr)
    );
    assert!(
        !stdout.contains("<domain-pack-path>"),
        "placeholder leaked: {stdout}"
    );
    assert!(
        stdout.contains("next: lucid retrieve "),
        "missing next hint: {stdout}"
    );
    assert!(
        stdout.contains("art-history/skill.pb"),
        "missing concrete pack path: {stdout}"
    );
    let _ = std::fs::remove_dir_all(&tmp);
}
