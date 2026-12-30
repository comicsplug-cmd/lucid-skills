//! Lucid v1 CLI. Every command prints exactly one machine-readable proto3 text
//! format record to stdout. No prose, no Markdown, no human-oriented banners.
//!
//! Commands:
//!   index                                    -> RouteIndex (capability index)
//!   route <framework-id>... [--index FILE]   -> RouteReport (router handoff)
//!   deliver <framework-id>... | --route FILE -> SkillDelivery (to the model)
//!   check <id> <guide> "<artifact>"          -> CheckReport
//!   check pack <file>                        -> CheckReport
//!   gate [--tier L1|L2|L3|L4]                -> GateReport
//!   compile [--out DIR]                      -> IdListReport
//!   install [--router] [--frameworks ...]    -> DeliveryReport
//!   installed --root DIR                     -> IdListReport

use lucid_core::error::{Error, Result};
use lucid_core::textproto::Record;
use lucid_core::v1::compile::{build_router_index, compile_dir};
use lucid_core::v1::gates::{self, GateTier};
use lucid_core::v1::generated::{
    CheckReport, DeliveryReport, Framework, GateReport, IdListReport, RouteIndex, RouteReport,
    SkillDelivery,
};
use lucid_core::v1::install::{self, InstallOptions};
use lucid_core::v1::router;
use lucid_core::v1::store::load_all;
use lucid_core::v1::{
    decode_pack, decode_pack_envelope, CHECKREPORT_MAGIC, IDLISTREPORT_MAGIC, SKILLDELIVERY_MAGIC,
};
use std::path::{Path, PathBuf};

const DEFAULT_SOURCE: &str = "frameworks";
const DEFAULT_OUT: &str = "out";

