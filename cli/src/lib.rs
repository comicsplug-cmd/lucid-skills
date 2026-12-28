#![forbid(unsafe_code)]

use lucid_core::error::{Error, Result};
use lucid_core::v6::checks::run_check;
use lucid_core::v6::compile::compile_all;
use lucid_core::v6::delivery::{
    default_harness_skill_roots, install, load_installed_packs, update, InstallOptions,
    UpdateOptions, DEFAULT_UPDATE_REPO,
};

pub mod v7_cli;
use lucid_core::v6::gate::{check_corpus_tiers, GateTier};
use lucid_core::v6::migrate::migrate_corpus;
use lucid_core::v6::render::{render_index, render_list, render_retrieve, render_show_principle};
use lucid_core::v6::search::{search_grouped, SearchOptions};
use lucid_core::v6::{decode_pack, Domain};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static TMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

struct Args {
    values: BTreeMap<String, Vec<String>>,
    flags: Vec<String>,
    positionals: Vec<String>,
}

impl Args {
    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }
    fn last(&self, name: &str) -> Option<&str> {
        self.values
            .get(name)
            .and_then(|v| v.last())
            .map(String::as_str)
    }
    fn many(&self, name: &str) -> Vec<String> {
        self.values.get(name).cloned().unwrap_or_default()
    }
}

fn parse_args(args: &[String], value_flags: &[&str]) -> Result<Args> {
    let mut parsed = Args {
        values: BTreeMap::new(),
        flags: Vec::new(),
        positionals: Vec::new(),
    };
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if value_flags.contains(&arg.as_str()) {
            let value = args
                .get(i + 1)
                .ok_or_else(|| Error::Model(format!("{arg} needs a value")))?;
            parsed
                .values
                .entry(arg.clone())
                .or_default()
                .push(value.clone());
            i += 2;
        } else if arg.starts_with("--") {
            parsed.flags.push(arg.clone());
            i += 1;
        } else {
            parsed.positionals.push(arg.clone());
            i += 1;
        }
    }
    Ok(parsed)
}

/// Source tree path for build-time commands only (`gate`, `compile`, `install`).
/// Never falls back to `~/.local/share/lucid/Domains` (obsolete per SYSTEM.md 7).
fn source_domains_root(parsed: &Args) -> PathBuf {
    if let Some(src) = parsed.last("--source") {
        return PathBuf::from(src);
    }
    if let Ok(v) = std::env::var("LUCID_SOURCE") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    if let Ok(v) = std::env::var("LUCID_DOMAINS") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    PathBuf::from("Domains")
}

fn build_domains_root(parsed: &Args) -> PathBuf {
    parsed
        .last("--domains")
        .map(PathBuf::from)
        .unwrap_or_else(|| source_domains_root(parsed))
}

fn target_roots(parsed: &Args) -> Result<Vec<PathBuf>> {
    let mut roots: Vec<PathBuf> = parsed
        .many("--root")
        .into_iter()
        .map(PathBuf::from)
        .collect();
    if parsed.flag("--auto") {
        roots.extend(default_harness_skill_roots());
    }
    roots.sort();
    roots.dedup();
    if roots.is_empty() {
        return Err(Error::Model(
            "pass --root DIR (repeatable) or --auto to select target skill roots".into(),
        ));
    }
    Ok(roots)
}

fn read_pack_file(path: &Path) -> Result<Domain> {
    let bytes = fs::read(path).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    decode_pack(&bytes)
        .map_err(|e| Error::Model(format!("invalid binary pack {}: {e}", path.display())))
}

/// Load runtime packs from `skill.pb` ONLY (explicit `--pack` files, or
/// `<root>/<domain>/skill.pb` folders under `--root` / harness skill roots).
/// Never opens `.textproto` files or `Domains/` source folders.
fn runtime_packs(parsed: &Args) -> Result<(Vec<Domain>, bool)> {
    let explicit_packs = parsed.many("--pack");
    let include_draft_flag = parsed.flag("--include-draft");
    if !explicit_packs.is_empty() {
        let mut packs = Vec::new();
        for p in &explicit_packs {
            packs.push(read_pack_file(Path::new(p))?);
        }
        return Ok((packs, true)); // explicit --pack opts into those exact packs
    }
    let roots: Vec<PathBuf> = {
        let r = parsed.many("--root");
        if r.is_empty() {
            default_harness_skill_roots()
        } else {
            r.into_iter().map(PathBuf::from).collect()
        }
    };
    let mut packs = load_installed_packs(&roots, include_draft_flag || parsed.flag("--all"))?;
    let theme_filter = parsed.last("--theme");
    if let Some(t) = theme_filter {
        packs.retain(|d| d.theme == t);
    }
    if let Some(dom) = parsed.last("--domain") {
        packs.retain(|d| d.id == dom);
    }
    Ok((packs, include_draft_flag))
}

