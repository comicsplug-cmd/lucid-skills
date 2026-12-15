#![forbid(unsafe_code)]
//! `lucid` — law-governed craft guides: embedded corpus, BM25 router, harness installer.
//! CLI surface and exit codes per DELIVERY.md §5.

pub mod embed;
pub mod index;
pub mod install;
pub mod route;
pub mod update;

use index::Index;
use lucid_core::compile::{
    check_budgets, compile_guide, compile_laws, compile_skill, compile_source, validate,
    BUDGET_GUIDE, BUDGET_LAW_LINE, BUDGET_SKILL_BODY,
};
use lucid_core::gate::{date_tuple, format_gate, gate_store};
use lucid_core::store::{self, DomainStore};
use lucid_core::token::tok;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const EXIT_OK: i32 = 0;
pub const EXIT_ERR: i32 = 1;
pub const EXIT_NO_MATCH: i32 = 3;
pub const EXIT_NO_HARNESS: i32 = 4;

const VALUE_FLAGS: [&str; 8] = [
    "session", "limit", "domain", "out", "target", "dir", "version", "repo",
];
const BOOL_FLAGS: [&str; 7] = [
    "json",
    "check",
    "dry-run",
    "with-updater",
    "force",
    "help",
    "all",
];

pub fn usage() -> String {
    [
        "lucid — law-governed craft guides (embedded corpus)",
        "",
        "USAGE:",
        "  lucid brief \"<task>\" [--session <id>]      route -> domain, component laws, guide ids (exit 3: no match)",
        "  lucid route \"<task>\" [--limit n]           ids + scores only",
        "  lucid guide search \"<job>\" [--domain d]    guide ids + titles",
        "  lucid guide show <domain>/<id>             full guide payload",
        "  lucid laws <domain>/<Component>            law lines for a component",
        "  lucid law <domain>/<Component>/<Name>      one law line",
        "  lucid domain <name>                        compiled domain brief (law map + guide index)",
        "  lucid src <domain>/<id> [--all]            source line (url + quote + locator); --all = every quote",
        "  lucid list domains|components|guides       ids",
        "  lucid doctor                               version, corpus hash, harness scan, legacy leftovers",
        "  lucid install [--target id]... [--dir root]... [--dry-run] [--with-updater]",
        "  lucid uninstall [--target id]... [--dir root]... [--dry-run]",
        "  lucid update [--check] [--version X] [--force]",
        "  lucid compile <store> [--out dir] [--check]",
        "  lucid gate <store> [--domain d]...",
        "  lucid next <store>",
        "  lucid release-audit [--repo owner/name]",
        "  lucid export <store> [--domain d]",
        "",
        "GLOBAL:",
        "  --json     machine-readable envelope {ok, command, data}",
        "  --version  print version + embedded corpus hash",
        "  --help     this text",
        "",
        "EXIT CODES: 0 ok · 1 error · 3 no guide match · 4 no harness detected",
        "",
    ]
    .join("\n")
}

#[derive(Debug, Default)]
struct Parsed {
    pos: Vec<String>,
    opts: HashMap<String, Vec<String>>,
    bools: Vec<String>,
}

impl Parsed {
    fn flag(&self, name: &str) -> bool {
        self.bools.iter().any(|b| b == name)
    }
    fn opt(&self, name: &str) -> Option<&str> {
        self.opts
            .get(name)
            .and_then(|v| v.last())
            .map(|s| s.as_str())
    }
    fn opt_all(&self, name: &str) -> Vec<String> {
        self.opts.get(name).cloned().unwrap_or_default()
    }
}

fn parse_args(args: &[String]) -> Result<Parsed, String> {
    let mut p = Parsed::default();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--" {
            p.pos.extend(args[i + 1..].iter().cloned());
            break;
        }
        if a == "-h" || a == "--help" {
            p.bools.push("help".to_string());
            i += 1;
            continue;
        }
        if let Some(rest) = a.strip_prefix("--") {
            let (name, inline) = match rest.split_once('=') {
                Some((n, v)) => (n.to_string(), Some(v.to_string())),
                None => (rest.to_string(), None),
            };
            if VALUE_FLAGS.contains(&name.as_str()) {
                let val = match inline {
                    Some(v) => v,
                    None => {
                        i += 1;
                        if i >= args.len() {
                            return Err(format!("--{} needs a value", name));
                        }
                        args[i].clone()
                    }
                };
                p.opts.entry(name).or_default().push(val);
            } else if BOOL_FLAGS.contains(&name.as_str()) {
                p.bools.push(name);
            } else {
                return Err(format!("unknown flag --{}", name));
            }
        } else {
            p.pos.push(a.clone());
        }
        i += 1;
    }
    Ok(p)
}

