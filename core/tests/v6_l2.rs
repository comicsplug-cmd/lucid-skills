use lucid_core::sha256::sha256_hex;
use lucid_core::v6::compile::{compile_all, compile_domain_dir};
use lucid_core::v6::gate::{check_corpus, check_domain_dir, valid_ident};
use lucid_core::v6::migrate::migrate_corpus;
use lucid_core::v6::store::{load_all, load_domain};
use lucid_core::v6::{decode_pack, ArtifactKind, DomainStatus};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("lucid-v6-l2-{tag}-{}-{n}", std::process::id()));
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

fn write(rel: &str, body: &str, root: &Path) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, body).unwrap();
}

fn write_valid_v6_domain(root: &Path, domain_id: &str) {
    write(
        &format!("{domain_id}/DOMAIN.textproto"),
        &format!(
            "id: \"{domain_id}\"\ntitle: \"Demo Craft\"\ndescription: \"Demo domain for tests.\"\ntheme: \"software\"\nstatus: DOMAIN_STATUS_ACTIVE\nprecedence: \"safety > law\"\nworkflow: \"Retrieve core guide then act.\"\nschema_version: \"6\"\n"
        ),
        root,
    );
    write(
        &format!("{domain_id}/Standards/std-one.textproto"),
        "id: \"std-one\"\nkind: SOURCE_KIND_SPECIFICATION\ntitle: \"Spec One\"\nurl: \"https://example.com/spec\"\nlocator: \"Sec 1\"\nquote: \"An external quote of sufficient length to be meaningful and verbatim.\"\n",
        root,
    );
    write(
        &format!("{domain_id}/Practitioner-Notes/note-one.textproto"),
        "id: \"note-one\"\nkind: SOURCE_KIND_PRACTITIONER_NOTE\ntitle: \"Note One\"\nurl: \"https://example.com/note\"\nlocator: \"Note\"\nquote: \"Practitioner note quote with enough characters to count as substantive.\"\n",
        root,
    );

    write_principle(
        root,
        domain_id,
        "alpha",
        "law-one",
        "guide-one",
        "std-one",
        "",
    );
    write_principle(
        root,
        domain_id,
        "beta",
        "law-two",
        "guide-two",
        "std-one",
        "",
    );
}

fn write_principle(
    root: &Path,
    domain_id: &str,
    comp: &str,
    prin: &str,
    guide: &str,
    ev_src: &str,
    variant: &str,
) {
    let comp_path = format!("{domain_id}/{comp}/COMPONENT.textproto");
    if !root.join(&comp_path).is_file() {
        let title = comp.to_string();
        write(
            &comp_path,
            &format!(
                "id: \"{comp}\"\ntitle: \"{title}\"\nsummary: \"Summary of {comp}.\"\nboundary: \"Boundary of {comp}.\"\nentry_principle: \"{prin}\"\n"
            ),
            root,
        );
    }
    write(
        &format!("{domain_id}/{comp}/Principles/{prin}/PRINCIPLE.textproto"),
        &format!(
            "id: \"{prin}\"\nname: \"{prin} name\"\nlaw: \"Law of {prin}.\"\nwhy: \"Why {prin} fails.\"\nhow: \"How to apply {prin}.\"\nscope: \"Scope of {prin}.\"\nbreak_allowed: true\ndeliberate_break {{\n  condition: \"Condition of {prin}.\"\n  justification: \"Justification of {prin}.\"\n  cost_or_risk: \"Cost of {prin}.\"\n}}\nevidence {{\n  source_id: \"{ev_src}\"\n  relevance: \"Supports {prin} law mechanism.\"\n}}\n"
        ),
        root,
    );
    let variant_line = if variant.is_empty() {
        String::new()
    } else {
        format!("variant: \"{variant}\"\n")
    };
    write(
        &format!(
            "{domain_id}/{comp}/Principles/{prin}/Guides/{guide}.textproto"
        ),
        &format!(
            "id: \"{guide}\"\nprinciple_id: \"{prin}\"\n{variant_line}title: \"Guide {guide}\"\nwhen: \"When {prin} applies.\"\nwhen_not: \"When not to use {prin}.\"\nsteps {{\n  instruction: \"Do the thing\"\n  condition: \"always\"\n  expected: \"Thing is done\"\n}}\nartifacts {{\n  kind: ARTIFACT_KIND_CODE\n  label: \"Example\"\n  language: \"rust\"\n  body: \"fn run() -> u8 {{ 1 }}\"\n}}\npitfalls: \"Pitfall of {prin}\"\nverify {{\n  method: \"inspect\"\n  pass_condition: \"Pass condition\"\n  limit: \"Blind spot\"\n}}\nsources: \"{ev_src}\"\n"
        ),
        root,
    );
}

