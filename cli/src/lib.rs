#![forbid(unsafe_code)]

pub mod install;
pub mod router;

use lucid_core::compile::compile_all;
use lucid_core::error::{Error, Result};
use lucid_core::gate::validate;
use lucid_core::pack::encode_corpus;
use lucid_core::store::{find_banned_files, load_all};
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn default_domains() -> PathBuf {
    match std::env::var("LUCID_DOMAINS") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from("Domains"),
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

pub fn run(args: &[String]) -> Result<()> {
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let rest = if args.is_empty() { args } else { &args[1..] };
    match cmd {
        "gate" => cmd_gate(rest),
        "compile" => cmd_compile(rest),
        "list" => cmd_list(rest),
        "route" | "brief" => cmd_route(rest),
        "install" => cmd_install(rest),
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
         \x20 gate    [--domains DIR]           Validate every domain. Fail closed.\n\
         \x20 compile [--domains DIR] [--out DIR]  Compile domains to binary payloads.\n\
         \x20 list    [--domains DIR]           List domains and components.\n\
         \x20 route   <task>                    Select the domain, principle, and guide.\n\
         \x20 install --root DIR [--dry-run]   Install domain skills, router, and updater."
    );
}

fn cmd_gate(args: &[String]) -> Result<()> {
    let root = flag(args, "--domains").map(PathBuf::from).unwrap_or_else(default_domains);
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
    if failures > 0 {
        return Err(Error::Model(format!("gate failed with {failures} issue(s)")));
    }
    println!("gate ok: {} domain(s)", skills.len());
    Ok(())
}

fn cmd_compile(args: &[String]) -> Result<()> {
    let root = flag(args, "--domains").map(PathBuf::from).unwrap_or_else(default_domains);
    let out = flag(args, "--out").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("out"));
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
    println!("corpus: {} bytes, {} domain(s)", corpus.len(), compiled.len());
    Ok(())
}

fn cmd_list(args: &[String]) -> Result<()> {
    let root = flag(args, "--domains").map(PathBuf::from).unwrap_or_else(default_domains);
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
    let root = flag(args, "--domains").map(PathBuf::from).unwrap_or_else(default_domains);
    let query = args
        .iter()
        .filter(|a| !a.starts_with("--"))
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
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
        match &hit.guide {
            Some(g) => println!(
                "  {:.2}  {}/{} — {} [guide: {g}]",
                hit.score, hit.component, hit.principle, hit.domain
            ),
            None => println!(
                "  {:.2}  {}/{} — {}",
                hit.score, hit.component, hit.principle, hit.domain
            ),
        }
    }
    Ok(())
}

fn cmd_install(args: &[String]) -> Result<()> {
    let root = flag(args, "--domains").map(PathBuf::from).unwrap_or_else(default_domains);
    let skills_root = flag(args, "--root")
        .map(PathBuf::from)
        .ok_or_else(|| Error::Model("install needs --root DIR".into()))?;
    let dry_run = args.iter().any(|a| a == "--dry-run");
    let skills = load_all(&root)?;
    for skill in &skills {
        let issues = validate(skill);
        if !issues.is_empty() {
            return Err(Error::Model(format!(
                "domain {} fails the gate; fix it before install",
                skill.domain
            )));
        }
    }
    let written = install::install(&skills, &skills_root, dry_run)?;
    for path in &written {
        println!("{} {}", if dry_run { "would write" } else { "wrote" }, path.display());
    }
    Ok(())
}