fn ok_envelope(command: &str, data: Value) -> String {
    serde_json::to_string_pretty(&json!({"ok": true, "command": command, "data": data}))
        .unwrap_or_default()
}

fn err_envelope(command: &str, msg: &str) -> String {
    serde_json::to_string_pretty(&json!({"ok": false, "command": command, "error": msg}))
        .unwrap_or_default()
}

fn emit(command: &str, data: Value) {
    println!("{}", ok_envelope(command, data));
}

// ---- query commands ------------------------------------------------------

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn cmd_brief(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let task = p
        .pos
        .first()
        .ok_or("usage: lucid brief \"<task>\" [--session <id>]")?;
    let session = p.opt("session");
    let c = embed::corpus();
    let idx = Index::build(&c.meta);
    let hits = route::rank(&idx, task);
    let best = hits.first().map(|h| h.score).unwrap_or(0.0);
    match route::brief_from_hits(task, &hits, session)? {
        None => {
            let msg = "no lucid guide matches; proceed without lucid";
            if json_mode {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "ok": false,
                        "command": "brief",
                        "data": {"match": round2(best), "threshold": route::tau(), "message": msg}
                    }))
                    .unwrap_or_default()
                );
            } else {
                println!("{}", msg);
            }
            Ok(EXIT_NO_MATCH)
        }
        Some(b) => {
            if json_mode {
                let data = json!({
                    "query": b.query,
                    "domain": b.domain,
                    "component": b.component,
                    "match": round2(b.match_score),
                    "laws": b.laws,
                    "guides": b.guides.iter().map(|h| json!({
                        "domain": h.domain, "component": h.component, "id": h.id, "title": h.title, "score": round2(h.score)
                    })).collect::<Vec<_>>(),
                    "next": b.next,
                    "other": b.other.iter().map(|(d, s)| json!({"domain": d, "score": round2(*s)})).collect::<Vec<_>>(),
                    "session": b.session,
                });
                emit("brief", data);
            } else {
                print!("{}", b.to_text());
            }
            Ok(EXIT_OK)
        }
    }
}

fn cmd_route(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let task = p
        .pos
        .first()
        .ok_or("usage: lucid route \"<task>\" [--limit n]")?;
    let limit: usize = match p.opt("limit") {
        Some(v) => v
            .parse()
            .map_err(|_| format!("--limit expects a number, got '{}'", v))?,
        None => 3,
    };
    let c = embed::corpus();
    let idx = Index::build(&c.meta);
    let hits = route::rank(&idx, task);
    let top: Vec<&route::Hit> = hits.iter().take(limit).collect();
    if json_mode {
        emit(
            "route",
            json!({
                "query": task,
                "hits": top.iter().map(|h| json!({
                    "domain": h.domain, "component": h.component, "id": h.id, "score": round2(h.score)
                })).collect::<Vec<_>>(),
            }),
        );
    } else {
        for h in &top {
            println!("{}/{}  {:.2}", h.domain, h.id, h.score);
        }
    }
    Ok(EXIT_OK)
}