fn make_valid_domain() -> (TempDir, PathBuf) {
    let tmp = TempDir::new("valid");
    write_valid_v6_domain(tmp.path(), "demo-craft");
    // Make beta depend on alpha cleanly.
    let beta_comp = tmp.path().join("demo-craft/beta/COMPONENT.textproto");
    let text = fs::read_to_string(&beta_comp).unwrap();
    fs::write(&beta_comp, format!("{text}depends_on: \"alpha\"\n")).unwrap();
    let domain_dir = tmp.path().join("demo-craft");
    (tmp, domain_dir)
}

fn append_file(path: &Path, extra: &str) {
    let mut s = fs::read_to_string(path).unwrap();
    s.push_str(extra);
    fs::write(path, s).unwrap();
}

fn issues_text(issues: &[lucid_core::v6::gate::GateIssue]) -> String {
    issues
        .iter()
        .map(|i| format!("{} {}: {}", i.tier.as_str(), i.path, i.message))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn kebab_ident_rule_matches_spec() {
    assert!(valid_ident("a"));
    assert!(valid_ident("abc-123-def"));
    for bad in ["", "-a", "a-", "a--b", "a_b", "Abc", "a_b-c", "a/b", "é"] {
        assert!(!valid_ident(bad), "{bad} should be invalid");
    }
}

#[test]
fn valid_domain_passes_l1_l2_and_compiles_losslessly() {
    let (tmp, dir) = make_valid_domain();
    let issues = check_domain_dir(&dir, true, true);
    assert!(
        issues.is_empty(),
        "unexpected issues:\n{}",
        issues_text(&issues)
    );
    let (_, corpus_issues) = check_corpus(tmp.path(), true, true);
    assert!(corpus_issues.is_empty(), "{}", issues_text(&corpus_issues));

    let loaded = load_domain(&dir).unwrap();
    let (id, bytes1) = compile_domain_dir(&dir, "abc123").unwrap();
    let (_, bytes2) = compile_domain_dir(&dir, "abc123").unwrap();
    assert_eq!(id, "demo-craft");
    assert_eq!(bytes1, bytes2);
    assert_eq!(decode_pack(&bytes1).unwrap(), loaded);
}

#[test]
fn l1_rejects_inline_lists_bad_ident_missing_scalars_and_banned_files() {
    // Inline guides in PRINCIPLE.textproto
    let (_t, dir) = make_valid_domain();
    append_file(
        &dir.join("alpha/Principles/law-one/PRINCIPLE.textproto"),
        "guides { id: \"inline\" }\n",
    );
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(txt.contains("guides") && txt.contains("embedded"), "{txt}");

    // Inline standards in DOMAIN.textproto
    let (_t, dir) = make_valid_domain();
    append_file(&dir.join("DOMAIN.textproto"), "standards { id: \"x\" }\n");
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(
        txt.contains("standards") && txt.contains("embedded"),
        "{txt}"
    );

    // Underscore principle id fails L1 kebab rule
    let (_t, dir) = make_valid_domain();
    let pp = dir.join("alpha/Principles/law-one/PRINCIPLE.textproto");
    let s = fs::read_to_string(&pp)
        .unwrap()
        .replace("id: \"law-one\"", "id: \"law_one\"");
    fs::write(&pp, s).unwrap();
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(txt.contains("kebab-case"), "{txt}");

    // Missing required scalar title
    let (_t, dir) = make_valid_domain();
    let dp = dir.join("DOMAIN.textproto");
    let s = fs::read_to_string(&dp)
        .unwrap()
        .replace("title: \"Demo Craft\"\n", "");
    fs::write(&dp, s).unwrap();
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(txt.contains("'title' is empty"), "{txt}");

    // Missing status field on disk
    let (_t, dir) = make_valid_domain();
    let dp = dir.join("DOMAIN.textproto");
    let s = fs::read_to_string(&dp)
        .unwrap()
        .replace("status: DOMAIN_STATUS_ACTIVE\n", "");
    fs::write(&dp, s).unwrap();
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(txt.contains("status"), "{txt}");

    // Unknown field and duplicate singular field rejected by strict textproto
    let (_t, dir) = make_valid_domain();
    append_file(&dir.join("DOMAIN.textproto"), "bogus_field: \"x\"\n");
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(txt.contains("bogus_field"), "{txt}");

    let (_t, dir) = make_valid_domain();
    append_file(&dir.join("DOMAIN.textproto"), "title: \"Second\"\n");
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(txt.contains("duplicate field 'title'"), "{txt}");

    // Banned files (.json, Default.md) and legacy SKILL.textproto
    let (_t, dir) = make_valid_domain();
    write("demo-craft/notes.json", "{}", dir.parent().unwrap());
    write("demo-craft/Default.md", "# no", dir.parent().unwrap());
    write(
        "demo-craft/SKILL.textproto",
        "domain: \"demo-craft\"",
        dir.parent().unwrap(),
    );
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(txt.contains(".json"), "{txt}");
    assert!(
        txt.contains("Default.md") || txt.contains("default.md"),
        "{txt}"
    );
    assert!(txt.contains("SKILL.textproto"), "{txt}");

    // Wrong source folder for kind
    let (_t, dir) = make_valid_domain();
    let note = fs::read_to_string(dir.join("Practitioner-Notes/note-one.textproto")).unwrap();
    fs::remove_file(dir.join("Practitioner-Notes/note-one.textproto")).unwrap();
    write(
        "demo-craft/Standards/note-one.textproto",
        &note,
        dir.parent().unwrap(),
    );
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(txt.contains("does not belong in Standards/"), "{txt}");

    // File stem must equal id
    let (_t, dir) = make_valid_domain();
    let src = fs::read_to_string(dir.join("Standards/std-one.textproto")).unwrap();
    fs::remove_file(dir.join("Standards/std-one.textproto")).unwrap();
    write(
        "demo-craft/Standards/renamed-file.textproto",
        &src,
        dir.parent().unwrap(),
    );
    let txt = issues_text(&check_domain_dir(&dir, true, false));
    assert!(txt.contains("file stem"), "{txt}");
}

#[test]
fn l2_graph_and_reference_rules_all_enforced() {
    // L2.1 guide.principle_id mismatch
    let (_t, dir) = make_valid_domain();
    let gp = dir.join("alpha/Principles/law-one/Guides/guide-one.textproto");
    let s = fs::read_to_string(&gp)
        .unwrap()
        .replace("principle_id: \"law-one\"", "principle_id: \"wrong\"");
    fs::write(&gp, s).unwrap();
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("guide.principle_id"), "{txt}");

    // L2.2 two core guides (variant empty) rejected
    let (_t, dir) = make_valid_domain();
    let extra = "id: \"guide-extra\"\nprinciple_id: \"law-one\"\ntitle: \"Extra\"\n";
    write(
        "demo-craft/alpha/Principles/law-one/Guides/guide-extra.textproto",
        extra,
        dir.parent().unwrap(),
    );
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("exactly one default core guide"), "{txt}");

    // L2.2 duplicate variant slugs rejected
    let (_t, dir) = make_valid_domain();
    let gdir = dir.join("alpha/Principles/law-one/Guides");
    let g1 = fs::read_to_string(gdir.join("guide-one.textproto")).unwrap();
    let v1 = g1
        .replace("id: \"guide-one\"", "id: \"guide-v1\"")
        .replace("title:", "variant: \"audit\"\ntitle:");
    let v2 = g1
        .replace("id: \"guide-one\"", "id: \"guide-v2\"")
        .replace("title:", "variant: \"audit\"\ntitle:");
    fs::write(gdir.join("guide-v1.textproto"), v1).unwrap();
    fs::write(gdir.join("guide-v2.textproto"), v2).unwrap();
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("duplicate guide variant 'audit'"), "{txt}");

    // L2.3 dangling evidence source id + duplicate source id across both folders
    let (_t, dir) = make_valid_domain();
    let pp = dir.join("alpha/Principles/law-one/PRINCIPLE.textproto");
    append_file(
        &pp,
        "evidence { source_id: \"ghost-source\" relevance: \"x\" }\n",
    );
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("ghost-source"), "{txt}");

    let (_t, dir) = make_valid_domain();
    let note = fs::read_to_string(dir.join("Practitioner-Notes/note-one.textproto")).unwrap();
    write(
        "demo-craft/Standards/note-one.textproto",
        &note.replace("SOURCE_KIND_PRACTITIONER_NOTE", "SOURCE_KIND_SPECIFICATION"),
        dir.parent().unwrap(),
    );
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("not globally unique"), "{txt}");

    // L2.4 guide.sources must be in principle.evidence (even when source exists in store)
    let (_t, dir) = make_valid_domain();
    let gp = dir.join("alpha/Principles/law-one/Guides/guide-one.textproto");
    append_file(&gp, "sources: \"note-one\"\n");
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(
        txt.contains("'note-one' is not in principle.evidence"),
        "{txt}"
    );

    // L2.4 dangling related_guides and see_also
    let (_t, dir) = make_valid_domain();
    append_file(
        &dir.join("alpha/Principles/law-one/PRINCIPLE.textproto"),
        "related_guides: \"other-domain/guide-x\"\n",
    );
    append_file(&gp_path(&dir), "see_also: \"missing-guide\"\n");
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(
        txt.contains("related_guides id 'other-domain/guide-x'"),
        "{txt}"
    );
    assert!(txt.contains("see_also id 'missing-guide'"), "{txt}");

    // L2.5 depends_on unknown component and cycle
    let (_t, dir) = make_valid_domain();
    append_file(
        &dir.join("beta/COMPONENT.textproto"),
        "depends_on: \"alpha\"\ndepends_on: \"ghost-comp\"\n",
    );
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("ghost-comp"), "{txt}");

    let (_t, dir) = make_valid_domain();
    append_file(
        &dir.join("alpha/COMPONENT.textproto"),
        "depends_on: \"beta\"\n",
    );
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(
        txt.contains("cycle detected") && txt.contains("alpha -> beta -> alpha"),
        "{txt}"
    );

    // L2.7 Source.path missing, sha256 mismatch, path escape, Artifact.path missing
    let (_t, dir) = make_valid_domain();
    write(
        "demo-craft/Assets/local.html",
        "<html>body</html>",
        dir.parent().unwrap(),
    );
    append_file(
        &dir.join("Standards/std-one.textproto"),
        "path: \"Assets/local.html\"\nsha256: \"0000000000000000000000000000000000000000000000000000000000000000\"\n",
    );
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("does not match file bytes hash"), "{txt}");

    let (_t, dir) = make_valid_domain();
    append_file(
        &dir.join("Standards/std-one.textproto"),
        "path: \"Assets/missing.html\"\nsha256: \"aa\"\n",
    );
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("does not exist"), "{txt}");

    let (_t, dir) = make_valid_domain();
    append_file(
        &dir.join("Standards/std-one.textproto"),
        "path: \"../escape.txt\"\n",
    );
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("escapes") || txt.contains("invalid"), "{txt}");

    let (_t, dir) = make_valid_domain();
    append_file(&dir.join("alpha/Principles/law-one/Guides/guide-one.textproto"), "artifacts { kind: ARTIFACT_KIND_SPECIMEN label: \"s\" path: \"Assets/missing-artifact.html\" }\n");
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("Artifact.path"), "{txt}");

    // L2.8 unknown theme
    let (_t, dir) = make_valid_domain();
    let dp = dir.join("DOMAIN.textproto");
    let s = fs::read_to_string(&dp)
        .unwrap()
        .replace("theme: \"software\"", "theme: \"spaceships\"");
    fs::write(&dp, s).unwrap();
    let txt = issues_text(&check_domain_dir(&dir, true, true));
    assert!(txt.contains("known theme"), "{txt}");

    // L2.6 related_domains and redirect_domain are advisory only (never fail)
    let (_t, dir) = make_valid_domain();
    append_file(
        &dir.join("DOMAIN.textproto"),
        "related_domains: \"totally-uninstalled-domain\"\nexclusions { topic: \"Other topic\" redirect_domain: \"not-installed\" }\n",
    );
    let issues = check_domain_dir(&dir, true, true);
    assert!(
        issues.is_empty(),
        "advisory refs must not fail:\n{}",
        issues_text(&issues)
    );
    let out = dir.parent().unwrap().join("packs");
    let packs = compile_all(dir.parent().unwrap(), &out, "").unwrap();
    assert_eq!(packs.len(), 1);
    assert!(out.join("demo-craft.skill.pb").is_file());
}

