#![forbid(unsafe_code)]

pub mod install;
pub mod router;

use lucid_core::compile::compile_all;
use lucid_core::error::{Error, Result};
use lucid_core::gate::{validate, validate_corpus};
use lucid_core::pack::encode_corpus;
use lucid_core::store::{find_banned_files, load_all};
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn default_domains() -> PathBuf {
    if let Ok(v) = std::env::var("LUCID_DOMAINS") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    let cwd = PathBuf::from("Domains");
    if cwd.is_dir() {
        return cwd;
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let data = match std::env::var_os("XDG_DATA_HOME") {
        Some(x) if !x.is_empty() => PathBuf::from(x).join("lucid").join("Domains"),
        _ => home
            .join(".local")
            .join("share")
            .join("lucid")
            .join("Domains"),
    };
    if data.is_dir() {
        return data;
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let win = PathBuf::from(local).join("lucid").join("Domains");
        if win.is_dir() {
            return win;
        }
    }
    cwd
}

struct Args {
    values: std::collections::BTreeMap<String, String>,
    flags: Vec<String>,
    positionals: Vec<String>,
}

fn parse_args(args: &[String], value_flags: &[&str]) -> Result<Args> {
    let mut parsed = Args {
        values: std::collections::BTreeMap::new(),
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
            parsed.values.insert(arg.clone(), value.clone());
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

fn domains_root(parsed: &Args) -> PathBuf {
    parsed
        .values
        .get("--domains")
        .map(PathBuf::from)
        .unwrap_or_else(default_domains)
}

pub fn run(args: &[String]) -> Result<()> {
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let rest = if args.is_empty() { args } else { &args[1..] };
    match cmd {
        "gate" => cmd_gate(rest),
        "compile" => cmd_compile(rest),
        "list" => cmd_list(rest),
        "route" | "brief" | "find" => cmd_route(rest),
        "index" => cmd_index(rest),
        "show" | "guide" => cmd_show(rest),
        "--version" | "-V" | "version" => {
            println!("lucid {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "install" => cmd_install(rest),
        "update" => cmd_update(rest),
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => Err(Error::Model(format!("unknown command '{other}'"))),
    }
}

fn print_help() {
    println!(
        "lucid — skill router and tooling\n\
         \n\
         Commands:\n\
         \x20 gate    [--domains DIR]              Validate every domain. Fail closed.\n\
         \x20 compile [--domains DIR] [--out DIR]  Compile domains to binary payloads.\n\
         \x20 list    [--domains DIR]              List domains and components.\n\
         \x20 index   [--domains DIR]              List domains, capabilities, and components.\n\
         \x20 find    [--domains DIR] <task>       Find the best domain, principle, and guide.\n\
         \x20 show    [--domains DIR] <path>       Show principle, guide, pitfalls, verify, sources, and any code.\n\
         \x20 install [--root DIR | --auto]         Install domain skills, router, and updater.\n\
         \x20 update  [--root DIR | --auto]         Update all installed Lucid skills at once."
    );
}

fn cmd_gate(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains"])?;
    let root = domains_root(&parsed);
    let banned = find_banned_files(&root)?;
    let skills = load_all(&root)?;
    let mut failures = 0usize;
    for path in &banned {
        println!("FAIL {}: JSON is banned", path.display());
        failures += 1;
    }
    for skill in &skills {
        let issues = validate(skill);
        if issues.is_empty() {
            println!("PASS {}", skill.domain);
        } else {
            failures += issues.len();
            for issue in issues {
                println!("FAIL {}: {}: {}", skill.domain, issue.path, issue.message);
            }
        }
    }
    for issue in validate_corpus(&skills) {
        println!("FAIL {}: {}", issue.path, issue.message);
        failures += 1;
    }
    if failures > 0 {
        return Err(Error::Model(format!(
            "gate failed with {failures} issue(s)"
        )));
    }
    println!("gate ok: {} domain(s)", skills.len());
    Ok(())
}

fn cmd_compile(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains", "--out"])?;
    let root = domains_root(&parsed);
    let out = parsed
        .values
        .get("--out")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("out"));
    let compiled = compile_all(&root)?;
    fs::create_dir_all(&out).map_err(|e| io(&out, e))?;
    let mut skills = Vec::new();
    for (domain, bytes) in &compiled {
        let path = out.join(format!("{domain}.pb"));
        fs::write(&path, bytes).map_err(|e| io(&path, e))?;
        let skill = lucid_core::store::load_domain(&root.join(domain))?;
        skills.push(skill);
        println!("compiled {domain}: {} bytes", bytes.len());
    }
    let corpus = encode_corpus(&skills);
    let corpus_path = out.join("corpus.pb");
    fs::write(&corpus_path, &corpus).map_err(|e| io(&corpus_path, e))?;
    println!(
        "corpus: {} bytes, {} domain(s)",
        corpus.len(),
        compiled.len()
    );
    Ok(())
}

fn cmd_list(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains"])?;
    let root = domains_root(&parsed);
    let skills = load_all(&root)?;
    for skill in &skills {
        println!("{} ({} components)", skill.domain, skill.components.len());
        for c in &skill.components {
            println!("  {} ({} principles)", c.id, c.principles.len());
        }
    }
    Ok(())
}

fn cmd_route(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains"])?;
    let root = domains_root(&parsed);
    let query = parsed.positionals.join(" ");
    if query.trim().is_empty() {
        return Err(Error::Model("route needs a task text".into()));
    }
    let skills = load_all(&root)?;
    let hits = router::route(&skills, &query);
    if hits.is_empty() {
        println!("no match");
        return Ok(());
    }
    let domain = router::best_domain(&hits).unwrap_or("");
    println!("domain: {domain}");
    for hit in hits.iter().filter(|h| h.domain == domain).take(5) {
        let path = format!("{}/{}/{}", hit.domain, hit.component, hit.principle_id);
        match &hit.guide {
            Some(g) => println!(
                "  {:.2}  {path} — {} [guide: {g}]",
                hit.score, hit.principle
            ),
            None => println!("  {:.2}  {path} — {}", hit.score, hit.principle),
        }
    }
    if let Some(top) = hits.iter().find(|h| h.domain == domain) {
        println!(
            "show: lucid show {}/{}/{}",
            top.domain, top.component, top.principle_id
        );
    }
    Ok(())
}

fn harness_roots() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut roots = Vec::new();
    for name in ["workbuddy", "claude", "codex", "cursor", "gemini"] {
        let base = home.join(format!(".{name}"));
        if base.is_dir() {
            roots.push(base.join("skills"));
        }
    }
    if roots.is_empty() {
        roots.push(home.join(".lucid").join("skills"));
    }
    roots
}

fn target_roots(parsed: &Args) -> Result<Vec<PathBuf>> {
    if let Some(root) = parsed.values.get("--root") {
        return Ok(vec![PathBuf::from(root)]);
    }
    if parsed.flags.iter().any(|f| f == "--auto") {
        return Ok(harness_roots());
    }
    Err(Error::Model("install needs --root DIR or --auto".into()))
}

fn cmd_index(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains"])?;
    let root = domains_root(&parsed);
    let skills = load_all(&root)?;
    println!("domains: {}", skills.len());
    for skill in &skills {
        let first = skill
            .description
            .split(". ")
            .next()
            .unwrap_or(&skill.description);
        let comps: Vec<String> = skill.components.iter().map(|c| c.id.clone()).collect();
        println!(
            "{} | {} | components: {}",
            skill.domain,
            first,
            comps.join(", ")
        );
    }
    println!("next: lucid find \"<task>\" then lucid show <domain>/<component>/<principle>");
    Ok(())
}

fn cmd_show(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains"])?;
    let root = domains_root(&parsed);
    let path = parsed
        .positionals
        .first()
        .ok_or_else(|| Error::Model("show needs <domain>/<component>/<principle>".into()))?;
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() != 3 {
        return Err(Error::Model(
            "show path must be <domain>/<component>/<principle>".into(),
        ));
    }
    let skill = lucid_core::store::load_domain(&root.join(parts[0]))?;
    let component = skill
        .component(parts[1])
        .ok_or_else(|| Error::Model(format!("unknown component '{}'", parts[1])))?;
    let principle = component
        .principles
        .iter()
        .find(|p| p.id == parts[2])
        .ok_or_else(|| Error::Model(format!("unknown principle '{}'", parts[2])))?;
    println!("domain: {}", skill.domain);
    println!("component: {}", component.id);
    println!("principle: {} ({})", principle.name, principle.id);
    println!("law: {}", principle.law);
    println!("why: {}", principle.why);
    println!("how: {}", principle.how);
    println!("break: {}", principle.deliberate_break);
    for g in &principle.guides {
        println!();
        println!("guide: {} — {}", g.id, g.title);
        println!("when: {}", g.when);
        for (i, step) in g.steps.iter().enumerate() {
            println!("step {}: {}", i + 1, step);
        }
        for c in &g.code {
            if c.language.trim().is_empty() {
                println!("code:");
            } else {
                println!("code ({}):", c.language);
            }
            println!("{}", c.body);
        }
        for p in &g.pitfalls {
            println!("pitfall: {p}");
        }
        for v in &g.verify {
            println!("verify: {v}");
        }
        println!("sources: {}", g.sources.join(", "));
    }
    for sid in principle
        .standards
        .iter()
        .chain(principle.practitioner_notes.iter())
    {
        let found = skill
            .standards
            .iter()
            .chain(skill.practitioner_notes.iter())
            .find(|s| &s.id == sid);
        match found {
            Some(s) => {
                println!("source {} | {} | {}", s.id, s.title, s.locator);
                println!("quote: {}", s.quote);
                if !s.url.trim().is_empty() {
                    println!("url: {}", s.url);
                }
                if !s.path.trim().is_empty() {
                    println!("path: {}", s.path);
                }
            }
            None => println!("source {sid} (missing)"),
        }
    }
    Ok(())
}

fn load_and_check(root: &Path) -> Result<Vec<lucid_core::Skill>> {
    let skills = load_all(root)?;
    for skill in &skills {
        let issues = validate(skill);
        if !issues.is_empty() {
            return Err(Error::Model(format!(
                "domain {} fails the gate; fix it first",
                skill.domain
            )));
        }
    }
    let corpus_issues = validate_corpus(&skills);
    if !corpus_issues.is_empty() {
        return Err(Error::Model(format!(
            "corpus fails the gate: {}: {}",
            corpus_issues[0].path, corpus_issues[0].message
        )));
    }
    Ok(skills)
}

fn cmd_install(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains", "--root"])?;
    let root = domains_root(&parsed);
    let dry_run = parsed.flags.iter().any(|f| f == "--dry-run");
    let skills = load_and_check(&root)?;
    for skills_root in target_roots(&parsed)? {
        let written = install::install(&skills, &skills_root, dry_run)?;
        for path in &written {
            println!(
                "{} {}",
                if dry_run { "would write" } else { "wrote" },
                path.display()
            );
        }
    }
    Ok(())
}

fn cmd_update(args: &[String]) -> Result<()> {
    let parsed = parse_args(args, &["--domains", "--root"])?;
    let root = domains_root(&parsed);
    let dry_run = parsed.flags.iter().any(|f| f == "--dry-run");
    let skills = load_and_check(&root)?;
    for skills_root in target_roots(&parsed)? {
        let report = install::update(&skills, &skills_root, dry_run)?;
        for path in &report.written {
            println!(
                "{} {}",
                if dry_run { "would write" } else { "wrote" },
                path.display()
            );
        }
        for path in &report.removed {
            println!(
                "{} {}",
                if dry_run { "would remove" } else { "removed" },
                path.display()
            );
        }
    }
    Ok(())
}