fn cmd_guide(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let sub = p.pos.first().map(|s| s.as_str()).unwrap_or("");
    let c = embed::corpus();
    match sub {
        "search" => {
            let query = p
                .pos
                .get(1)
                .ok_or("usage: lucid guide search \"<job>\" [--domain d]")?;
            let domain_filter = p.opt("domain");
            if let Some(d) = domain_filter {
                if !c.payloads.domains.contains_key(d) {
                    return Err(format!(
                        "unknown domain '{}' (have: {})",
                        d,
                        c.payloads
                            .domains
                            .keys()
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
            }
            let mut meta = c.meta.clone();
            if let Some(d) = domain_filter {
                meta.guides.retain(|g| g.domain == d);
            }
            let idx = Index::build(&meta);
            let hits: Vec<route::Hit> = route::rank(&idx, query).into_iter().take(8).collect();
            if json_mode {
                emit(
                    "guide search",
                    json!({
                        "query": query,
                        "domain": domain_filter,
                        "results": hits.iter().map(|h| json!({
                            "domain": h.domain, "component": h.component, "id": h.id, "title": h.title, "score": round2(h.score)
                        })).collect::<Vec<_>>(),
                    }),
                );
            } else if hits.is_empty() {
                println!("no guides match \"{}\"", query);
            } else {
                for h in &hits {
                    println!("{}/{} = {}  ({:.1})", h.domain, h.id, h.title, h.score);
                }
            }
            Ok(EXIT_OK)
        }
        "show" => {
            let target = p
                .pos
                .get(1)
                .ok_or("usage: lucid guide show <domain>/<id>")?;
            let (domain, id) = target
                .split_once('/')
                .ok_or_else(|| format!("expected <domain>/<id>, got '{}'", target))?;
            let dp = c.payloads.domains.get(domain).ok_or_else(|| {
                format!(
                    "unknown domain '{}' (have: {})",
                    domain,
                    c.payloads
                        .domains
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
            let payload = dp.guides.get(id).ok_or_else(|| {
                format!(
                    "unknown guide '{}' in domain '{}' (try: lucid guide search \"<job>\" --domain {})",
                    id, domain, domain
                )
            })?;
            if json_mode {
                emit(
                    "guide show",
                    json!({"domain": domain, "id": id, "payload": payload}),
                );
            } else {
                print!("{}", payload);
            }
            Ok(EXIT_OK)
        }
        _ => Err(
            "usage: lucid guide search \"<job>\" [--domain d] | lucid guide show <domain>/<id>"
                .to_string(),
        ),
    }
}

fn cmd_laws(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let target = p
        .pos
        .first()
        .ok_or("usage: lucid laws <domain>/<Component>")?;
    let (domain, component) = target
        .split_once('/')
        .ok_or_else(|| format!("expected <domain>/<Component>, got '{}'", target))?;
    let c = embed::corpus();
    let dp = c.payloads.domains.get(domain).ok_or_else(|| {
        format!(
            "unknown domain '{}' (have: {})",
            domain,
            c.payloads
                .domains
                .keys()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        )
    })?;
    let payload = dp.laws.get(component).ok_or_else(|| {
        format!(
            "unknown component '{}' in domain '{}' (have: {})",
            component,
            domain,
            dp.laws.keys().cloned().collect::<Vec<_>>().join(", ")
        )
    })?;
    if json_mode {
        emit(
            "laws",
            json!({"domain": domain, "component": component, "payload": payload}),
        );
    } else {
        print!("{}", payload);
    }
    Ok(EXIT_OK)
}

fn cmd_law(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let target = p
        .pos
        .first()
        .ok_or("usage: lucid law <domain>/<Component>/<Name>")?;
    let (domain, rest) = target
        .split_once('/')
        .ok_or_else(|| format!("expected <domain>/<Component>/<Name>, got '{}'", target))?;
    let (component, name) = rest
        .rsplit_once('/')
        .ok_or_else(|| format!("expected <domain>/<Component>/<Name>, got '{}'", target))?;
    let c = embed::corpus();
    let dp = c
        .payloads
        .domains
        .get(domain)
        .ok_or_else(|| format!("unknown domain '{}'", domain))?;
    let payload = dp.laws.get(component).ok_or_else(|| {
        format!(
            "unknown component '{}' in domain '{}' (have: {})",
            component,
            domain,
            dp.laws.keys().cloned().collect::<Vec<_>>().join(", ")
        )
    })?;
    let prefix = format!("{} | ", name);
    let line = payload
        .lines()
        .find(|l| l.starts_with(&prefix))
        .ok_or_else(|| {
            format!(
                "unknown law '{}' in {}/{} (try: lucid laws {}/{})",
                name, domain, component, domain, component
            )
        })?;
    if json_mode {
        emit(
            "law",
            json!({"domain": domain, "component": component, "name": name, "line": line}),
        );
    } else {
        println!("{}", line);
    }
    Ok(EXIT_OK)
}

fn cmd_domain(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let name = p.pos.first().ok_or("usage: lucid domain <name>")?;
    let c = embed::corpus();
    let dp = c.payloads.domains.get(name).ok_or_else(|| {
        format!(
            "unknown domain '{}' (have: {})",
            name,
            c.payloads
                .domains
                .keys()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        )
    })?;
    if json_mode {
        emit("domain", json!({"domain": name, "payload": dp.skill}));
    } else {
        print!("{}", dp.skill);
    }
    Ok(EXIT_OK)
}

fn cmd_src(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let target = p.pos.first().ok_or("usage: lucid src <domain>/<id>")?;
    let (domain, id) = target
        .split_once('/')
        .ok_or_else(|| format!("expected <domain>/<id>, got '{}'", target))?;
    let c = embed::corpus();
    let dp = c
        .payloads
        .domains
        .get(domain)
        .ok_or_else(|| format!("unknown domain '{}'", domain))?;
    let payload = dp.sources.get(id).ok_or_else(|| {
        format!(
            "unknown source '{}' in domain '{}' (have: {})",
            id,
            domain,
            dp.sources.keys().cloned().collect::<Vec<_>>().join(", ")
        )
    })?;
    let full = p.flag("all");
    let shown: String = if full {
        payload.clone()
    } else {
        match payload.lines().next() {
            Some(l) => format!("{}\n", l),
            None => String::new(),
        }
    };
    if json_mode {
        emit(
            "src",
            json!({"domain": domain, "id": id, "lines": payload.lines().count(), "payload": shown}),
        );
    } else {
        print!("{}", shown);
    }
    Ok(EXIT_OK)
}

fn cmd_list(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let what = p.pos.first().map(|s| s.as_str()).unwrap_or("");
    let c = embed::corpus();
    let items: Vec<String> = match what {
        "domains" => c.meta.domains.iter().map(|d| d.name.clone()).collect(),
        "components" => c
            .meta
            .domains
            .iter()
            .flat_map(|d| {
                d.components
                    .iter()
                    .map(move |x| format!("{}/{}", d.name, x.id))
            })
            .collect(),
        "guides" => c
            .meta
            .guides
            .iter()
            .map(|g| format!("{}/{}", g.domain, g.id))
            .collect(),
        _ => return Err("usage: lucid list domains|components|guides".to_string()),
    };
    if json_mode {
        emit("list", json!({"kind": what, "items": items}));
    } else {
        for i in &items {
            println!("{}", i);
        }
    }
    Ok(EXIT_OK)
}

// ---- maintenance commands ------------------------------------------------

fn cmd_doctor(_p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let (text, data) = install::doctor();
    if json_mode {
        emit("doctor", data);
    } else {
        println!("{}", text);
    }
    Ok(EXIT_OK)
}

fn cmd_install(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let opts = install::InstallOpts {
        targets: p.opt_all("target"),
        dirs: p.opt_all("dir"),
        dry_run: p.flag("dry-run"),
        with_updater: p.flag("with-updater"),
    };
    match install::install(&opts) {
        Ok(lines) => {
            if json_mode {
                emit("install", json!({"dry_run": opts.dry_run, "lines": lines}));
            } else {
                for l in &lines {
                    println!("{}", l);
                }
            }
            Ok(EXIT_OK)
        }
        Err(e) => {
            if json_mode {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "ok": false,
                        "command": "install",
                        "error": e.message,
                        "data": {"dry_run": opts.dry_run, "lines": e.lines}
                    }))
                    .unwrap_or_default()
                );
            } else {
                for l in &e.lines {
                    println!("{}", l);
                }
                eprintln!("lucid install: {}", e.message);
            }
            Ok(e.code)
        }
    }
}

fn cmd_uninstall(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let opts = install::InstallOpts {
        targets: p.opt_all("target"),
        dirs: p.opt_all("dir"),
        dry_run: p.flag("dry-run"),
        with_updater: false,
    };
    match install::uninstall(&opts) {
        Ok(lines) => {
            if json_mode {
                emit(
                    "uninstall",
                    json!({"dry_run": opts.dry_run, "lines": lines}),
                );
            } else {
                for l in &lines {
                    println!("{}", l);
                }
            }
            Ok(EXIT_OK)
        }
        Err(e) => {
            if json_mode {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "ok": false,
                        "command": "uninstall",
                        "error": e.message,
                        "data": {"dry_run": opts.dry_run, "lines": e.lines}
                    }))
                    .unwrap_or_default()
                );
            } else {
                for l in &e.lines {
                    println!("{}", l);
                }
                eprintln!("lucid uninstall: {}", e.message);
            }
            Ok(e.code)
        }
    }
}