fn gp_path(dir: &Path) -> PathBuf {
    dir.join("alpha/Principles/law-one/Guides/guide-one.textproto")
}

#[test]
fn compiler_fails_closed_and_writes_nothing_on_gate_failure() {
    let tmp = TempDir::new("fail-closed");
    write_valid_v6_domain(tmp.path(), "good-domain");
    write_valid_v6_domain(tmp.path(), "bad-domain");
    append_file(
        &tmp.path()
            .join("bad-domain/alpha/Principles/law-one/PRINCIPLE.textproto"),
        "evidence { source_id: \"missing\" relevance: \"x\" }\n",
    );
    let out = tmp.path().join("out");
    let err = compile_all(tmp.path(), &out, "").unwrap_err();
    assert!(err.to_string().contains("missing"), "{err}");
    let produced = if out.exists() {
        fs::read_dir(&out).unwrap().count()
    } else {
        0
    };
    assert_eq!(
        produced, 0,
        "no packs may be written when corpus fails gate"
    );
}

fn write_v5_domain(root: &Path, rel: &str, domain: &str, with_local_sources: bool) {
    write(
        &format!("{rel}/SKILL.textproto"),
        &format!(
            "domain: \"{domain}\"\ndescription: \"{domain} craft: do useful work. Trigger immediately for: layout gap, alignment. DO NOT trigger for: screen visuals (ui), backend services (backend).\"\npreamble: \"Name the default and its opposite.\"\ncode_languages: \"rust\"\n"
        ),
        root,
    );
    write(
        &format!("{rel}/comp_one/COMPONENT.textproto"),
        "id: \"comp_one\"\nsummary: \"First component summary.\"\n",
        root,
    );
    for (prin, guide) in [("rule_one", "g-one"), ("rule-one", "g-two")] {
        let src_field = if with_local_sources {
            String::new()
        } else {
            "practitioner_notes: \"local_case\"\n".to_string()
        };
        write(
            &format!("{rel}/comp_one/Principles/{prin}/PRINCIPLE.textproto"),
            &format!(
                "id: \"{prin}\"\nname: \"Rule {prin}\"\nlaw: \"Law of {prin}\"\nwhy: \"Why {prin}\"\nhow: \"How {prin}\"\ndeliberate_break: \"Break {prin} when scale differs.\"\n{src_field}"
            ),
            root,
        );
        write(
            &format!("{rel}/comp_one/Principles/{prin}/Guides/{guide}.textproto"),
            &format!(
                "id: \"{guide}\"\ntitle: \"Do {guide}\"\nwhen: \"When needed\"\nsteps: \"List the groups\"\nsteps: \"Set the gap\"\ncode {{\n  language: \"rust\"\n  body: \"fn gap() -> u32 {{ 8 }}\"\n}}\npitfalls: \"Too wide\"\nverify: \"Gap is even\"\nsources: \"local_case\"\n"
            ),
            root,
        );
        if with_local_sources {
            write(
                &format!("{rel}/comp_one/Principles/{prin}/Practitioner-Notes/local_case.textproto"),
                "id: \"local_case\"\ntitle: \"Local case note\"\npath: \"Practitioner-Notes/case.html\"\nlocator: \"Case 1\"\nquote: \"Case study quote with enough substance for the case study.\"\n",
                root,
            );
            write(
                &format!("{rel}/comp_one/Principles/{prin}/Practitioner-Notes/case.html"),
                &format!("<html><body>{prin} case</body></html>"),
                root,
            );
        }
    }
    if !with_local_sources {
        write(
            &format!("{rel}/Practitioner-Notes/local_case.textproto"),
            "id: \"local_case\"\ntitle: \"Local case note\"\npath: \"Practitioner-Notes/case.html\"\nlocator: \"Case 1\"\nquote: \"Case study quote with enough substance for the case study.\"\n",
            root,
        );
        write(
            &format!("{rel}/Practitioner-Notes/case.html"),
            "<html>domain case</html>",
            root,
        );
    }
}

