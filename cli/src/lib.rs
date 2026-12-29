//! Lucid CLI: substrate-framework build, bind, and retrieval commands.
//!
//! Commands:
//! - `binds "<artifact>"`  run the two-stage binder over candidate output
//! - `gate [--tier L1|L2|L3|L4]`  run gates over the framework tree
//! - `compile`  compile every framework to `<id>.framework.pb`
//! - `index`  build and print the corpus substrate index
//! - `list`  show the framework/component/guide tree
//! - `retrieve <guide-id>`  render a guide with obligations and knowledge
//! - `show <knowledge-id>`  render one knowledge record
//! - `check pack <file>`  verify a compiled pack envelope
//! - `install`  compile-gate and write self-contained skill folders
//! - `installed`  list frameworks present under a skills root

use lucid_core::error::{Error, Result};
use lucid_core::v7::binder;
use lucid_core::v7::compile;
use lucid_core::v7::gates::{self, GateTier};
use lucid_core::v7::generated::{Framework, FrameworkStatus};
use lucid_core::v7::render;
use lucid_core::v7::store;
use std::path::{Path, PathBuf};

const DEFAULT_FRAMEWORKS_DIR: &str = "Frameworks";

pub fn run(args: &[String]) -> Result<()> {
    if args.is_empty() {
        print_help();
        return Ok(());
    }
    let command = args[0].as_str();
    match command {
        "binds" => cmd_binds(&args[1..]),
        "gate" => cmd_gate(&args[1..]),
        "compile" => cmd_compile(&args[1..]),
        "index" => cmd_index(&args[1..]),
        "list" => cmd_list(&args[1..]),
        "retrieve" => cmd_retrieve(&args[1..]),
        "show" => cmd_show(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "install" => cmd_install(&args[1..]),
        "installed" => cmd_installed(&args[1..]),
        "--help" | "-h" | "help" => {
            print_help();
            Ok(())
        }
        other => Err(Error::Model(format!(
            "unknown command '{other}'; run `lucid-v7 --help`"
        ))),
    }
}

fn print_help() {
    println!(
        "lucid-v7 — substrate framework runtime and build tooling\n\
         \n\
         Build commands (read the .textproto source tree):\n\
         \x20 gate [--tier L1|L2|L3|L4] [--frameworks DIR] [--include-draft]\n\
         \x20 compile [--frameworks DIR] [--out DIR] [--commit SHA]\n\
         \x20 index [--frameworks DIR] [--include-draft]\n\
         \n\
         Bind and retrieve (read compiled .framework.pb packs only):\n\
         \x20 binds \"<artifact text>\" [--frameworks DIR | --pack FILE ...] [--include-draft]\n\
         \x20 retrieve <guide-id>[,<guide-id>...] --pack FILE\n\
         \x20 list --pack FILE [--component ID]\n\
         \x20 show <knowledge-id> --pack FILE\n\
         \x20 check pack <file>\n\
         \n\
         Delivery:\n\
         \x20 install (--frameworks a,b | --all | --router-only) --root DIR [--source DIR]\n\
         \x20 \x20 \x20 \x20 \x20 \x20 [--include-draft] [--router] [--no-updater] [--dry-run] [--commit SHA]\n\
         \x20 installed --root DIR\n\
         \n\
         binds scans the compiled substrate index first. Only frameworks whose\n\
         substrate is present are loaded, so cost stays independent of corpus size."
    );
}

// ---------------------------------------------------------------------------
// Argument helpers
// ---------------------------------------------------------------------------

fn flag_value(args: &[String], name: &str) -> Option<String> {
    let mut iter = args.iter();
    while let Some(a) = iter.next() {
        if a == name {
            return iter.next().cloned();
        }
        if let Some(rest) = a.strip_prefix(&format!("{name}=")) {
            return Some(rest.to_string());
        }
    }
    None
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn split_csv(values: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for v in values {
        for part in v.split(',') {
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
            }
        }
    }
    out
}

fn flag_values(args: &[String], name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut iter = args.iter();
    while let Some(a) = iter.next() {
        if a == name {
            if let Some(v) = iter.next() {
                out.push(v.clone());
            }
            continue;
        }
        if let Some(rest) = a.strip_prefix(&format!("{name}=")) {
            out.push(rest.to_string());
        }
    }
    out
}

fn positional(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip_next = false;
    for a in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if a.starts_with("--") {
            // Flags that take a value.
            if matches!(
                a.as_str(),
                "--frameworks"
                    | "--out"
                    | "--commit"
                    | "--pack"
                    | "--component"
                    | "--tier"
                    | "--source"
                    | "--root"
            ) {
                skip_next = true;
            }
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn frameworks_root(args: &[String]) -> PathBuf {
    flag_value(args, "--frameworks")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_FRAMEWORKS_DIR))
}

fn load_packs(args: &[String]) -> Result<Vec<Framework>> {
    let mut packs = Vec::new();
    let mut iter = args.iter().peekable();
    while let Some(a) = iter.next() {
        if a != "--pack" {
            continue;
        }
        if let Some(path) = iter.next() {
            let bytes =
                std::fs::read(path.as_str()).map_err(|e| Error::Io(format!("{path}: {e}")))?;
            packs.push(lucid_core::v7::decode_pack(&bytes)?);
        }
    }
    if packs.is_empty() {
        let root = frameworks_root(args);
        packs = store::load_all(&root)?;
    }
    Ok(packs)
}

// ---------------------------------------------------------------------------
// binds
// ---------------------------------------------------------------------------

fn cmd_binds(args: &[String]) -> Result<()> {
    let text = positional(args).first().cloned().unwrap_or_default();
    if text.trim().is_empty() {
        return Err(Error::Model(
            "binds needs artifact text: lucid-v7 binds \"<artifact>\"".into(),
        ));
    }
    let include_draft = has_flag(args, "--include-draft");
    let packs = load_packs(args)?;

    // Stage 1: one merged index across every loaded framework. This is the only
    // scan; no guide body is touched yet.
    let mut indexes = Vec::new();
    for fw in &packs {
        indexes.push(binder::build_index(fw));
    }
    let index = binder::merge_index(&indexes);

    let mut any_engaged = false;
    let mut total_guides = 0u32;
    let mut candidates: Vec<String> = Vec::new();
    let mut adjacent: Vec<String> = Vec::new();
    let mut matches_out: Vec<lucid_core::v7::generated::BindMatch> = Vec::new();

    for fw in &packs {
        if fw.status == FrameworkStatus::Draft && !include_draft {
            continue;
        }
        let report = binder::bind(fw, &text, &index);
        if report.level == lucid_core::v7::generated::BindLevel::None {
            continue;
        }
        any_engaged = true;
        total_guides += report.loaded_guides;
        for c in &report.candidate_frameworks {
            if !candidates.contains(c) {
                candidates.push(c.clone());
            }
        }
        for a in &report.adjacent_frameworks {
            if !adjacent.contains(a) {
                adjacent.push(a.clone());
            }
        }
        matches_out.extend(report.matches);
    }

    if !any_engaged {
        println!("bind: none");
        println!(
            "scanned {} index row(s) across {} framework(s); loaded 0 guide(s)",
            index.entry_count,
            packs.len()
        );
        println!("no substrate is present; no framework obligation applies");
        return Ok(());
    }

    println!("bind: engaged");
    println!();
    for m in &matches_out {
        let obligation = if m.obligation_id.is_empty() {
            "(framework level)".to_string()
        } else {
            m.obligation_id.clone()
        };
        println!(
            "  {} · {} · {} — matched on `{}` — obligation `{}`",
            m.framework_id, m.component_id, m.guide_id, m.matched_on, obligation
        );
    }
    println!();
    println!(
        "scanned {} index row(s); loaded {} guide(s)",
        index.entry_count, total_guides
    );
    if !candidates.is_empty() {
        println!("frameworks: {}", candidates.join(", "));
    }
    if !adjacent.is_empty() {
        println!("adjacent (not loaded): {}", adjacent.join(", "));
    }
    println!();
    println!("next: lucid-v7 retrieve <guide-id> --pack <framework>/framework.pb");
    Ok(())
}

// ---------------------------------------------------------------------------
// gate
// ---------------------------------------------------------------------------

fn cmd_gate(args: &[String]) -> Result<()> {
    let root = frameworks_root(args);
    if !root.is_dir() {
        return Err(Error::Io(format!(
            "{}: no such frameworks directory",
            root.display()
        )));
    }
    let tiers: Vec<GateTier> = match flag_value(args, "--tier") {
        Some(s) => s
            .split(',')
            .map(|t| GateTier::parse(t.trim()))
            .collect::<Result<Vec<_>>>()?,
        None => Vec::new(),
    };
    let include_draft = has_flag(args, "--include-draft");

    let issues = compile::gate_dir(&root, &tiers, include_draft)?;
    if issues.is_empty() {
        let summary = compile::summarize(&root, include_draft)?;
        let tier_label = if tiers.is_empty() {
            "L1+L2+L3+L4".to_string()
        } else {
            tiers
                .iter()
                .map(|t| t.as_str())
                .collect::<Vec<_>>()
                .join("+")
        };
        println!(
            "gate ok: {} framework(s) [{}] — {} active, {} draft, {} index row(s)",
            summary.total, tier_label, summary.active, summary.draft, summary.index_entries
        );
        return Ok(());
    }
    for issue in &issues {
        println!(
            "FAIL {} {} — {}",
            issue.tier.as_str(),
            issue.path,
            issue.message
        );
    }
    Err(Error::Model(format!(
        "gate failed with {} issue(s)",
        issues.len()
    )))
}

// ---------------------------------------------------------------------------
// compile
// ---------------------------------------------------------------------------

fn cmd_compile(args: &[String]) -> Result<()> {
    let root = frameworks_root(args);
    let out = flag_value(args, "--out").unwrap_or_else(|| "out".to_string());
    let commit = flag_value(args, "--commit").unwrap_or_default();
    let written = compile::compile_dir(&root, Path::new(&out), &commit)?;
    for id in &written {
        println!("compiled {id}");
    }
    println!("compile ok: {} pack(s) in {out}", written.len());

    // Determinism guard: rebuilding must produce byte-identical packs.
    let second = out.clone() + "-verify";
    compile::compile_dir(&root, Path::new(&second), &commit)?;
    for (i, id) in written.iter().enumerate() {
        let a = std::fs::read(format!("{out}/{id}.framework.pb"))
            .map_err(|e| Error::Io(e.to_string()))?;
        let b = std::fs::read(format!("{second}/{id}.framework.pb"))
            .map_err(|e| Error::Io(e.to_string()))?;
        if a != b {
            return Err(Error::Model(format!(
                "{id}: non-deterministic pack (position {i})"
            )));
        }
    }
    std::fs::remove_dir_all(&second).ok();
    println!("determinism ok");
    Ok(())
}

// ---------------------------------------------------------------------------
// index
// ---------------------------------------------------------------------------

fn cmd_index(args: &[String]) -> Result<()> {
    let root = frameworks_root(args);
    let include_draft = has_flag(args, "--include-draft");
    let index = compile::build_corpus_index(&root, include_draft)?;
    println!(
        "substrate index: {} row(s) across {} framework(s)",
        index.entry_count, index.framework_count
    );
    println!("content sha256: {}", index.content_sha256);
    println!();
    println!(
        "{:<22} {:<18} {:<12} {:<26} GUIDE",
        "FRAMEWORK", "SUBSTRATE", "DETECTION", "TOKEN/PATTERN"
    );
    for e in &index.entries {
        let detection = match e.detection {
            lucid_core::v7::generated::DetectionKind::Literal => "literal",
            lucid_core::v7::generated::DetectionKind::Pattern => "pattern",
            lucid_core::v7::generated::DetectionKind::Cardinal => "count",
            _ => "unspecified",
        };
        let signal = if !e.token.is_empty() {
            e.token.clone()
        } else {
            e.pattern.clone()
        };
        let guide = if e.guide_id.is_empty() {
            "(framework)".to_string()
        } else {
            e.guide_id.clone()
        };
        println!(
            "{:<22} {:<18} {:<12} {:<26} {}",
            e.framework_id, e.substrate, detection, signal, guide
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// list / retrieve / show
// ---------------------------------------------------------------------------

fn cmd_list(args: &[String]) -> Result<()> {
    let mut packs = load_packs(args)?;
    if packs.is_empty() {
        return Err(Error::Model("no framework packs loaded".into()));
    }
    packs.sort_by(|a, b| a.id.cmp(&b.id));
    let only = flag_value(args, "--component");
    for fw in &packs {
        println!(
            "{} — {} [{}] substrate: {}",
            fw.id,
            fw.title,
            fw.status.as_str_name().to_ascii_lowercase(),
            fw.substrate
        );
        for c in &fw.components {
            if let Some(filter) = &only {
                if &c.id != filter {
                    continue;
                }
            }
            println!("  {} — {}", c.id, c.title);
            for g in &c.guides {
                println!("    {} — {}", g.id, g.title);
            }
        }
    }
    Ok(())
}

fn cmd_retrieve(args: &[String]) -> Result<()> {
    let ids: Vec<String> = positional(args)
        .first()
        .map(|s| {
            s.split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if ids.is_empty() {
        return Err(Error::Model(
            "retrieve needs guide id(s): lucid-v7 retrieve <guide-id> --pack FILE".into(),
        ));
    }
    let packs = load_packs(args)?;
    let mut rendered_any = false;
    for id in &ids {
        for fw in &packs {
            if let Some((component, guide)) = find_guide(fw, id) {
                println!("{}", render::render_guide(fw, guide, component));
                rendered_any = true;
            }
        }
    }
    if !rendered_any {
        return Err(Error::Model(format!(
            "no guide with id [{}] in loaded packs",
            ids.join(",")
        )));
    }
    Ok(())
}

fn find_guide<'a>(
    fw: &'a Framework,
    guide_id: &str,
) -> Option<(
    &'a lucid_core::v7::generated::Component,
    &'a lucid_core::v7::generated::Guide,
)> {
    for c in &fw.components {
        for g in &c.guides {
            if g.id == guide_id {
                return Some((c, g));
            }
        }
    }
    None
}

fn cmd_show(args: &[String]) -> Result<()> {
    let id = positional(args).first().cloned().unwrap_or_default();
    if id.is_empty() {
        return Err(Error::Model(
            "show needs a knowledge id: lucid-v7 show <knowledge-id> --pack FILE".into(),
        ));
    }
    let packs = load_packs(args)?;
    for fw in &packs {
        if let Some(k) = fw.knowledge.iter().find(|k| k.id == id) {
            println!("{}", render::render_knowledge(k));
            return Ok(());
        }
    }
    Err(Error::Model(format!(
        "no knowledge record '{id}' in loaded packs"
    )))
}

fn cmd_check(args: &[String]) -> Result<()> {
    let pos = positional(args);
    let kind = pos.first().cloned().unwrap_or_default();
    let path = pos.get(1).cloned().unwrap_or_default();
    if kind.is_empty() || path.is_empty() {
        return Err(Error::Model(
            "check needs kind and path: lucid-v7 check pack <file>".into(),
        ));
    }
    match kind.as_str() {
        "pack" => {
            let bytes =
                std::fs::read(path.as_str()).map_err(|e| Error::Io(format!("{path}: {e}")))?;
            let pack = lucid_core::v7::decode_pack_envelope(&bytes)?;
            let fw = pack
                .framework
                .ok_or_else(|| Error::Model("pack carries no framework".into()))?;
            let index = binder::build_index(&fw);
            println!("check pack {path}");
            println!("magic: {}", pack.magic);
            println!("schema_hash: {}", pack.schema_hash);
            println!("content_sha256: {}", pack.content_sha256);
            println!("framework: {} ({} substrate)", fw.id, fw.substrate);
            println!("index rows: {}", index.entry_count);
            println!("result: PASS");
            Ok(())
        }
        other => Err(Error::Model(format!("unknown check kind '{other}'"))),
    }
}

/// Repo root, used by tests that need to locate the `Frameworks` tree.
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Default frameworks directory relative to the repo root.
pub fn default_frameworks_dir() -> PathBuf {
    repo_root().join(DEFAULT_FRAMEWORKS_DIR)
}

/// Exposed for the CLI smoke test: gate the shipped corpus.
pub fn gate_corpus() -> Result<Vec<gates::GateIssue>> {
    compile::gate_dir(&default_frameworks_dir(), &[], false)
}

// ---------------------------------------------------------------------------
// install / installed
// ---------------------------------------------------------------------------

fn cmd_install(args: &[String]) -> Result<()> {
    let source = flag_value(args, "--source")
        .map(PathBuf::from)
        .unwrap_or_else(|| frameworks_root(args));
    if !source.is_dir() {
        return Err(Error::Io(format!(
            "{}: no such source frameworks directory",
            source.display()
        )));
    }

    let roots: Vec<PathBuf> = match flag_value(args, "--root") {
        Some(r) => vec![PathBuf::from(r)],
        None => vec![PathBuf::from(".")],
    };

    let router_only = has_flag(args, "--router-only");
    let opts = lucid_core::v7::install::InstallOptions {
        frameworks: split_csv(&flag_values(args, "--frameworks")),
        all: has_flag(args, "--all"),
        include_draft: has_flag(args, "--include-draft"),
        router: has_flag(args, "--router"),
        router_only,
        no_updater: has_flag(args, "--no-updater"),
        dry_run: has_flag(args, "--dry-run"),
        source_commit: flag_value(args, "--commit").unwrap_or_default(),
    };

    if opts.frameworks.is_empty() && !opts.all && !router_only {
        return Err(Error::Model(
            "install needs --frameworks a,b, --all, or --router-only".into(),
        ));
    }

    let report = lucid_core::v7::install::install(&source, &roots, &opts)?;

    if report.dry_run {
        println!(
            "dry run: would write {} framework(s)",
            report.framework_ids.len()
        );
        for id in &report.framework_ids {
            println!("  {id}");
        }
        return Ok(());
    }

    for id in &report.framework_ids {
        println!("installed {id}");
    }
    if report.router_written {
        println!(
            "installed router ({})",
            lucid_core::v7::render::ROUTER_SKILL_NAME
        );
    }
    if report.updater_written {
        println!(
            "installed updater ({})",
            lucid_core::v7::render::UPDATER_SKILL_NAME
        );
    }
    println!(
        "install ok: {} framework(s) -> {}",
        report.framework_ids.len(),
        roots
            .iter()
            .map(|r| r.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

fn cmd_installed(args: &[String]) -> Result<()> {
    let root = match flag_value(args, "--root") {
        Some(r) => PathBuf::from(r),
        None => return Err(Error::Model("installed needs --root DIR".into())),
    };
    if !root.is_dir() {
        return Err(Error::Io(format!(
            "{}: no such skills root",
            root.display()
        )));
    }
    let frameworks = lucid_core::v7::install::list_installed(&root)?;
    if frameworks.is_empty() {
        println!("no frameworks installed under {}", root.display());
        return Ok(());
    }
    let (active, draft) = lucid_core::v7::install::status_counts(&frameworks);
    for fw in &frameworks {
        println!(
            "{} — substrate: {} ({} guide(s))",
            fw.id,
            fw.substrate,
            fw.components.iter().map(|c| c.guides.len()).sum::<usize>()
        );
    }
    println!(
        "{} framework(s) installed: {active} active, {draft} draft",
        frameworks.len()
    );
    Ok(())
}