fn cmd_update(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let repo = p.opt("repo").unwrap_or(update::DEFAULT_REPO);
    let (msg, data) = update::update(p.flag("check"), p.opt("version"), p.flag("force"), repo)?;
    if json_mode {
        emit("update", data);
    } else {
        println!("{}", msg);
    }
    Ok(EXIT_OK)
}

fn cmd_release_audit(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let repo = p.opt("repo").unwrap_or(update::DEFAULT_REPO);
    let (ok, lines, data) = update::release_audit(repo);
    if json_mode {
        println!(
            "{}",
            serde_json::to_string_pretty(
                &json!({"ok": ok, "command": "release-audit", "data": data})
            )
            .unwrap_or_default()
        );
    } else {
        for l in &lines {
            println!("{}", l);
        }
    }
    Ok(if ok { EXIT_OK } else { EXIT_ERR })
}

// ---- dev commands --------------------------------------------------------

fn cmd_gate(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let store_dir = p.pos.first().map(|s| s.as_str()).unwrap_or("corpus");
    let domains = p.opt_all("domain");
    let filter = if domains.is_empty() {
        None
    } else {
        Some(domains.as_slice())
    };
    match gate_store(Path::new(store_dir), filter) {
        Ok(outcome) => {
            if json_mode {
                let stats: Vec<Value> = outcome
                    .reports
                    .iter()
                    .map(|s| {
                        json!({
                            "domain": s.domain,
                            "components": s.components,
                            "laws": s.laws,
                            "guides": s.guides,
                            "sources": s.sources,
                            "skill_body_tok": s.skill_body_tok,
                            "max_law_tok": s.max_law_tok,
                            "max_law": s.max_law,
                            "max_guide_tok": s.max_guide_tok,
                            "max_guide": s.max_guide,
                            "errors": s.errors,
                            "warnings": s.warnings,
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "ok": outcome.ok,
                        "command": "gate",
                        "data": {"domains": stats, "errors": outcome.errors, "warnings": outcome.warnings}
                    }))
                    .unwrap_or_default()
                );
            } else {
                print!("{}", format_gate(&outcome));
            }
            Ok(if outcome.ok { EXIT_OK } else { EXIT_ERR })
        }
        Err(msg) => Err(msg),
    }
}