fn snapshot_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut map = BTreeMap::new();
    fn walk(dir: &Path, base: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else {
                let key = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(key, fs::read(&p).unwrap());
            }
        }
    }
    if root.exists() {
        walk(root, root, &mut map);
    }
    map
}

#[test]
fn migration_handles_underscores_collisions_local_sources_and_assets() {
    let tmp = TempDir::new("migrate-src");
    let src_root = tmp.path().join("Domains");
    // Underscore IDs and kebab collisions (rule_one vs rule-one), principle-local sources.
    write_v5_domain(tmp.path(), "Domains/legacy_domain", "legacy_domain", true);
    let out_a = tmp.path().join("out-a");
    let out_b = tmp.path().join("out-b");
    let s1 = migrate_corpus(&src_root, &out_a).unwrap();
    let s2 = migrate_corpus(&src_root, &out_b).unwrap();
    assert_eq!(s1, s2);
    assert_eq!(s1.total, 1);
    assert_eq!(
        snapshot_tree(&out_a),
        snapshot_tree(&out_b),
        "migration must be deterministic"
    );

    let (_, issues) = check_corpus(&out_a, true, true);
    assert!(
        issues.is_empty(),
        "migrated tree failed L1/L2:\n{}",
        issues_text(&issues)
    );
    let domains = load_all(&out_a).unwrap();
    assert_eq!(domains.len(), 1);
    let d = &domains[0];
    assert_eq!(d.id, "legacy-domain");
    assert_eq!(d.theme, "software");
    assert_eq!(d.triggers, vec!["layout gap", "alignment"]);
    assert!(!d.exclusions.is_empty());
    assert_eq!(d.exclusions[0].redirect_domain, "ui");
    assert!(d.related_domains.contains(&"backend".to_string()));
    assert_eq!(d.components.len(), 1);
    let comp = &d.components[0];
    assert_eq!(comp.id, "comp-one");
    assert_eq!(comp.principles.len(), 2);
    // Two distinct kebab IDs for rule_one and rule-one collision.
    let ids: Vec<&str> = comp.principles.iter().map(|p| p.id.as_str()).collect();
    assert_ne!(ids[0], ids[1]);

    let total_sources = d.standards.len() + d.practitioner_notes.len();
    assert_eq!(
        total_sources, 2,
        "principle-local case.html files differ -> two sources"
    );
    for s in &d.practitioner_notes {
        assert!(s.path.starts_with("Assets/"), "{}", s.path);
        let bytes = fs::read(out_a.join(&d.id).join(&s.path)).unwrap();
        assert_eq!(s.sha256, sha256_hex(&bytes));
    }
    for p in &comp.principles {
        assert!(!p.evidence.is_empty());
        assert!(p.deliberate_break.is_some());
        for g in &p.guides {
            assert_eq!(g.artifacts.len(), 1);
            assert_eq!(g.artifacts[0].kind, ArtifactKind::Code);
            assert_eq!(g.steps.len(), 2);
            assert!(g.steps.iter().all(|st| !st.expected.is_empty()));
            assert!(g.verify.iter().all(|c| !c.limit.is_empty()));
        }
    }
}