pub fn run(args: &[String]) -> Result<()> {
    if args.is_empty() {
        print_usage()?;
        return Ok(());
    }
    match args[0].as_str() {
        "index" => cmd_index(&args[1..]),
        "route" => cmd_route(&args[1..]),
        "deliver" => cmd_deliver(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "gate" => cmd_gate(&args[1..]),
        "compile" => cmd_compile(&args[1..]),
        "install" => cmd_install(&args[1..]),
        "installed" => cmd_installed(&args[1..]),
        "--help" | "-h" | "help" => print_usage(),
        other => Err(Error::Model(format!("unknown command '{other}'"))),
    }
}

fn print_usage() -> Result<()> {
    let report = IdListReport {
        magic: "lucid.usage.v1".to_string(),
        count: 9,
        ids: vec![
            "index [--source DIR]".into(),
            "route <framework-id>... [--source DIR | --index FILE]".into(),
            "deliver <framework-id>... | --route FILE [--root DIR] [--index FILE]".into(),
            "check <id> <guide> \"<artifact>\" [--source DIR | --pack FILE]".into(),
            "check pack <file>".into(),
            "gate [--tier L1|L2|L3|L4] [--source DIR] [--include-draft]".into(),
            "compile [--source DIR] [--out DIR] [--commit SHA]".into(),
            "install [--source DIR] [--root DIR] [--router] [--frameworks a,b] [--all] [--include-draft] [--dry-run] [--commit SHA]".into(),
            "installed --root DIR".into(),
        ],
    };
    print!("{}", report.to_textproto());
    Ok(())
}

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

fn flag_values(args: &[String], name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut iter = args.iter();
    while let Some(a) = iter.next() {
        if a == name {
            if let Some(v) = iter.next() {
                for part in v.split(',') {
                    let p = part.trim();
                    if !p.is_empty() {
                        out.push(p.to_string());
                    }
                }
            }
            continue;
        }
        if let Some(rest) = a.strip_prefix(&format!("{name}=")) {
            for part in rest.split(',') {
                let p = part.trim();
                if !p.is_empty() {
                    out.push(p.to_string());
                }
            }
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
            if matches!(
                a.as_str(),
                "--source"
                    | "--root"
                    | "--out"
                    | "--commit"
                    | "--pack"
                    | "--tier"
                    | "--index"
                    | "--route"
                    | "--frameworks"
            ) {
                skip_next = true;
            }
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn source_root(args: &[String]) -> PathBuf {
    flag_value(args, "--source")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_SOURCE))
}

fn load_from_packs_or_source(args: &[String]) -> Result<Vec<Framework>> {
    let packs = flag_values(args, "--pack");
    if !packs.is_empty() {
        let mut out = Vec::new();
        for path in packs {
            let bytes = std::fs::read(&path).map_err(|e| Error::Io(format!("{path}: {e}")))?;
            let pack = decode_pack_envelope(&bytes)?;
            if let Some(f) = pack.framework {
                out.push(f);
            }
        }
        return Ok(out);
    }
    load_all(&source_root(args))
}

fn print_record<T: LucidRecord>(record: &T) -> Result<()> {
    print!("{}", record.textproto());
    Ok(())
}

trait LucidRecord {
    fn textproto(&self) -> String;
}
impl LucidRecord for RouteIndex {
    fn textproto(&self) -> String {
        self.to_textproto()
    }
}
impl LucidRecord for RouteReport {
    fn textproto(&self) -> String {
        self.to_textproto()
    }
}
impl LucidRecord for SkillDelivery {
    fn textproto(&self) -> String {
        self.to_textproto()
    }
}
impl LucidRecord for CheckReport {
    fn textproto(&self) -> String {
        self.to_textproto()
    }
}
impl LucidRecord for GateReport {
    fn textproto(&self) -> String {
        self.to_textproto()
    }
}
impl LucidRecord for DeliveryReport {
    fn textproto(&self) -> String {
        self.to_textproto()
    }
}
impl LucidRecord for IdListReport {
    fn textproto(&self) -> String {
        self.to_textproto()
    }
}

fn cmd_index(args: &[String]) -> Result<()> {
    let index = build_router_index(&source_root(args))?;
    print_record(&index)
}

fn cmd_route(args: &[String]) -> Result<()> {
    let selected = positional(args);
    if selected.is_empty() {
        return Err(Error::Model(
            "route requires the framework ids selected by the router".into(),
        ));
    }
    let index = if let Some(path) = flag_value(args, "--index") {
        let bytes = std::fs::read(&path).map_err(|e| Error::Io(format!("{path}: {e}")))?;
        RouteIndex::decode(&bytes)
            .map_err(|e| Error::Model(format!("{path}: invalid RouteIndex: {e}")))?
    } else {
        let frameworks = load_from_packs_or_source(args)?;
        router::build_index(&frameworks)
    };
    print_record(&router::route(&selected, &index)?)
}

fn cmd_deliver(args: &[String]) -> Result<()> {
    let root = flag_value(args, "--root")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("installed"));
    let mut ids = positional(args);
    if let Some(path) = flag_value(args, "--route") {
        let text = std::fs::read_to_string(&path).map_err(|e| Error::Io(format!("{path}: {e}")))?;
        let mut r = Record::parse(&text)
            .map_err(|e| Error::Model(format!("{path}: invalid RouteReport: {e}")))?;
        for mut m in r.take_repeated_message("matches")? {
            let id = m
                .take_string("framework_id")?
                .ok_or_else(|| Error::Model(format!("{path}: match missing framework_id")))?;
            ids.push(id);
        }
    }
    if ids.is_empty() {
        return Err(Error::Model(
            "deliver requires framework ids or --route FILE".into(),
        ));
    }

    // Validate the router's selection against the installed capability index.
    let index_path = flag_value(args, "--index")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("lucid-router/router.pb"));
    if index_path.is_file() {
        let bytes = std::fs::read(&index_path)
            .map_err(|e| Error::Io(format!("{}: {e}", index_path.display())))?;
        let index = RouteIndex::decode(&bytes).map_err(|e| {
            Error::Model(format!("{}: invalid RouteIndex: {e}", index_path.display()))
        })?;
        router::route(&ids, &index)?;
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut skills = Vec::new();
    for id in &ids {
        if !seen.insert(id.as_str()) {
            continue;
        }
        let pack_path = root.join(id).join("framework.pb");
        let bytes = std::fs::read(&pack_path)
            .map_err(|e| Error::Io(format!("{}: {e}", pack_path.display())))?;
        let framework = decode_pack(&bytes)?;
        skills.push(router::load(&framework));
    }
    print_record(&SkillDelivery {
        magic: SKILLDELIVERY_MAGIC.to_string(),
        framework_count: skills.len() as u32,
        skills,
    })
}

fn cmd_check(args: &[String]) -> Result<()> {
    let pos = positional(args);
    if pos.first().map(|s| s.as_str()) == Some("pack") {
        let path = pos
            .get(1)
            .ok_or_else(|| Error::Model("check pack requires a file".into()))?;
        let bytes = std::fs::read(path).map_err(|e| Error::Io(format!("{path}: {e}")))?;
        let pack = decode_pack_envelope(&bytes)?;
        let fw = pack
            .framework
            .as_ref()
            .ok_or_else(|| Error::Model("pack missing framework payload".into()))?;
        let report = CheckReport {
            magic: CHECKREPORT_MAGIC.to_string(),
            framework_id: fw.id.clone(),
            pass: true,
            verdict: "PASS".to_string(),
            criterion: "envelope magic, schema_hash, content_sha256".to_string(),
            detail: format!("content_sha256={}", pack.content_sha256),
        };
        return print_record(&report);
    }
    let id = pos
        .first()
        .ok_or_else(|| Error::Model("check requires framework id".into()))?;
    let guide = pos
        .get(1)
        .ok_or_else(|| Error::Model("check requires guide id".into()))?;
    let artifact = pos
        .get(2)
        .ok_or_else(|| Error::Model("check requires artifact text".into()))?;
    let frameworks = load_from_packs_or_source(args)?;
    let framework = frameworks
        .iter()
        .find(|f| f.id == *id)
        .ok_or_else(|| Error::Model(format!("unknown framework '{id}'")))?;
    print_record(&router::check(framework, guide, artifact)?)
}

fn cmd_gate(args: &[String]) -> Result<()> {
    let tier = match flag_value(args, "--tier") {
        Some(s) => GateTier::parse(&s)?,
        None => GateTier::L4,
    };
    let root = source_root(args);
    let frameworks = load_all(&root)?;
    let report = gates::run(
        &frameworks,
        Path::new(&root),
        tier,
        has_flag(args, "--include-draft"),
    );
    print_record(&report)
}

fn cmd_compile(args: &[String]) -> Result<()> {
    let source = source_root(args);
    let out = flag_value(args, "--out")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_OUT));
    let commit = flag_value(args, "--commit").unwrap_or_else(|| "local".to_string());
    let ids = compile_dir(&source, &out, &commit)?;
    let index = build_router_index(&source)?;
    let idx_bytes = index.encode_to_vec();
    std::fs::write(out.join("router.pb"), &idx_bytes)
        .map_err(|e| Error::Io(format!("{}: {e}", out.join("router.pb").display())))?;
    std::fs::write(out.join("ROUTE.textproto"), index.to_textproto().as_bytes())
        .map_err(|e| Error::Io(format!("{}: {e}", out.join("ROUTE.textproto").display())))?;
    let report = IdListReport {
        magic: "lucid.compile.v1".to_string(),
        count: ids.len() as u32,
        ids,
    };
    print_record(&report)
}

fn cmd_install(args: &[String]) -> Result<()> {
    let source = source_root(args);
    let root = flag_value(args, "--root")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("installed"));
    let opts = InstallOptions {
        frameworks: flag_values(args, "--frameworks"),
        all: has_flag(args, "--all"),
        include_draft: has_flag(args, "--include-draft"),
        router: has_flag(args, "--router"),
        dry_run: has_flag(args, "--dry-run"),
        source_commit: flag_value(args, "--commit").unwrap_or_else(|| "local".to_string()),
    };
    print_record(&install::install(&root, &source, &opts)?)
}

fn cmd_installed(args: &[String]) -> Result<()> {
    let root = flag_value(args, "--root")
        .map(PathBuf::from)
        .ok_or_else(|| Error::Model("installed requires --root DIR".into()))?;
    let ids = install::installed(&root)?;
    let report = IdListReport {
        magic: IDLISTREPORT_MAGIC.to_string(),
        count: ids.len() as u32,
        ids,
    };
    print_record(&report)
}