fn write_domain_payloads(out: &Path, ds: &DomainStore) -> Result<(), String> {
    let domain = &ds.meta.name;
    std::fs::create_dir_all(out.join("laws")).map_err(|e| format!("{}: {}", out.display(), e))?;
    std::fs::create_dir_all(out.join("guides")).map_err(|e| format!("{}: {}", out.display(), e))?;
    std::fs::create_dir_all(out.join("sources"))
        .map_err(|e| format!("{}: {}", out.display(), e))?;
    let skill = compile_skill(&ds.meta, &ds.components, &ds.guides);
    std::fs::write(out.join("SKILL.md"), skill).map_err(|e| e.to_string())?;
    let guide_ids: std::collections::HashSet<String> =
        ds.guides.iter().map(|g| g.id.clone()).collect();
    for c in &ds.components {
        let cl: Vec<&store::Law> = ds.laws.iter().filter(|l| l.component == c.id).collect();
        let txt = compile_laws(domain, &c.id, &cl, &guide_ids);
        std::fs::write(out.join("laws").join(format!("{}.txt", c.id)), txt)
            .map_err(|e| e.to_string())?;
    }
    for g in &ds.guides {
        let txt = compile_guide(domain, g);
        let mut p = out.join("guides");
        for part in format!("{}.txt", g.id).split('/') {
            p.push(part);
        }
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&p, txt).map_err(|e| e.to_string())?;
    }
    for s in &ds.sources {
        std::fs::write(
            out.join("sources").join(format!("{}.txt", s.id)),
            compile_source(s),
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn cmd_compile(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let store_arg = p
        .pos
        .first()
        .ok_or("usage: lucid compile <store> [--out dir] [--check]")?;
    let store_path = Path::new(store_arg);
    let check = p.flag("check");
    let out_opt = p.opt("out");
    let single = store_path.join("meta.json").is_file();
    let domains: Vec<String> = if single {
        let meta: store::Meta = serde_json::from_str(
            &std::fs::read_to_string(store_path.join("meta.json"))
                .map_err(|e| format!("{}: {}", store_path.display(), e))?,
        )
        .map_err(|e| format!("{}: meta.json does not parse: {}", store_path.display(), e))?;
        vec![meta.name]
    } else {
        let list = store::list_domains(store_path)?;
        if list.is_empty() {
            return Err(format!("no domains found under {}", store_path.display()));
        }
        list
    };

    let mut all_errs: Vec<String> = Vec::new();
    let mut all_warns: Vec<String> = Vec::new();
    let mut rows: Vec<Value> = Vec::new();
    let mut loaded: Vec<(String, DomainStore, PathBuf)> = Vec::new();

    for d in &domains {
        let dir = if single {
            store_path.to_path_buf()
        } else {
            store_path.join(d)
        };
        let ds = match store::load_domain(&dir) {
            Ok(ds) => ds,
            Err(e) => {
                all_errs.push(format!("{}: {}", d, e.join("; ")));
                continue;
            }
        };
        let (mut errs, warns, _gids) = validate(&ds.components, &ds.laws, &ds.guides, &ds.sources);
        errs.extend(check_budgets(
            &ds.meta,
            &ds.components,
            &ds.laws,
            &ds.guides,
            &ds.sources,
        ));
        for w in &warns {
            all_warns.push(format!("{}: {}", d, w));
        }
        for e in &errs {
            all_errs.push(format!("{}: {}", d, e));
        }
        let out_dir = if check {
            PathBuf::new()
        } else if single {
            match out_opt {
                Some(o) => PathBuf::from(o),
                None => PathBuf::from("out").join(d),
            }
        } else {
            PathBuf::from(out_opt.unwrap_or("out")).join(d)
        };
        rows.push(json!({
            "domain": d,
            "out": if check { Value::Null } else { json!(out_dir.to_string_lossy().replace('\\', "/")) },
            "components": ds.components.len(),
            "laws": ds.laws.len(),
            "guides": ds.guides.len(),
            "sources": ds.sources.len(),
            "errors": errs.len(),
            "warnings": warns.len(),
        }));
        loaded.push((d.clone(), ds, out_dir));
    }

    if !json_mode {
        for w in &all_warns {
            println!("WARN   {}", w);
        }
        for e in &all_errs {
            println!("ERROR  {}", e);
        }
    }
    if !all_errs.is_empty() {
        if json_mode {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "ok": false,
                    "command": "compile",
                    "data": {"domains": rows, "errors": all_errs, "warnings": all_warns}
                }))
                .unwrap_or_default()
            );
        }
        return Ok(EXIT_ERR);
    }

    if check {
        if !json_mode {
            for (d, ds, _) in &loaded {
                let (skill_body_tok, max_law_tok, max_law, max_guide_tok, max_guide) =
                    budget_stats(ds);
                println!(
                    "{:<8} PASS  {} components · {} laws · {} guides · {} sources · skill body {}/{} tok · max law {}/{} tok ({}) · max guide {}/{} tok ({})",
                    d,
                    ds.components.len(),
                    ds.laws.len(),
                    ds.guides.len(),
                    ds.sources.len(),
                    skill_body_tok,
                    BUDGET_SKILL_BODY,
                    max_law_tok,
                    BUDGET_LAW_LINE,
                    max_law,
                    max_guide_tok,
                    BUDGET_GUIDE,
                    max_guide
                );
            }
            println!(
                "compile check: PASS ({} domain(s), 0 error(s), {} warning(s))",
                loaded.len(),
                all_warns.len()
            );
        } else {
            emit(
                "compile",
                json!({"check": true, "domains": rows, "errors": all_errs, "warnings": all_warns}),
            );
        }
        return Ok(EXIT_OK);
    }

    for (d, ds, out_dir) in &loaded {
        write_domain_payloads(out_dir, ds)?;
        if !json_mode {
            println!(
                "compiled -> {}  ({} component law files, {} guides, {} sources)",
                out_dir.display(),
                ds.components.len(),
                ds.guides.len(),
                ds.sources.len()
            );
            println!(
                "store lines: components={} laws={} guides={} sources={}",
                ds.components.len(),
                ds.laws.len(),
                ds.guides.len(),
                ds.sources.len()
            );
        }
        let _ = d;
    }
    if json_mode {
        emit(
            "compile",
            json!({"check": false, "domains": rows, "errors": all_errs, "warnings": all_warns}),
        );
    }
    Ok(EXIT_OK)
}