#[test]
fn in_place_migration_flattens_draft_dir_atomically() {
    let tmp = TempDir::new("inplace");
    let root = tmp.path().join("Domains");
    write_v5_domain(&root, "active-one", "active-one", false);
    write_v5_domain(&root, "draft/scaffold-one", "scaffold-one", true);
    fs::write(root.join("draft/README.md"), "# Draft domains\n").unwrap();

    let summary = migrate_corpus(&root, &root).unwrap();
    assert_eq!(summary.total, 2);
    assert_eq!(summary.active, 1);
    assert_eq!(summary.draft, 1);
    assert!(!root.join("draft").exists(), "draft folder removed");
    assert!(root.join("active-one/DOMAIN.textproto").is_file());
    assert!(root.join("scaffold-one/DOMAIN.textproto").is_file());
    assert!(!root.join("active-one/SKILL.textproto").exists());

    let domains = load_all(&root).unwrap();
    let scaffold = domains.iter().find(|d| d.id == "scaffold-one").unwrap();
    assert_eq!(scaffold.status, DomainStatus::Draft);
    let (_, issues) = check_corpus(&root, true, true);
    assert!(issues.is_empty(), "{}", issues_text(&issues));

    // Compile all migrated packs and verify loadable binary envelopes.
    let out = tmp.path().join("packs");
    let packs = compile_all(&root, &out, "deadbeef").unwrap();
    assert_eq!(packs.len(), 2);
    for p in &packs {
        let bytes = fs::read(&p.path).unwrap();
        let d = decode_pack(&bytes).unwrap();
        assert_eq!(d.id, p.domain);
    }
}

#[test]
fn failed_migration_leaves_original_untouched() {
    let tmp = TempDir::new("bad-migrate");
    let root = tmp.path().join("Domains");
    write_v5_domain(&root, "broken-domain", "broken-domain", false);
    // Point source path to a missing file -> migration must fail and keep original tree intact.
    fs::write(
        root.join("broken-domain/Practitioner-Notes/local_case.textproto"),
        "id: \"local_case\"\ntitle: \"t\"\npath: \"Practitioner-Notes/does-not-exist.html\"\nlocator: \"l\"\nquote: \"q\"\n",
    )
    .unwrap();
    let before = snapshot_tree(&root);
    let err = migrate_corpus(&root, &root).unwrap_err();
    assert!(err.to_string().contains("does not resolve"), "{err}");
    assert_eq!(
        snapshot_tree(&root),
        before,
        "original tree must be untouched on failure"
    );
}