pub fn run(args: &[String]) -> Result<()> {
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let rest = if args.is_empty() { args } else { &args[1..] };
    match cmd {
        "search" => cmd_search(rest),
        "retrieve" => cmd_retrieve(rest),
        "list" => cmd_list(rest),
        "index" => cmd_index(rest),
        "show" => cmd_show(rest),
        "check" => cmd_check(rest),
        "gate" => cmd_gate(rest),
        "compile" => cmd_compile(rest),
        "install" => cmd_install(rest),
        "update" => cmd_update(rest),
        "migrate" => cmd_migrate(rest),
        "--version" | "-V" | "version" => {
            println!("lucid {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => Err(Error::Model(format!("unknown command '{other}'"))),
    }
}

fn print_help() {
    println!(
        "lucid — standalone domain skill runtime and build tooling\n\
         \n\
         Binary-pack runtime (read skill.pb only, never source .textproto or Domains/):\n\
           search \"<query>\" [--pack FILE ...] [--root DIR] [--domain ID] [--theme TAG] [--include-draft] [--top N]\n\
           retrieve <guide-id>[,<guide-id>...] [--pack FILE] [--domain ID] [--root DIR]\n\
           list --pack FILE [--component ID]   (or --root DIR)\n\
           index [--root DIR] [--theme TAG] [--include-draft]\n\
           show principle <domain>/<component>/<principle> --pack FILE   (or <component>/<principle>)\n\
           check <prose|pack> <path>\n\
         \n\
         Source-tree build and delivery commands:\n\
           gate [--tier L1|L2|L3|L4] [--domains DIR]\n\
               Default: L1+L2 on all domains and L3+L4 on active domains.\n\
               Explicit --tier L3 or L4 also evaluates draft domains for readiness.\n\
           compile [--domains DIR] [--out DIR] [--commit SHA]\n\
           install (--domains a,b | --theme TAG | --all | --router) [--source DIR] (--root DIR | --auto)\n\
                   [--include-draft] [--router] [--dry-run]\n\
           update (--root DIR | --auto) [--repo URL] [--ref REF] [--dry-run]\n\
           migrate [--from SRC] [--to DST]"
    );
}

fn repo_root_for(domains_dir: &Path) -> PathBuf {
    if let Some(parent) = domains_dir.parent() {
        if parent.join("Schema/lucid.proto").is_file()
            && parent.join("core/src/v6/generated.rs").is_file()
        {
            return parent.to_path_buf();
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf()
}

/// L1.1: Schema/lucid.proto must generate core/src/v6/generated.rs byte-for-byte.
fn check_codegen_sync(domains_dir: &Path) -> std::result::Result<(), String> {
    let repo_root = repo_root_for(domains_dir);
    let proto_path = repo_root.join("Schema/lucid.proto");
    let gen_path = repo_root.join("core/src/v6/generated.rs");
    let proto = fs::read(&proto_path).map_err(|e| format!("{}: {e}", proto_path.display()))?;
    let expected = lucid_codegen::generate_rust(&proto).map_err(|e| e.to_string())?;
    let checked_in = fs::read(&gen_path).map_err(|e| format!("{}: {e}", gen_path.display()))?;
    if expected.as_bytes() != checked_in.as_slice() {
        return Err(format!(
            "{} is out of sync with {}; run `cargo run -p lucid-codegen -- --write`",
            gen_path.display(),
            proto_path.display()
        ));
    }
    Ok(())
}

fn parse_gate_tiers(s: &str) -> Result<Vec<GateTier>> {
    let mut out = Vec::new();
    for part in s.split(',') {
        let t = match part.trim().to_ascii_uppercase().as_str() {
            "L1" => GateTier::L1,
            "L2" => GateTier::L2,
            "L3" => GateTier::L3,
            "L4" => GateTier::L4,
            other => {
                return Err(Error::Model(format!(
                    "unsupported gate tier '{other}' (supported: L1, L2, L3, L4)"
                )))
            }
        };
        if !out.contains(&t) {
            out.push(t);
        }
    }
    Ok(out)
}

fn cmd_gate(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains", "--source", "--tier"])?;
    let root = build_domains_root(&parsed);
    let explicit_tiers = parsed.many("--tier");
    let (tiers, active_only) = if explicit_tiers.is_empty() {
        (
            vec![GateTier::L1, GateTier::L2, GateTier::L3, GateTier::L4],
            true,
        )
    } else {
        let mut ts = Vec::new();
        for raw in explicit_tiers {
            for t in parse_gate_tiers(&raw)? {
                if !ts.contains(&t) {
                    ts.push(t);
                }
            }
        }
        (ts, false)
    };

    let mut failures = 0usize;
    if tiers.contains(&GateTier::L1) {
        if let Err(msg) = check_codegen_sync(&root) {
            println!("FAIL L1 codegen-sync: {msg}");
            failures += 1;
        }
    }
    let (count, issues) = check_corpus_tiers(&root, &tiers, active_only);
    for issue in &issues {
        println!(
            "FAIL {} {}: {}",
            issue.tier.as_str(),
            issue.path,
            issue.message
        );
        failures += 1;
    }
    if failures > 0 {
        return Err(Error::Model(format!(
            "gate failed with {failures} issue(s)"
        )));
    }
    let labels: Vec<&str> = tiers.iter().map(|t| t.as_str()).collect();
    let mode = if active_only {
        " (L3/L4 on active only)"
    } else {
        ""
    };
    println!("gate ok: {count} domain(s) [{}]{mode}", labels.join("+"));
    Ok(())
}

fn cmd_compile(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains", "--source", "--out", "--commit"])?;
    let root = build_domains_root(&parsed);
    let out = parsed
        .last("--out")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("out"));
    let commit = parsed.last("--commit").unwrap_or("").to_string();
    if let Err(msg) = check_codegen_sync(&root) {
        return Err(Error::Model(format!("L1 codegen sync failed: {msg}")));
    }
    let compiled = compile_all(&root, &out, &commit)?;
    let count = compiled.len();
    for pack in &compiled {
        println!(
            "compiled {}: {} bytes -> {}",
            pack.domain,
            pack.bytes.len(),
            pack.path.display()
        );
    }
    println!("compile ok: {count} pack(s) in {}", out.display());
    Ok(())
}

fn cmd_migrate(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains", "--source", "--from", "--to", "--out"])?;
    let src = parsed
        .last("--from")
        .map(PathBuf::from)
        .unwrap_or_else(|| source_domains_root(&parsed));
    let dst = parsed
        .last("--to")
        .or_else(|| parsed.last("--out"))
        .map(PathBuf::from)
        .unwrap_or_else(|| src.clone());
    let summary = migrate_corpus(&src, &dst)?;
    println!(
        "migrated {} domain(s): {} active, {} draft -> {}",
        summary.total,
        summary.active,
        summary.draft,
        dst.display()
    );
    Ok(())
}

fn cmd_search(args: &[String]) -> Result<()> {
    let parsed = parse_args(
        args,
        &[
            "--pack",
            "--root",
            "--domain",
            "--theme",
            "--top",
            "--max-per-component",
        ],
    )?;
    let query = parsed.positionals.join(" ");
    if query.trim().is_empty() {
        return Err(Error::Model(
            "search needs a query string (2-5 action words recommended)".into(),
        ));
    }
    let top = match parsed.last("--top") {
        Some(s) => s
            .parse::<usize>()
            .map_err(|_| Error::Model(format!("invalid --top '{s}'")))?,
        None => 8,
    };
    let max_per_component = match parsed.last("--max-per-component") {
        Some(s) => s
            .parse::<usize>()
            .map_err(|_| Error::Model(format!("invalid --max-per-component '{s}'")))?,
        None => 2,
    };
    let (packs, include_draft) = runtime_packs(&parsed)?;
    let opts = SearchOptions {
        domain: parsed.last("--domain").map(str::to_string),
        theme: parsed.last("--theme").map(str::to_string),
        include_draft,
        top,
        max_per_component,
    };
    let groups = search_grouped(&packs, &query, &opts);
    if groups.is_empty() {
        println!("no matching guides in loaded binary packs");
        println!("fallback: rephrase with a concrete noun, run `lucid list`, or check installed domains with `lucid index`");
        return Ok(());
    }
    for group in &groups {
        println!("domain: {} (theme: {})", group.domain, group.theme);
        for h in &group.hits {
            println!(
                "  {:.2}  {}  {}  (component: {}, principle: {})",
                h.score, h.guide_id, h.title, h.component, h.principle_id
            );
        }
    }
    let best = &groups[0];
    let best_gid = &best.hits[0].guide_id;
    let explicit_packs = parsed.many("--pack");
    let pack_hint = if !explicit_packs.is_empty() {
        packs
            .iter()
            .zip(&explicit_packs)
            .find(|(d, _)| d.id == best.domain)
            .map(|(_, p)| format!("--pack {p}"))
    } else {
        let roots: Vec<PathBuf> = {
            let r = parsed.many("--root");
            if r.is_empty() {
                default_harness_skill_roots()
            } else {
                r.into_iter().map(PathBuf::from).collect()
            }
        };
        let explicit_root = !parsed.many("--root").is_empty();
        roots.iter().find_map(|r| {
            let candidate = r.join(&best.domain).join("skill.pb");
            if candidate.is_file() {
                Some(if explicit_root {
                    format!("--pack {}", candidate.to_string_lossy())
                } else {
                    format!("--domain {} --root {}", best.domain, r.to_string_lossy())
                })
            } else {
                None
            }
        })
    };
    match pack_hint {
        Some(h) => println!("next: lucid retrieve {best_gid} {h}"),
        None => println!("next: lucid retrieve {best_gid} --domain {} (run with --root DIR or --pack FILE pointing at installed packs)", best.domain),
    }
    Ok(())
}

fn cmd_retrieve(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--pack", "--root", "--domain"])?;
    let mut ids: Vec<String> = Vec::new();
    for token in parsed.positionals.iter().flat_map(|p| p.split(',')) {
        let t = token.trim();
        if !t.is_empty() && !ids.iter().any(|x| x == t) {
            ids.push(t.to_string());
        }
    }
    if ids.is_empty() {
        return Err(Error::Model(
            "retrieve needs at least one guide ID (comma-separated or separate args)".into(),
        ));
    }

    // Pick ONE owning pack and render strictly from it — never merge across packs.
    let pack: Domain = if parsed.many("--pack").len() == 1 && parsed.last("--domain").is_none() {
        read_pack_file(Path::new(&parsed.many("--pack")[0]))?
    } else {
        let (packs, _) = runtime_packs(&parsed)?;
        let candidates: Vec<&Domain> = packs
            .iter()
            .filter(|d| {
                parsed
                    .last("--domain")
                    .map(|dom| d.id == dom)
                    .unwrap_or(true)
            })
            .collect();
        let found = candidates.iter().find(|d| {
            d.components
                .iter()
                .flat_map(|c| &c.principles)
                .flat_map(|p| &p.guides)
                .any(|g| g.id == ids[0])
        });
        (*found.ok_or_else(|| {
            Error::Model(format!(
                "guide '{}' not found in any selected binary pack (use --pack FILE)",
                ids[0]
            ))
        })?)
        .clone()
    };
    let text = render_retrieve(&pack, &ids)?;
    if text.len() > 9 * 1024 {
        let n = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = std::env::temp_dir().join(format!(
            "lucid-retrieve-{}-{n}-{}.txt",
            std::process::id(),
            pack.id
        ));
        fs::write(&tmp, &text).map_err(|e| Error::Io(format!("{}: {e}", tmp.display())))?;
        println!(
            "NOTE: retrieve output is {} bytes (>9 KB). Full output written to {} — read that file with the Read tool for complete text.\n",
            text.len(),
            tmp.display()
        );
    }
    print!("{text}");
    Ok(())
}

fn cmd_list(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--pack", "--root", "--domain", "--component"])?;
    let (packs, _) = runtime_packs(&parsed)?;
    if packs.is_empty() {
        return Err(Error::Model(
            "no binary packs found; pass --pack FILE or install domains".into(),
        ));
    }
    let comp = parsed.last("--component");
    let mut first = true;
    for d in &packs {
        if !first {
            println!();
        }
        first = false;
        print!("{}", render_list(d, comp)?);
    }
    Ok(())
}

fn cmd_index(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--root", "--theme"])?;
    let roots: Vec<PathBuf> = match parsed.many("--root").len() {
        0 => default_harness_skill_roots(),
        _ => parsed
            .many("--root")
            .into_iter()
            .map(PathBuf::from)
            .collect(),
    };
    let mut packs = load_installed_packs(&roots, parsed.flag("--include-draft"))?;
    if let Some(t) = parsed.last("--theme") {
        packs.retain(|d| d.theme == t);
    }
    print!("{}", render_index(&packs));
    Ok(())
}

fn cmd_show(args: &[String]) -> Result<()> {
    if args.first().map(String::as_str) != Some("principle") {
        return Err(Error::Model(
            "usage: lucid show principle <domain>/<component>/<principle> --pack FILE".into(),
        ));
    }
    let parsed = parse_args(&args[1..], &["--pack", "--root", "--domain"])?;
    let path = parsed
        .positionals
        .first()
        .ok_or_else(|| Error::Model("show principle needs a path argument".into()))?;
    let parts: Vec<&str> = path.split('/').collect();
    let (expected_domain, comp_id, prin_id) = match parts.as_slice() {
        [d, c, p] => (Some(*d), *c, *p),
        [c, p] => (None, *c, *p),
        _ => {
            return Err(Error::Model(
                "path must be <domain>/<component>/<principle> or <component>/<principle>".into(),
            ))
        }
    };
    let (packs, _) = runtime_packs(&parsed)?;
    let d = packs
        .iter()
        .find(|d| expected_domain.map(|ed| d.id == ed).unwrap_or(true))
        .ok_or_else(|| Error::Model("matching binary pack not found".into()))?;
    if let Some(ed) = expected_domain {
        if d.id != ed {
            return Err(Error::Model(format!(
                "pack is for domain '{}' but path specified domain '{ed}'",
                d.id
            )));
        }
    }
    print!("{}", render_show_principle(d, comp_id, prin_id)?);
    Ok(())
}

fn cmd_check(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &[])?;
    if parsed.positionals.len() != 2 {
        return Err(Error::Model(
            "usage: lucid check <prose|pack> <path>".into(),
        ));
    }
    let report = run_check(&parsed.positionals[0], Path::new(&parsed.positionals[1]))?;
    print!("{}", report.render());
    if report.findings.is_empty() {
        Ok(())
    } else {
        Err(Error::Model(format!(
            "check failed with {} finding(s)",
            report.findings.len()
        )))
    }
}

fn split_csv(values: Vec<String>) -> Vec<String> {
    values
        .into_iter()
        .flat_map(|v| {
            v.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
        })
        .collect()
}

fn cmd_install(args: &[String]) -> Result<()> {
    let parsed = parse_args(
        args,
        &["--source", "--domains", "--theme", "--root", "--commit"],
    )?;
    let source_root = source_domains_root(&parsed);
    let domains = split_csv(parsed.many("--domains"));
    let opts = InstallOptions {
        source_root: source_root.clone(),
        domains,
        theme: parsed.last("--theme").map(str::to_string),
        all: parsed.flag("--all"),
        include_draft: parsed.flag("--include-draft"),
        router: parsed.flag("--router"),
        updater: !parsed.flag("--no-updater"),
        dry_run: parsed.flag("--dry-run"),
        source_commit: parsed.last("--commit").unwrap_or("").to_string(),
    };
    if parsed.last("--domains").is_some() {
        // Disambiguate legacy v5 usage `--domains DIR`: path separators always
        // indicate a path (valid domain IDs are kebab-case). Never test is_dir()
        // on bare IDs — running from the repo root has folders like `cli/`.
        let raw = parsed.last("--domains").unwrap_or("");
        if raw.contains('/') || raw.contains('\\') {
            return Err(Error::Model(
                "--domains takes domain IDs (a,b); use --source DIR for the source Domains tree"
                    .into(),
            ));
        }
    }
    if let Err(msg) = check_codegen_sync(&source_root) {
        return Err(Error::Model(format!("L1 codegen sync failed: {msg}")));
    }
    let roots = target_roots(&parsed)?;
    let report = install(&opts, &roots)?;
    for path in &report.written {
        println!(
            "{} {}",
            if opts.dry_run { "would write" } else { "wrote" },
            path.display()
        );
    }
    println!(
        "install ok: {} domain(s) [{}]",
        report.domain_ids.len(),
        report.domain_ids.join(", ")
    );
    Ok(())
}

fn cmd_update(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--root", "--repo", "--ref"])?;
    let roots = target_roots(&parsed)?;
    let opts = UpdateOptions {
        repo_url: parsed
            .last("--repo")
            .unwrap_or(DEFAULT_UPDATE_REPO)
            .to_string(),
        git_ref: parsed.last("--ref").unwrap_or("main").to_string(),
        dry_run: parsed.flag("--dry-run"),
    };
    let report = update(&opts, &roots)?;
    for path in &report.written {
        println!(
            "{} {}",
            if opts.dry_run { "would write" } else { "wrote" },
            path.display()
        );
    }
    for path in &report.removed {
        println!(
            "{} {}",
            if opts.dry_run {
                "would remove"
            } else {
                "removed"
            },
            path.display()
        );
    }
    for path in &report.skipped_foreign {
        println!("skipped foreign skill: {}", path.display());
    }
    println!(
        "update ok: {} domain(s) updated [{}]",
        report.domain_ids.len(),
        report.domain_ids.join(", ")
    );
    Ok(())
}