fn budget_stats(ds: &DomainStore) -> (usize, usize, String, usize, String) {
    let skill = compile_skill(&ds.meta, &ds.components, &ds.guides);
    let body_tok = tok(lucid_core::compile::skill_body(&skill));
    let guide_ids: std::collections::HashSet<String> =
        ds.guides.iter().map(|g| g.id.clone()).collect();
    let mut max_law_tok = 0usize;
    let mut max_law = "-".to_string();
    for c in &ds.components {
        let cl: Vec<&store::Law> = ds.laws.iter().filter(|l| l.component == c.id).collect();
        if cl.is_empty() {
            continue;
        }
        let txt = compile_laws(&ds.meta.name, &c.id, &cl, &guide_ids);
        let trimmed = txt.trim().to_string();
        for ln in trimmed.split('\n').skip(1) {
            let t = tok(ln);
            if t > max_law_tok {
                max_law_tok = t;
                max_law = ln.split(" | ").next().unwrap_or("-").to_string();
            }
        }
    }
    let mut max_guide_tok = 0usize;
    let mut max_guide = "-".to_string();
    for g in &ds.guides {
        let t = tok(&compile_guide(&ds.meta.name, g));
        if t > max_guide_tok {
            max_guide_tok = t;
            max_guide = g.id.clone();
        }
    }
    (body_tok, max_law_tok, max_law, max_guide_tok, max_guide)
}

fn today_days() -> i64 {
    (route::now_secs() / 86400) as i64
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m as i64 - 3 } else { m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn cmd_next(p: &Parsed, json_mode: bool) -> Result<i32, String> {
    let store_arg = p.pos.first().map(|s| s.as_str()).unwrap_or("corpus");
    let store_path = Path::new(store_arg);
    let domains = store::list_domains(store_path)?;
    if domains.is_empty() {
        return Err(format!("no domains found under {}", store_path.display()));
    }
    let today = today_days();
    let mut queue: Vec<Value> = Vec::new();
    for d in &domains {
        let ds = match store::load_domain(&store_path.join(d)) {
            Ok(ds) => ds,
            Err(e) => return Err(format!("{}: {}", d, e.join("; "))),
        };
        let ncomp = ds.components.len();
        let with_guides = ds
            .components
            .iter()
            .filter(|c| ds.guides.iter().any(|g| g.component == c.id))
            .count();
        let served = ds
            .laws
            .iter()
            .filter(|l| {
                l.guides
                    .iter()
                    .any(|gid| ds.guides.iter().any(|g| &g.id == gid))
            })
            .count();
        let stale = ds
            .guides
            .iter()
            .filter(|g| match date_tuple(&g.updated) {
                Some((y, m, dd)) => today - days_from_civil(y, m, dd) > 30,
                None => true,
            })
            .count();
        let coverage = if ncomp > 0 {
            with_guides as f64 / ncomp as f64
        } else {
            0.0
        };
        let law_ratio = if ds.laws.is_empty() {
            1.0
        } else {
            served as f64 / ds.laws.len() as f64
        };
        let guides_per_comp = if ncomp > 0 {
            ds.guides.len() as f64 / ncomp as f64
        } else {
            0.0
        };
        queue.push(json!({
            "domain": d,
            "components": ncomp,
            "components_with_guides": with_guides,
            "laws": ds.laws.len(),
            "laws_served": served,
            "guides": ds.guides.len(),
            "stale_guides": stale,
            "coverage": (coverage * 1000.0).round() / 1000.0,
            "law_coverage": (law_ratio * 1000.0).round() / 1000.0,
            "guides_per_component": (guides_per_comp * 100.0).round() / 100.0,
            "_coverage": coverage,
            "_law_ratio": law_ratio,
        }));
    }
    queue.sort_by(|a, b| {
        let ca = a["_coverage"].as_f64().unwrap_or(0.0);
        let cb = b["_coverage"].as_f64().unwrap_or(0.0);
        let la = a["_law_ratio"].as_f64().unwrap_or(0.0);
        let lb = b["_law_ratio"].as_f64().unwrap_or(0.0);
        ca.partial_cmp(&cb)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| la.partial_cmp(&lb).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| {
                a["domain"]
                    .as_str()
                    .unwrap_or("")
                    .cmp(b["domain"].as_str().unwrap_or(""))
            })
    });
    let pick = queue[0].clone();
    let clean = |v: &Value| -> Value {
        let mut o = v.clone();
        if let Some(m) = o.as_object_mut() {
            m.remove("_coverage");
            m.remove("_law_ratio");
        }
        o
    };
    let clean_queue: Vec<Value> = queue.iter().map(clean).collect();
    if json_mode {
        emit("next", json!({"pick": clean(&pick), "queue": clean_queue}));
    } else {
        println!("next domain   {}", pick["domain"].as_str().unwrap_or(""));
        println!(
            "coverage      {}/{} components guided · {}/{} laws served · {} stale guide(s)",
            pick["components_with_guides"],
            pick["components"],
            pick["laws_served"],
            pick["laws"],
            pick["stale_guides"]
        );
        println!(
            "guides/comp   {:.2} ({} guides / {} components)",
            pick["guides_per_component"].as_f64().unwrap_or(0.0),
            pick["guides"],
            pick["components"]
        );
        println!();
        println!("queue (guides/component, domain):");
        for r in &clean_queue {
            println!(
                "  {:>5.2}  {:<10} {} guides / {} components",
                r["guides_per_component"].as_f64().unwrap_or(0.0),
                r["domain"].as_str().unwrap_or(""),
                r["guides"],
                r["components"]
            );
        }
    }
    Ok(EXIT_OK)
}

fn read_jsonl_values(path: &Path) -> Result<Vec<Value>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .map_err(|e| format!("{} line {}: {}", path.display(), i + 1, e))?;
        out.push(v);
    }
    Ok(out)
}

fn cmd_export(p: &Parsed, _json_mode: bool) -> Result<i32, String> {
    let store_arg = p.pos.first().map(|s| s.as_str()).unwrap_or("corpus");
    let store_path = Path::new(store_arg);
    let single = store_path.join("meta.json").is_file();
    let domains: Vec<String> = if single {
        let meta: store::Meta = serde_json::from_str(
            &std::fs::read_to_string(store_path.join("meta.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        vec![meta.name]
    } else {
        store::list_domains(store_path)?
    };
    let filter = p.opt("domain");
    let mut data = serde_json::Map::new();
    for d in domains {
        if let Some(f) = filter {
            if f != d {
                continue;
            }
        }
        let dir = if single {
            store_path.to_path_buf()
        } else {
            store_path.join(&d)
        };
        let meta: Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join("meta.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        data.insert(
            d,
            json!({
                "meta": meta,
                "components": read_jsonl_values(&dir.join("components.jsonl"))?,
                "laws": read_jsonl_values(&dir.join("laws.jsonl"))?,
                "guides": read_jsonl_values(&dir.join("guides.jsonl"))?,
                "sources": read_jsonl_values(&dir.join("sources.jsonl"))?,
            }),
        );
    }
    emit("export", Value::Object(data));
    Ok(EXIT_OK)
}

// ---- dispatch ------------------------------------------------------------

pub fn run(args: &[String]) -> i32 {
    if args.is_empty() {
        print!("{}", usage());
        return EXIT_OK;
    }
    let first = args[0].as_str();
    if first == "--version" || first == "-V" {
        println!("{}", embed::version_line());
        return EXIT_OK;
    }
    if first == "--help" || first == "-h" || first == "help" {
        print!("{}", usage());
        return EXIT_OK;
    }
    let parsed = match parse_args(&args[1..]) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("lucid {}: {}", first, e);
            return EXIT_ERR;
        }
    };
    if parsed.flag("help") {
        print!("{}", usage());
        return EXIT_OK;
    }
    let json_mode = parsed.flag("json");
    let res: Result<i32, String> = match first {
        "brief" => cmd_brief(&parsed, json_mode),
        "route" => cmd_route(&parsed, json_mode),
        "guide" => cmd_guide(&parsed, json_mode),
        "laws" => cmd_laws(&parsed, json_mode),
        "law" => cmd_law(&parsed, json_mode),
        "domain" => cmd_domain(&parsed, json_mode),
        "src" => cmd_src(&parsed, json_mode),
        "list" => cmd_list(&parsed, json_mode),
        "doctor" => cmd_doctor(&parsed, json_mode),
        "install" => cmd_install(&parsed, json_mode),
        "uninstall" => cmd_uninstall(&parsed, json_mode),
        "update" => cmd_update(&parsed, json_mode),
        "release-audit" => cmd_release_audit(&parsed, json_mode),
        "gate" => cmd_gate(&parsed, json_mode),
        "compile" => cmd_compile(&parsed, json_mode),
        "next" => cmd_next(&parsed, json_mode),
        "export" => cmd_export(&parsed, json_mode),
        other => Err(format!("unknown command '{}' (try: lucid --help)", other)),
    };
    match res {
        Ok(code) => code,
        Err(msg) => {
            if json_mode {
                println!("{}", err_envelope(first, &msg));
            }
            eprintln!("lucid {}: {}", first, msg);
            EXIT_ERR
        }
    }
}
