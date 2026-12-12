// lucid - query and validate the Lucid domain skills (Rust implementation).
//
// Same contract as the Python CLI: JSON envelope on --json, exit 1 on error,
// exit 2 when validate finds problems. MD -> TSV -> SQLite: the markdown
// corpus is the source, the sqlite FTS index and TSV tables are derived.

use rusqlite::{params, Connection};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

const VERSION: &str = "3.8.1";

fn tier_of(domain: &str) -> Option<&'static str> {
    match domain {
        "copywriting" | "language" | "marketing" | "paid-ads" | "product-management"
        | "seo" | "technical-documentation" | "ui" | "ux" => Some("must-follow"),
        "ai-engineering" | "analytics" | "android" | "architecture" | "backend"
        | "cli" | "code-review" | "data-engineering" | "database" | "devops" | "graphics"
        | "ios" | "learning" | "machine-learning" | "media" | "networking" | "open-source"
        | "programming" | "qa-testing" | "rust" | "statistics" | "web" => Some("consult"),
        "current-affairs" | "reverse-engineering" | "security"
        | "technical-research" => Some("inspiration"),
        _ => None,
    }
}

fn trust_of(kind: &str) -> i64 {
    match kind {
        "standard" | "rfc" => 3,
        "vendor" | "practitioner" | "example" => 2,
        _ => 1,
    }
}

#[derive(Debug)]
struct LucidError {
    code: String,
    message: String,
}
impl LucidError {
    fn new(code: &str, message: String) -> Self {
        Self { code: code.into(), message }
    }
}
type R<T> = Result<T, LucidError>;

// ---------------------------------------------------------------- args

#[derive(Default, Clone)]
struct Args {
    json: bool,
    root: Option<String>,
    db: Option<String>,
    limit: usize,
    kind: Option<String>,
    domain: Option<String>,
    component: Option<String>,
    min_trust: Option<i64>,
    session: Option<String>,
    out: Option<String>,
    vault: Option<String>,
    check: bool,
    force: bool,
    command: String,
    pos: Vec<String>,
}

fn parse_args() -> Args {
    let mut a = Args { limit: 20, ..Default::default() };
    let toks: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    let mut positional: Vec<String> = Vec::new();
    while i < toks.len() {
        let t = toks[i].clone();
        let (flag, inline) = match t.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (t.clone(), None),
        };
        let take = |i: &mut usize| -> String {
            if let Some(v) = &inline { return v.clone(); }
            *i += 1;
            toks.get(*i).cloned().unwrap_or_default()
        };
        match flag.as_str() {
            "--json" => a.json = true,
            "--root" => a.root = Some(take(&mut i)),
            "--db" => a.db = Some(take(&mut i)),
            "--limit" => a.limit = take(&mut i).parse().unwrap_or(20),
            "--kind" => a.kind = Some(take(&mut i)),
            "--domain" => a.domain = Some(take(&mut i)),
            "--component" => a.component = Some(take(&mut i)),
            "--min-trust" => a.min_trust = take(&mut i).parse().ok(),
            "--session" => a.session = Some(take(&mut i)),
            "--out" => a.out = Some(take(&mut i)),
            "--vault" => a.vault = Some(take(&mut i)),
            "--check" => a.check = true,
            "--force" => a.force = true,
            "--version" | "-V" => { println!("lucid {}", VERSION); exit(0); }
            "--help" | "-h" => {
                println!("lucid {} - query and validate the Lucid domain skills\n\nCommands: domains, components, show, search, symptoms, retrieve, route, brief, update, index, export, validate, doctor\nFlags: --json --root <path> --db <path> --limit <n>", VERSION);
                exit(0);
            }
            _ => positional.push(t),
        }
        i += 1;
    }
    if positional.is_empty() {
        println!("lucid {} - commands: domains, components, show, search, symptoms, retrieve, route, brief, update, index, export, validate, doctor", VERSION);
        exit(1);
    }
    a.command = positional[0].clone();
    a.pos = positional[1..].to_vec();
    a
}

fn expand(p: &str) -> PathBuf {
    if let Some(rest) = p.strip_prefix("~/") {
        if let Some(home) = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")) {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(p)
}

fn root_of(a: &Args) -> PathBuf {
    if let Some(r) = &a.root { return expand(r); }
    if let Ok(r) = env::var("LUCID_ROOT") { return expand(&r); }
    expand("~/.workbuddy-ai/skills")
}

fn db_of(a: &Args) -> PathBuf {
    if let Some(d) = &a.db { return expand(d); }
    if let Ok(d) = env::var("LUCID_DB") { return expand(&d); }
    expand("~/.workbuddy-ai/index/lucid.db")
}

// ---------------------------------------------------------------- parsing

fn parse_frontmatter(text: &str) -> (HashMap<String, String>, String) {
    let lines: Vec<&str> = text.lines().collect();
    if lines.first().map(|l| l.trim()) != Some("---") {
        return (HashMap::new(), text.to_string());
    }
    let mut end = None;
    for i in 1..lines.len() {
        if lines[i].trim() == "---" { end = Some(i); break; }
    }
    let Some(end) = end else { return (HashMap::new(), text.to_string()) };
    let mut data: HashMap<String, String> = HashMap::new();
    let mut key = String::new();
    for line in &lines[1..end] {
        if line.trim().is_empty() { continue; }
        if (line.starts_with(' ') || line.starts_with('\t')) && !key.is_empty() {
            let cur = data.get(&key).cloned().unwrap_or_default();
            data.insert(key.clone(), format!("{} {}", cur, line.trim()).trim().to_string());
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            key = k.trim().to_string();
            let v = v.trim();
            data.insert(key.clone(), if v == "|" || v == ">" { String::new() } else { v.to_string() });
        }
    }
    (data, lines[end + 1..].join("\n"))
}

fn section(body: &str, heading: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in body.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            if inside { break; }
            inside = rest.trim().to_lowercase().starts_with(&heading.to_lowercase());
            continue;
        }
        if inside { out.push(line); }
    }
    out.join("\n").trim().to_string()
}

fn first_paragraph(body: &str) -> String {
    let mut buf: Vec<&str> = Vec::new();
    for line in body.lines() {
        if line.starts_with('#') { continue; }
        if line.trim().is_empty() {
            if !buf.is_empty() { break; }
            continue;
        }
        buf.push(line);
    }
    buf.join(" ").trim().to_string()
}

fn normalise(s: &str) -> String {
    let mut out = String::new();
    let mut last_space = true;
    for ch in s.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() { out.push(ch); last_space = false; }
        else if !last_space { out.push(' '); last_space = true; }
    }
    out.trim().to_string()
}

fn sorted_files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(rd) => rd.flatten().map(|e| e.path())
            .filter(|p| p.extension().map(|e| e == ext).unwrap_or(false)).collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

fn all_files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut v = Vec::new();
    fn walk(d: &Path, ext: &str, v: &mut Vec<PathBuf>) {
        if let Ok(rd) = fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() { walk(&p, ext, v); }
                else if p.extension().map(|x| x == ext).unwrap_or(false) { v.push(p); }
            }
        }
    }
    walk(dir, ext, &mut v);
    v.sort();
    v
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}

// ---------------------------------------------------------------- model

#[derive(Clone)]
struct Principle {
    name: String,
    statement: String,
    action: String,
    rationale: String,
    priority: String,
    path: PathBuf,
    domain: String,
    component: String,
}
impl Principle {
    fn load(path: &Path, domain: &str, component: &str) -> Self {
        let (fm, body) = parse_frontmatter(&read(path));
        let mut p = Principle {
            name: path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
            statement: String::new(), action: String::new(), rationale: String::new(),
            priority: fm.get("priority").cloned().unwrap_or_default().trim().to_string(),
            path: path.to_path_buf(), domain: domain.into(), component: component.into(),
        };
        for line in body.lines() {
            let s = line.trim();
            if s.starts_with("**") && s.ends_with("**") && s.len() > 4 && p.statement.is_empty() {
                p.statement = s.trim_matches('*').trim().to_string();
            } else if s.starts_with('\u{2192}') && p.action.is_empty() {
                p.action = s.trim_start_matches('\u{2192}').trim().to_string();
            } else if !s.is_empty() && !s.starts_with('#') && !s.starts_with("Stated by")
                && !s.starts_with('-') && !s.starts_with("**") && p.rationale.is_empty() {
                p.rationale = s.to_string();
            }
        }
        p
    }
    fn body(&self) -> String {
        [self.statement.clone(), self.rationale.clone(), self.action.clone()]
            .into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
    }
    fn json(&self) -> Value {
        json!({"name": self.name, "statement": self.statement, "action": self.action,
               "rationale": self.rationale, "priority": self.priority,
               "path": self.path.display().to_string()})
    }
}

#[derive(Clone)]
struct Knowledge {
    kind: String, url: String, title: String, summary: String, path: PathBuf,
}
impl Knowledge {
    fn load(path: &Path) -> Self {
        let (fm, body) = parse_frontmatter(&read(path));
        let mut title = String::new();
        for line in body.lines() {
            if let Some(rest) = line.strip_prefix("# ") { title = rest.trim().to_string(); break; }
        }
        if title.is_empty() { title = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(); }
        let summary = first_paragraph(&body.replace(&format!("# {}", title), ""));
        Self {
            kind: fm.get("kind").cloned().unwrap_or_default(),
            url: fm.get("url").cloned().unwrap_or_default(),
            title, summary, path: path.to_path_buf(),
        }
    }
    fn json(&self) -> Value {
        json!({"title": self.title, "kind": self.kind, "url": self.url,
               "summary": self.summary, "path": self.path.display().to_string()})
    }
}

#[derive(Clone)]
struct Component {
    name: String, domain: String, path: PathBuf, note: PathBuf,
    principles: Vec<Principle>, standards: Vec<Knowledge>, practitioner: Vec<Knowledge>,
    bend: String, support: String,
    resolves_to: Vec<(String, String)>,
}
impl Component {
    fn load(path: &Path, domain: &str) -> Self {
        let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let note = path.join(format!("{}.md", name));
        let principles = sorted_files(&path.join("Principles"), "md")
            .iter().map(|p| Principle::load(p, domain, &name)).collect();
        let standards = sorted_files(&path.join("Knowledge/Standards"), "md")
            .iter().map(|p| Knowledge::load(p)).collect();
        let practitioner = sorted_files(&path.join("Knowledge/Practitioner"), "md")
            .iter().map(|p| Knowledge::load(p)).collect();
        let mut bend = String::new();
        let mut support = String::new();
        let mut resolves_to: Vec<(String, String)> = Vec::new();
        if note.exists() {
            let (_, body) = parse_frontmatter(&read(&note));
            for line in section(&body, "Where this bends").lines() {
                let s = line.trim();
                if s.starts_with('\u{2192}') {
                    resolves_to = link_labels(s).iter()
                        .map(|(label, url)| (label.clone(),
                            path.join(url.split('#').next().unwrap_or(url)).display().to_string()))
                        .collect();
                    continue;
                }
                if !s.is_empty() {
                    bend.push_str(&format!("{} ", s));
                }
            }
            bend = bend.trim().to_string();
            support = section(&body, "Support");
        }
        Self { name, domain: domain.into(), path: path.to_path_buf(), note,
               principles, standards, practitioner, bend, support, resolves_to }
    }
    fn json(&self, full: bool) -> Value {
        let mut m = Map::new();
        m.insert("domain".into(), json!(self.domain));
        m.insert("component".into(), json!(self.name));
        m.insert("path".into(), json!(self.path.display().to_string()));
        m.insert("counts".into(), json!({"principles": self.principles.len(),
            "standards": self.standards.len(), "practitioner": self.practitioner.len()}));
        if full {
            m.insert("bend".into(), json!({"situation": self.bend,
                "resolves_to": self.resolves_to.iter()
                    .map(|(l, p)| json!({"label": l, "path": p})).collect::<Vec<_>>() }));
            m.insert("support".into(), json!(self.support));
            m.insert("principles".into(), json!(self.principles.iter().map(|p| p.json()).collect::<Vec<_>>()));
            m.insert("standards".into(), json!(self.standards.iter().map(|k| k.json()).collect::<Vec<_>>()));
            m.insert("practitioner".into(), json!(self.practitioner.iter().map(|k| k.json()).collect::<Vec<_>>()));
        }
        Value::Object(m)
    }
}

fn link_labels(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'[' {
            if let Some(close) = text[i..].find("](") {
                let label = text[i + 1..i + close].to_string();
                let rest = &text[i + close + 2..];
                if let Some(end) = rest.find(')') {
                    out.push((label, rest[..end].to_string()));
                    i += close + 2 + end + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

struct Skill {
    id: String, title: String, name: String, kind: String, description: String,
    agent_created: bool, path: PathBuf, components: Vec<Component>,
    core: Option<Principle>,
}
impl Skill {
    fn load(path: &Path) -> Self {
        let (fm, body) = parse_frontmatter(&read(&path.join("SKILL.md")));
        let id = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let title = body.lines().find_map(|l| l.strip_prefix("# "))
            .map(|s| s.trim().to_string()).unwrap_or_else(|| id.clone());
        let corep = path.join("Default.md");
        let core = if corep.exists() { Some(Principle::load(&corep, &id, "")) } else { None };
        Self {
            name: fm.get("name").cloned().unwrap_or_else(|| id.clone()),
            kind: fm.get("lucid").cloned().unwrap_or_default(),
            description: fm.get("description").cloned().unwrap_or_default(),
            agent_created: fm.get("agent_created").map(|v| v == "true").unwrap_or(false),
            title, id, path: path.to_path_buf(), components: Vec::new(), core,
        }
    }
    fn load_components(&mut self) {
        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = fs::read_dir(&self.path) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    let n = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    if p.join(format!("{}.md", n)).exists() { dirs.push(p); }
                }
            }
        }
        dirs.sort();
        self.components = dirs.iter().map(|p| Component::load(p, &self.id.clone())).collect();
    }
    fn component(&self, name: &str) -> Option<&Component> {
        let k = normalise(name);
        self.components.iter().find(|c| normalise(&c.name) == k)
    }
    fn principle_count(&self) -> usize { self.components.iter().map(|c| c.principles.len()).sum() }
    fn knowledge_count(&self) -> usize {
        self.components.iter().map(|c| c.standards.len() + c.practitioner.len()).sum()
    }
}

struct Repo {
    root: PathBuf,
    domains: BTreeMap<String, Skill>,
    router: Option<String>,
    router_path: Option<PathBuf>,
}
impl Repo {
    fn load(root: &Path) -> R<Self> {
        if !root.exists() {
            return Err(LucidError::new("no_root",
                format!("skills root not found: {}", root.display())));
        }
        let mut domains = BTreeMap::new();
        let mut router = None;
        let mut router_path = None;
        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = fs::read_dir(root) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() && p.join("SKILL.md").exists() { dirs.push(p); }
            }
        }
        dirs.sort();
        for p in dirs {
            let s = Skill::load(&p);
            if s.kind == "domain" {
                let id = s.id.clone();
                domains.insert(id, s);
            } else if s.kind == "router" {
                router = Some(s.id.clone());
                router_path = Some(s.path.clone());
            }
        }
        if domains.is_empty() {
            return Err(LucidError::new("empty", format!("no lucid domain skills under {}", root.display())));
        }
        Ok(Self { root: root.to_path_buf(), domains, router, router_path })
    }
    fn domain(&self, name: &str) -> R<&Skill> {
        let k = normalise(name);
        for d in self.domains.values() {
            if normalise(&d.id) == k || normalise(&d.title) == k { return Ok(d); }
        }
        Err(LucidError::new("unknown_domain", format!("no domain named '{}'", name)))
    }
    fn resolve(&mut self, target: &str) -> R<(String, String)> {
        if let Some((dn, cn)) = target.split_once('/') {
            let did = self.domain(dn)?.id.clone();
            self.domains.get_mut(&did).unwrap().load_components();
            let d = &self.domains[&did];
            return match d.component(cn) {
                Some(c) => Ok((did, c.name.clone())),
                None => Err(LucidError::new("unknown_component",
                    format!("no component '{}' in {}", cn, did))),
            };
        }
        let mut hits: Vec<(String, String)> = Vec::new();
        for d in self.domains.values_mut() {
            d.load_components();
            if let Some(c) = d.component(target) { hits.push((d.id.clone(), c.name.clone())); }
        }
        match hits.len() {
            0 => Err(LucidError::new("unknown_component",
                format!("no component named '{}'", target))),
            1 => Ok(hits.pop().unwrap()),
            _ => Err(LucidError::new("ambiguous",
                format!("'{}' exists in {}; qualify it as domain/component", target,
                    hits.iter().map(|h| h.0.clone()).collect::<Vec<_>>().join(", ")))),
        }
    }
}

// ---------------------------------------------------------------- terms

const STOPWORDS: &[&str] = &[
    "a","an","the","is","are","was","were","be","been","being","it","its","this","that",
    "these","those","i","we","you","he","she","they","them","my","our","your","their",
    "do","does","did","can","could","should","would","will","shall","may","might","must",
    "not","no","yes","how","what","when","where","which","who","why","there","here","make",
    "made","need","want","use","using","get","got","have","has","had","about","into","over",
    "under","up","down","out","just","also","more","one","two","three","four","five","six",
    "seven","eight","nine","ten","both","each","every","any","all","some","such","very",
    "thing","things","on","at","for","with","from","by","as","in","to","of","and","or",
];

fn hint_terms(q: &str) -> Vec<String> {
    let hints: &[(&str, &[&str])] = &[
        ("charged twice", &["idempotent", "idempotency", "duplicate"]),
        ("double charge", &["idempotent", "idempotency", "duplicate"]),
        ("charged my customer twice", &["idempotent", "idempotency", "duplicate"]),
        ("cramped", &["spacing", "density", "proximity"]),
        ("page jumps", &["layout", "shift", "media"]),
        ("images jump", &["layout", "shift", "media"]),
        ("flaky", &["flaky", "intermittent", "test"]),
        ("keeps failing", &["flaky", "intermittent", "resilience"]),
        ("login", &["authentication", "session"]),
        ("sign in", &["authentication", "session"]),
        ("permission", &["authorization", "access", "ownership"]),
        ("another user", &["authorization", "ownership"]),
        ("slow", &["performance", "latency", "query"]),
        ("n+1", &["query", "plans", "index"]),
        ("load faster", &["performance", "latency", "rendering"]),
        ("losing data", &["durability", "backup", "transaction"]),
        ("secret leaked", &["secrets", "privacy", "security"]),
        ("modal", &["dialog", "popover", "presentation"]),
        ("dashboard", &["performance", "data display", "rendering"]),
        ("features nobody uses", &["outcomes", "product", "roadmap"]),
        ("nobody uses", &["outcomes", "product"]),
    ];
    let mut out = Vec::new();
    for (phrase, adds) in hints {
        if q.contains(phrase) { out.extend(adds.iter().map(|s| s.to_string())); }
    }
    out
}

fn alnum_words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in s.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() { cur.push(ch); }
        else if !cur.is_empty() { out.push(std::mem::take(&mut cur)); }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

fn expand_terms(query: &str, hints: bool) -> Vec<String> {
    let q = query.to_lowercase().replace("n+1", "n plus one");
    let mut terms: Vec<String> = alnum_words(&q).into_iter()
        .filter(|t| t.len() > 1 && !STOPWORDS.contains(&t.as_str())).collect();
    if terms.is_empty() { terms = alnum_words(&q); }
    if terms.is_empty() && !q.is_empty() { terms = vec![q.clone()]; }
    if q.contains("n plus one") { terms.push("n plus one".into()); }
    if hints { terms.extend(hint_terms(&q)); }
    let mut seen = HashSet::new();
    terms.retain(|t| seen.insert(t.clone()));
    terms
}

fn stem(w: &str) -> String {
    let mut w = w.to_lowercase();
    for suf in ["ing", "ied", "ies", "ed", "es", "s"] {
        if w.len() >= suf.len() + 3 && w.ends_with(suf) {
            w.truncate(w.len() - suf.len());
            break;
        }
    }
    if w.len() > 4 && w.ends_with('e') { w.pop(); }
    w
}

fn stem_text(s: &str) -> String {
    normalise(s).split_whitespace().map(stem).collect::<Vec<_>>().join(" ")
}

fn term_hit(hay: &str, term: &str) -> bool {
    if term.contains(' ') {
        format!(" {} ", hay).contains(&format!(" {} ", stem_text(term)))
    } else {
        hay.split_whitespace().any(|w| w == stem(term))
    }
}

fn sentences(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in body.chars() {
        if ch == '\n' {
            if !cur.trim().is_empty() { out.push(std::mem::take(&mut cur)); }
            continue;
        }
        cur.push(ch);
        if matches!(ch, '.' | '!' | '?') {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.trim().is_empty() { out.push(cur); }
    out
}

#[derive(Clone)]
struct Cand {
    kind: String, domain: String, component: String, title: String,
    snippet: String, path: String, url: String, trust: i64, priority: String,
    body: String, bend: String,
}

fn rerank(mut rows: Vec<Cand>, query: &str, limit: usize, hints: bool, boost_bend: bool) -> Vec<Cand> {
    let terms = expand_terms(query, hints);
    let bodies: Vec<String> = rows.iter().map(|r| r.body.clone()).collect();
    let n = bodies.len().max(1) as f64;
    let mut weights: HashMap<String, f64> = HashMap::new();
    let stemmed: Vec<String> = bodies.iter().map(|b| stem_text(b)).collect();
    for t in &terms {
        let df = stemmed.iter().filter(|h| term_hit(h, t)).count() as f64;
        weights.insert(t.clone(), (1.0 + (n - df + 0.5) / (df + 0.5)).ln());
    }
    let total: f64 = weights.values().sum::<f64>().max(1.0);
    let qphrase = query.to_lowercase();
    let mut scored: Vec<(f64, Cand)> = rows.drain(..).map(|r| {
        let mut best = 0.0f64;
        for sent in sentences(&r.body) {
            let hay = stem_text(&sent);
            let got: f64 = weights.iter().filter(|(t, _)| term_hit(&hay, t)).map(|(_, w)| *w).sum();
            best = best.max(got / total);
        }
        if boost_bend && !r.bend.is_empty() {
            let hay = stem_text(&r.bend);
            let got: f64 = weights.iter().filter(|(t, _)| term_hit(&hay, t)).map(|(_, w)| *w).sum();
            best = best.max(got / total * 1.35);
        }
        let th = stem_text(&r.title);
        let got: f64 = weights.iter().filter(|(t, _)| term_hit(&th, t)).map(|(_, w)| *w).sum();
        best = best.max(got / total);
        if qphrase.len() > 3 && r.body.to_lowercase().contains(&qphrase) { best += 0.25; }
        (best, r)
    }).collect();
    scored.retain(|(s, _)| *s > 0.0);
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| a.1.title.cmp(&b.1.title)));
    scored.truncate(limit);
    scored.into_iter().map(|(_, r)| r).collect()
}

fn cand_json(r: &Cand, query: &str) -> Value {
    let snip = if r.snippet.len() > 180 { r.snippet[..180].to_string() } else { r.snippet.clone() };
    let _ = query;
    json!({"kind": r.kind, "domain": r.domain, "component": r.component, "title": r.title,
           "snippet": snip, "path": r.path, "url": r.url, "trust": r.trust,
           "priority": r.priority})
}

// ---------------------------------------------------------------- candidates

fn scan_candidates(repo: &mut Repo, domain: Option<&str>, component: Option<&str>, kind: Option<&str>) -> Vec<Cand> {
    let mut rows = Vec::new();
    for d in repo.domains.values_mut() {
        if let Some(want) = domain {
            if normalise(&d.id) != normalise(want) { continue; }
        }
        d.load_components();
        if let Some(core) = &d.core {
            if component.is_none() && (kind.is_none() || kind == Some("principle")) {
                rows.push(Cand {
                    kind: "principle".into(), domain: d.id.clone(), component: String::new(),
                    title: core.name.clone(), snippet: core.statement.clone(),
                    path: core.path.display().to_string(), url: String::new(), trust: 3,
                    priority: core.priority.clone(), body: core.body(), bend: String::new(),
                });
            }
        }
        for c in &d.components {
            if let Some(want) = component {
                if normalise(&c.name) != normalise(want) { continue; }
            }
            if kind.is_none() || kind == Some("component") {
                rows.push(Cand {
                    kind: "component".into(), domain: c.domain.clone(), component: c.name.clone(),
                    title: c.name.clone(),
                    snippet: c.bend.chars().take(180).collect(),
                    path: c.note.display().to_string(), url: String::new(), trust: 3,
                    priority: String::new(), body: c.bend.clone(), bend: c.bend.clone(),
                });
            }
            if kind.is_none() || kind == Some("principle") {
                for p in &c.principles {
                    rows.push(Cand {
                        kind: "principle".into(), domain: p.domain.clone(), component: p.component.clone(),
                        title: p.name.clone(), snippet: p.statement.clone(),
                        path: p.path.display().to_string(), url: String::new(), trust: 3,
                        priority: p.priority.clone(), body: p.body(), bend: c.bend.clone(),
                    });
                }
            }
            for k in c.standards.iter().chain(c.practitioner.iter()) {
                let kk = if k.kind.is_empty() { "knowledge".to_string() } else { k.kind.clone() };
                if let Some(wk) = kind { if wk != kk { continue; } }
                rows.push(Cand {
                    kind: kk.clone(), domain: c.domain.clone(), component: c.name.clone(),
                    title: k.title.clone(), snippet: k.summary.clone(),
                    path: k.path.display().to_string(), url: k.url.clone(),
                    trust: trust_of(&kk), priority: String::new(),
                    body: k.summary.clone(), bend: c.bend.clone(),
                });
            }
        }
    }
    rows
}

// ---------------------------------------------------------------- sqlite

const SCHEMA: &str = "
DROP TABLE IF EXISTS docs_fts;
DROP TABLE IF EXISTS triggers_fts;
DROP TABLE IF EXISTS docs;
DROP TABLE IF EXISTS triggers;
DROP TABLE IF EXISTS sources;
DROP TABLE IF EXISTS edges;
DROP TABLE IF EXISTS meta;
CREATE TABLE docs(
  id TEXT PRIMARY KEY, domain TEXT, component TEXT, kind TEXT,
  trust INTEGER DEFAULT 1, title TEXT, body TEXT, path TEXT, url TEXT,
  priority TEXT DEFAULT '', hash TEXT DEFAULT ''
);
CREATE VIRTUAL TABLE docs_fts USING fts5(
  title, body,
  id UNINDEXED, domain UNINDEXED, component UNINDEXED, kind UNINDEXED, trust UNINDEXED, priority UNINDEXED,
  content='docs', content_rowid='rowid', tokenize='porter unicode61'
);
CREATE TABLE triggers(
  id TEXT PRIMARY KEY, domain TEXT, component TEXT, kind TEXT,
  title TEXT, body TEXT, bend TEXT, path TEXT, hash TEXT DEFAULT ''
);
CREATE VIRTUAL TABLE triggers_fts USING fts5(
  title, body, bend,
  id UNINDEXED, domain UNINDEXED, component UNINDEXED, kind UNINDEXED,
  content='triggers', content_rowid='rowid', tokenize='porter unicode61'
);
CREATE TABLE sources(
  url TEXT PRIMARY KEY, title TEXT, kind TEXT, domains TEXT, uses INTEGER
);
CREATE TABLE edges(from_id TEXT, to_id TEXT, kind TEXT);
CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);
";

fn load_symptoms(repo: &Repo) -> (HashMap<(String, String), Vec<String>>, Option<PathBuf>) {
    for base in [repo.root.parent().map(|p| p.to_path_buf()), Some(repo.root.clone())] {
        let Some(base) = base else { continue };
        let path = base.join("retrieval/symptoms.tsv");
        if !path.exists() { continue; }
        let mut out: HashMap<(String, String), Vec<String>> = HashMap::new();
        for line in read(&path).lines() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') { continue; }
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() < 3 { continue; }
            let text = parts[2..].join("\t").trim().to_string();
            if !text.is_empty() {
                out.entry((parts[0].trim().into(), parts[1].trim().into())).or_default().push(text);
            }
        }
        return (out, Some(path));
    }
    (HashMap::new(), None)
}

fn db_ready(db: &Path) -> bool {
    if !db.exists() { return false; }
    let Ok(con) = Connection::open(db) else { return false };
    con.query_row("SELECT count(*) FROM docs", [], |r| r.get::<_, i64>(0))
        .map(|n| n > 0).unwrap_or(false)
}

fn owned_dirs(repo: &Repo) -> std::collections::HashSet<String> {
    let mut set: std::collections::HashSet<String> = repo.domains.keys().cloned().collect();
    if let Some(r) = &repo.router { set.insert(r.clone()); }
    if repo.root.join("lucid-updater").is_dir() { set.insert("lucid-updater".to_string()); }
    set
}

fn corpus_fingerprint(root: &Path, only: Option<&std::collections::HashSet<String>>) -> String {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let pth = e.path();
                if pth.is_dir() { walk(&pth, base, out); }
                else if pth.extension().map(|x| x == "md").unwrap_or(false) {
                    out.push(pth.strip_prefix(base).map(|x| x.display().to_string()).unwrap_or_default());
                }
            }
        }
    }
    let mut files = Vec::new();
    match only {
        Some(keep) => {
            for name in keep {
                let dir = root.join(name);
                if dir.is_dir() { walk(&dir, root, &mut files); }
            }
        }
        None => walk(root, root, &mut files),
    }
    files.sort();
    let mut h: u64 = 0xcbf29ce484222325;
    {
        let mut mix = |bytes: &[u8]| { for b in bytes { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); } };
        for f in &files {
            mix(f.as_bytes()); mix(&[0]);
            if let Ok(data) = fs::read(root.join(f)) { mix(&data); }
            mix(&[0]);
        }
    }
    format!("{:016x}", h)
}

fn db_fresh(db: &Path, root: &Path, only: Option<&std::collections::HashSet<String>>) -> bool {
    if !db_ready(db) { return false; }
    let Ok(con) = Connection::open(db) else { return false };
    let stored: Option<String> = con.query_row("SELECT value FROM meta WHERE key='fingerprint'", [], |r| r.get(0)).ok();
    match stored { Some(v) => v == corpus_fingerprint(root, only), None => false }
}


fn doc_row_hash(parts: &[&str]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for part in parts {
        for b in part.as_bytes() { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); }
        h ^= 0; h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", h)
}

#[allow(clippy::type_complexity)]
fn try_incremental(
    repo: &Repo, db: &Path,
    docs: &[(String, String, String, String, i64, String, String, String, String, String)],
    triggers: &[(String, String, String, String, String, String, String, String)],
    sources: &BTreeMap<String, (String, String, std::collections::BTreeSet<String>, i64)>,
    edges: &[(String, String, String)],
    symptoms: &HashMap<(String, String), Vec<String>>,
    symptom_path: &Option<PathBuf>,
) -> R<Option<serde_json::Map<String, Value>>> {
    if !db.exists() { return Ok(None); }
    let mut con = Connection::open(db).map_err(|e| LucidError::new("db", e.to_string()))?;
    for tbl in ["docs", "triggers"] {
        let mut st = con.prepare(&format!("PRAGMA table_info({tbl})"))
            .map_err(|e| LucidError::new("db", e.to_string()))?;
        let rows = st.query_map([], |r| r.get::<_, String>(1))
            .map_err(|e| LucidError::new("db", e.to_string()))?;
        let cols: Vec<String> = rows.flatten().collect();
        if !cols.iter().any(|c| c == "hash") { return Ok(None); }
    }
    type DocTuple = (String, String, String, String, i64, String, String, String, String, String);
    let doc_hash = |r: &DocTuple| doc_row_hash(&[&r.0, &r.1, &r.2, &r.3, &r.4.to_string(), &r.5, &r.6, &r.7, &r.8, &r.9]);
    type TrgTuple = (String, String, String, String, String, String, String, String);
    let trg_hash = |r: &TrgTuple| doc_row_hash(&[&r.0, &r.1, &r.2, &r.3, &r.4, &r.5, &r.6, &r.7]);
    let new_docs: std::collections::HashMap<String, String> =
        docs.iter().map(|r| (r.0.clone(), doc_hash(r))).collect();
    let new_trgs: std::collections::HashMap<String, String> =
        triggers.iter().map(|r| (r.0.clone(), trg_hash(r))).collect();
    let mut old_docs: std::collections::HashMap<String, (i64, String, String, String)> = Default::default();
    {
        let mut st = con.prepare("SELECT id, rowid, title, body, hash FROM docs")
            .map_err(|e| LucidError::new("db", e.to_string()))?;
        let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?,
            r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?)))
            .map_err(|e| LucidError::new("db", e.to_string()))?;
        for row in rows.flatten() { old_docs.insert(row.0, (row.1, row.2, row.3, row.4)); }
    }
    let mut old_trgs: std::collections::HashMap<String, (i64, String, String, String, String)> = Default::default();
    {
        let mut st = con.prepare("SELECT id, rowid, title, body, bend, hash FROM triggers")
            .map_err(|e| LucidError::new("db", e.to_string()))?;
        let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?,
            r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?, r.get::<_, String>(5)?)))
            .map_err(|e| LucidError::new("db", e.to_string()))?;
        for row in rows.flatten() { old_trgs.insert(row.0, (row.1, row.2, row.3, row.4, row.5)); }
    }
    let tx = con.transaction().map_err(|e| LucidError::new("db", e.to_string()))?;
    tx.execute_batch(
        "CREATE TRIGGER IF NOT EXISTS docs_ai AFTER INSERT ON docs BEGIN INSERT INTO docs_fts(rowid,title,body) VALUES(NEW.rowid,NEW.title,NEW.body); END; \
         CREATE TRIGGER IF NOT EXISTS docs_ad AFTER DELETE ON docs BEGIN INSERT INTO docs_fts(docs_fts,rowid,title,body) VALUES('delete',OLD.rowid,OLD.title,OLD.body); END; \
         CREATE TRIGGER IF NOT EXISTS docs_au AFTER UPDATE ON docs BEGIN INSERT INTO docs_fts(docs_fts,rowid,title,body) VALUES('delete',OLD.rowid,OLD.title,OLD.body); INSERT INTO docs_fts(rowid,title,body) VALUES(NEW.rowid,NEW.title,NEW.body); END; \
         CREATE TRIGGER IF NOT EXISTS triggers_ai AFTER INSERT ON triggers BEGIN INSERT INTO triggers_fts(rowid,title,body,bend) VALUES(NEW.rowid,NEW.title,NEW.body,NEW.bend); END; \
         CREATE TRIGGER IF NOT EXISTS triggers_ad AFTER DELETE ON triggers BEGIN INSERT INTO triggers_fts(triggers_fts,rowid,title,body,bend) VALUES('delete',OLD.rowid,OLD.title,OLD.body,OLD.bend); END; \
         CREATE TRIGGER IF NOT EXISTS triggers_au AFTER UPDATE ON triggers BEGIN INSERT INTO triggers_fts(triggers_fts,rowid,title,body,bend) VALUES('delete',OLD.rowid,OLD.title,OLD.body,OLD.bend); INSERT INTO triggers_fts(rowid,title,body,bend) VALUES(NEW.rowid,NEW.title,NEW.body,NEW.bend); END;")
        .map_err(|e| LucidError::new("db", e.to_string()))?;
    for (id, (rowid, title, body, oh)) in &old_docs {
        match new_docs.get(id) {
            None => {
                tx.execute("DELETE FROM docs WHERE id=?1", params![id]).map_err(|e| LucidError::new("db", e.to_string()))?;
            }
            Some(nh) if nh != oh => {
                tx.execute("DELETE FROM docs WHERE id=?1", params![id]).map_err(|e| LucidError::new("db", e.to_string()))?;
            }
            _ => {}
        }
    }
    for r in docs {
        let unchanged = old_docs.get(&r.0).map(|o| o.3 == new_docs[&r.0]).unwrap_or(false);
        if unchanged { continue; }
        let h = doc_hash(r);
        tx.execute("INSERT INTO docs VALUES(?,?,?,?,?,?,?,?,?,?,?)", params![
            r.0, r.1, r.2, r.3, r.4, r.5, r.6, r.7, r.8, r.9, h])
            .map_err(|e| LucidError::new("db", e.to_string()))?;
        let rowid = tx.last_insert_rowid();
    }
    for (id, (rowid, title, body, bend, oh)) in &old_trgs {
        match new_trgs.get(id) {
            None => {
                tx.execute("DELETE FROM triggers WHERE id=?1", params![id]).map_err(|e| LucidError::new("db", e.to_string()))?;
            }
            Some(nh) if nh != oh => {
                tx.execute("DELETE FROM triggers WHERE id=?1", params![id]).map_err(|e| LucidError::new("db", e.to_string()))?;
            }
            _ => {}
        }
    }
    for r in triggers {
        let unchanged = old_trgs.get(&r.0).map(|o| o.4 == new_trgs[&r.0]).unwrap_or(false);
        if unchanged { continue; }
        let h = trg_hash(r);
        tx.execute("INSERT INTO triggers VALUES(?,?,?,?,?,?,?,?,?)", params![
            r.0, r.1, r.2, r.3, r.4, r.5, r.6, r.7, h])
            .map_err(|e| LucidError::new("db", e.to_string()))?;
        let rowid = tx.last_insert_rowid();
    }
    tx.execute("DELETE FROM sources", []).map_err(|e| LucidError::new("db", e.to_string()))?;
    tx.execute("DELETE FROM edges", []).map_err(|e| LucidError::new("db", e.to_string()))?;
    for (u, (title, kind, doms, uses)) in sources {
        tx.execute("INSERT INTO sources VALUES(?,?,?,?,?)", params![
            u, title, kind, doms.iter().cloned().collect::<Vec<_>>().join(","), uses])
            .map_err(|e| LucidError::new("db", e.to_string()))?;
    }
    for e in edges {
        tx.execute("INSERT INTO edges VALUES(?,?,?)", params![e.0, e.1, e.2])
            .map_err(|e| LucidError::new("db", e.to_string()))?;
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    let meta: Vec<(String, String)> = vec![
        ("version".into(), VERSION.into()),
        ("built_at".into(), format!("{}", now)),
        ("domains".into(), repo.domains.len().to_string()),
        ("docs".into(), docs.len().to_string()),
        ("triggers".into(), triggers.len().to_string()),
        ("sources".into(), sources.len().to_string()),
        ("edges".into(), edges.len().to_string()),
        ("symptoms".into(), symptoms.values().map(|v| v.len()).sum::<usize>().to_string()),
        ("symptom_file".into(), symptom_path.as_ref().map(|x| x.display().to_string()).unwrap_or_default()),
        ("fingerprint".into(), corpus_fingerprint(&repo.root, Some(&owned_dirs(repo)))),
    ];
    tx.execute("DELETE FROM meta", []).map_err(|e| LucidError::new("db", e.to_string()))?;
    for (k, v) in &meta {
        tx.execute("INSERT INTO meta VALUES(?,?)", params![k, v]).map_err(|e| LucidError::new("db", e.to_string()))?;
    }
    let dc: i64 = tx.query_row("SELECT count(*) FROM docs", [], |r| r.get(0))
        .map_err(|e| LucidError::new("db", e.to_string()))?;
    let tc: i64 = tx.query_row("SELECT count(*) FROM triggers", [], |r| r.get(0))
        .map_err(|e| LucidError::new("db", e.to_string()))?;
    tx.execute("INSERT INTO docs_fts(docs_fts) VALUES('integrity-check')", [])
        .map_err(|e| LucidError::new("db", e.to_string()))?;
    tx.execute("INSERT INTO triggers_fts(triggers_fts) VALUES('integrity-check')", [])
        .map_err(|e| LucidError::new("db", e.to_string()))?;
    if dc != docs.len() as i64 || tc != triggers.len() as i64 {
        return Err(LucidError::new("db", format!(
            "incremental count mismatch docs={dc}/{} triggers={tc}/{}", docs.len(), triggers.len())));
    }
    tx.commit().map_err(|e| LucidError::new("db", e.to_string()))?;
    let mut m = Map::new();
    m.insert("db".into(), json!(db.display().to_string()));
    m.insert("incremental".into(), json!(true));
    for (k, v) in meta { m.insert(k, json!(v)); }
    Ok(Some(m))
}

fn build_index(repo: &mut Repo, db: &Path) -> R<serde_json::Map<String, Value>> {
    if let Some(parent) = db.parent() { let _ = fs::create_dir_all(parent); }
    let (symptoms, symptom_path) = load_symptoms(repo);
    // std-only fallback body for symptoms when the map misses keys by case
    let mut docs: Vec<(String, String, String, String, i64, String, String, String, String, String)> = Vec::new();
    let mut triggers: Vec<(String, String, String, String, String, String, String, String)> = Vec::new();
    let mut edges: Vec<(String, String, String)> = Vec::new();
    let mut sources: BTreeMap<String, (String, String, std::collections::BTreeSet<String>, i64)> = BTreeMap::new();

    let domain_ids: Vec<String> = repo.domains.keys().cloned().collect();
    for did in &domain_ids {
        let d = repo.domains.get_mut(did).unwrap();
        d.load_components();
        let names = d.components.iter().map(|c| c.name.clone()).collect::<Vec<_>>().join(", ");
        docs.push((format!("domain:{}", did), did.clone(), String::new(), "domain".into(), 3,
            d.title.clone(), format!("{} {}", d.description, names),
            d.path.join("SKILL.md").display().to_string(), String::new(), String::new()));
        triggers.push((format!("trigger:domain:{}", did), did.clone(), String::new(), "domain".into(),
            d.title.clone(),
            format!("{} {}", d.description.split("Not for:").next().unwrap_or(""), names),
            String::new(), d.path.join("SKILL.md").display().to_string()));
        if let Some(core) = &d.core {
            let pid = format!("principle:{}/Default", did);
            docs.push((pid.clone(), did.clone(), String::new(), "principle".into(), 3,
                core.name.clone(), core.body(), core.path.display().to_string(),
                String::new(), core.priority.clone()));
            edges.push((pid, format!("domain:{}", did), "core_of".into()));
        }
        for c in d.components.clone() {
            let extra = symptoms.get(&(did.clone(), c.name.clone())).cloned().unwrap_or_default();
            let body = [
                c.bend.clone(),
                extra.join(" "),
                c.principles.iter().map(|p| p.statement.clone()).collect::<Vec<_>>().join(" "),
                c.principles.iter().map(|p| p.action.clone()).collect::<Vec<_>>().join(" "),
                c.standards.iter().chain(c.practitioner.iter()).map(|k| k.title.clone()).collect::<Vec<_>>().join(" "),
            ].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
            docs.push((format!("component:{}/{}", did, c.name), did.clone(), c.name.clone(),
                "component".into(), 3, c.name.clone(), body.clone(),
                c.note.display().to_string(), String::new(), String::new()));
            let tbody = std::iter::once(c.bend.clone()).chain(extra.iter().cloned())
                .chain(c.principles.iter().map(|p| format!("{} {}", p.statement, p.action)))
                .filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
            triggers.push((format!("trigger:{}/{}", did, c.name), did.clone(), c.name.clone(),
                "component".into(), c.name.clone(), tbody,
                extra.first().cloned().unwrap_or_else(|| c.bend.clone()),
                c.note.display().to_string()));
            for p in &c.principles {
                let pid = format!("principle:{}/{}/{}", did, c.name, p.name);
                docs.push((pid.clone(), did.clone(), c.name.clone(), "principle".into(), 3,
                    p.name.clone(), p.body(), p.path.display().to_string(),
                    String::new(), p.priority.clone()));
                edges.push((pid, format!("component:{}/{}", did, c.name), "stated_by".into()));
            }
            for k in c.standards.iter().chain(c.practitioner.iter()) {
                let kind = if k.kind.is_empty() { "knowledge".to_string() } else { k.kind.clone() };
                let kid = format!("knowledge:{}/{}/{}", did, c.name, k.title);
                docs.push((kid.clone(), did.clone(), c.name.clone(), kind.clone(),
                    trust_of(&kind), k.title.clone(), k.summary.clone(),
                    k.path.display().to_string(), k.url.clone(), String::new()));
                edges.push((format!("component:{}/{}", did, c.name), kid, "cites".into()));
                if !k.url.is_empty() {
                    let e = sources.entry(k.url.clone())
                        .or_insert_with(|| (k.title.clone(), kind.clone(), Default::default(), 0));
                    e.2.insert(did.clone());
                    e.3 += 1;
                }
            }
        }
    }
    if let Ok(Some(m)) = try_incremental(repo, db, &docs, &triggers, &sources, &edges, &symptoms, &symptom_path) {
        return Ok(m);
    }
    let _ = fs::remove_file(db);
    let mut con = Connection::open(db).map_err(|e| LucidError::new("db", e.to_string()))?;
    con.execute_batch(SCHEMA).map_err(|e| LucidError::new("db", e.to_string()))?;
    let tx = con.transaction().map_err(|e| LucidError::new("db", e.to_string()))?;
    for r in &docs {
        let h = doc_row_hash(&[&r.0, &r.1, &r.2, &r.3, &r.4.to_string(), &r.5, &r.6, &r.7, &r.8, &r.9]);
        tx.execute("INSERT INTO docs VALUES(?,?,?,?,?,?,?,?,?,?,?)", params![
            r.0, r.1, r.2, r.3, r.4, r.5, r.6, r.7, r.8, r.9, h])
            .map_err(|e| LucidError::new("db", e.to_string()))?;
    }
    for r in &triggers {
        let h = doc_row_hash(&[&r.0, &r.1, &r.2, &r.3, &r.4, &r.5, &r.6, &r.7]);
        tx.execute("INSERT INTO triggers VALUES(?,?,?,?,?,?,?,?,?)", params![
            r.0, r.1, r.2, r.3, r.4, r.5, r.6, r.7, h])
            .map_err(|e| LucidError::new("db", e.to_string()))?;
    }
    tx.execute("INSERT INTO docs_fts(docs_fts) VALUES('rebuild')", []).map_err(|e| LucidError::new("db", e.to_string()))?;
    tx.execute("INSERT INTO triggers_fts(triggers_fts) VALUES('rebuild')", []).map_err(|e| LucidError::new("db", e.to_string()))?;
    for (u, (title, kind, doms, uses)) in &sources {
        tx.execute("INSERT INTO sources VALUES(?,?,?,?,?)", params![
            u, title, kind, doms.iter().cloned().collect::<Vec<_>>().join(","), uses])
            .map_err(|e| LucidError::new("db", e.to_string()))?;
    }
    for e in &edges {
        tx.execute("INSERT INTO edges VALUES(?,?,?)", params![e.0, e.1, e.2])
            .map_err(|e| LucidError::new("db", e.to_string()))?;
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    let meta: Vec<(String, String)> = vec![
        ("version".into(), VERSION.into()),
        ("built_at".into(), format!("{}", now)),
        ("domains".into(), repo.domains.len().to_string()),
        ("docs".into(), docs.len().to_string()),
        ("triggers".into(), triggers.len().to_string()),
        ("sources".into(), sources.len().to_string()),
        ("edges".into(), edges.len().to_string()),
        ("symptoms".into(), symptoms.values().map(|v| v.len()).sum::<usize>().to_string()),
        ("symptom_file".into(), symptom_path.map(|p| p.display().to_string()).unwrap_or_default()),
        ("fingerprint".into(), corpus_fingerprint(&repo.root, Some(&owned_dirs(repo)))),
    ];
    for (k, v) in &meta {
        tx.execute("INSERT INTO meta VALUES(?,?)", params![k, v]).map_err(|e| LucidError::new("db", e.to_string()))?;
    }
    tx.commit().map_err(|e| LucidError::new("db", e.to_string()))?;
    let mut m = Map::new();
    m.insert("db".into(), json!(db.display().to_string()));
    for (k, v) in meta { m.insert(k, json!(v)); }
    Ok(m)
}

fn fts_match(query: &str, hints: bool) -> String {
    expand_terms(query, hints).iter()
        .map(|t| if t.contains(' ') { format!("\"{}\"", t) } else { format!("{}*", t) })
        .collect::<Vec<_>>().join(" OR ")
}

fn search_db(con: &Connection, query: &str, limit: usize, domain: Option<&str>,
             component: Option<&str>, kind: Option<&str>, min_trust: Option<i64>) -> (Vec<Cand>, usize) {
    let mut where_clause: Vec<String> = vec!["docs_fts MATCH ?".into()];
    let mut sql_params: Vec<Value> = vec![Value::String(fts_match(query, false))];
    if let Some(d) = domain { where_clause.push("d.domain = ?".into()); sql_params.push(json!(d)); }
    if let Some(c) = component { where_clause.push("d.component = ?".into()); sql_params.push(json!(c)); }
    if let Some(k) = kind { where_clause.push("d.kind = ?".into()); sql_params.push(json!(k)); }
    if let Some(t) = min_trust { where_clause.push("d.trust >= ?".into()); sql_params.push(json!(t)); }
    if kind.is_none() { where_clause.push("d.kind != 'domain'".into()); }
    let has_prio = con.prepare("PRAGMA table_info(docs)").and_then(|mut st| {
        let rows = st.query_map([], |r| r.get::<_, String>(1))?;
        Ok(rows.flatten().any(|n| n == "priority"))
    }).unwrap_or(false);
    let prio = if has_prio { "d.priority" } else { "''" };
    let sql = format!(
        "SELECT d.kind, d.domain, d.component, d.title, d.path, d.url, d.trust, {} AS priority, d.body \
         FROM docs_fts JOIN docs d ON d.rowid = docs_fts.rowid WHERE {} ORDER BY rank LIMIT ?",
        prio, where_clause.join(" AND "));
    // bm25 rank column alias needs the expression; simpler: order by bm25 directly
    let sql = sql.replace("ORDER BY rank", "ORDER BY bm25(docs_fts, 5.0, 1.0) - (d.trust * 0.75)");
    let mut all_params: Vec<Value> = sql_params.clone();
    all_params.push(json!((limit * 8).max(60)));
    let to_rusqlite = |vals: &Vec<Value>| -> Vec<rusqlite::types::Value> {
        vals.iter().map(|v| match v {
            Value::String(s) => rusqlite::types::Value::Text(s.clone()),
            Value::Number(n) => rusqlite::types::Value::Integer(n.as_i64().unwrap_or(0)),
            _ => rusqlite::types::Value::Null,
        }).collect()
    };
    let rp = to_rusqlite(&all_params);
    let refs: Vec<&dyn rusqlite::ToSql> = rp.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
    let mut rows: Vec<Cand> = Vec::new();
    if let Ok(mut st) = con.prepare(&sql) {
        if let Ok(mapped) = st.query_map(refs.as_slice(), |r| {
            Ok(Cand {
                kind: r.get(0)?, domain: r.get(1)?, component: r.get(2)?, title: r.get(3)?,
                snippet: String::new(), path: r.get(4)?, url: r.get(5)?, trust: r.get(6)?,
                priority: r.get(7)?, body: r.get(8)?, bend: String::new(),
            })
        }) {
            for row in mapped.flatten() {
                let mut c = row;
                c.snippet = c.body.chars().take(180).collect();
                rows.push(c);
            }
        }
    }
    let count_sql = format!(
        "SELECT count(*) FROM docs_fts JOIN docs d ON d.rowid = docs_fts.rowid WHERE {}",
        where_clause.join(" AND "));
    let base_rp = to_rusqlite(&sql_params);
    let base_refs: Vec<&dyn rusqlite::ToSql> = base_rp.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
    let total = con.query_row(&count_sql, base_refs.as_slice(), |r| r.get::<_, i64>(0))
        .unwrap_or(rows.len() as i64) as usize;
    (rerank(rows, query, limit, false, false), total)
}

fn symptoms_db(con: &Connection, query: &str, limit: usize, domain: Option<&str>) -> (Vec<Cand>, usize) {
    let mut where_clause = vec!["triggers_fts MATCH ?".to_string(), "t.kind = 'component'".to_string()];
    let mut sql_params: Vec<Value> = vec![Value::String(fts_match(query, true))];
    if let Some(d) = domain { where_clause.push("t.domain = ?".into()); sql_params.push(json!(d)); }
    let sql = format!(
        "SELECT t.domain, t.component, t.title, t.path, t.body, t.bend FROM triggers_fts \
         JOIN triggers t ON t.rowid = triggers_fts.rowid WHERE {} \
         ORDER BY bm25(triggers_fts, 3.0, 1.0) LIMIT ?",
        where_clause.join(" AND "));
    let base_params: Vec<Value> = sql_params.clone();
    sql_params.push(json!((limit * 8).max(60)));
    let rp: Vec<rusqlite::types::Value> = sql_params.iter().map(|v| match v {
        Value::String(s) => rusqlite::types::Value::Text(s.clone()),
        Value::Number(n) => rusqlite::types::Value::Integer(n.as_i64().unwrap_or(0)),
        _ => rusqlite::types::Value::Null,
    }).collect();
    let refs: Vec<&dyn rusqlite::ToSql> = rp.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
    let mut rows: Vec<Cand> = Vec::new();
    if let Ok(mut st) = con.prepare(&sql) {
        if let Ok(mapped) = st.query_map(refs.as_slice(), |r| {
            Ok(Cand {
                kind: "symptom".into(), domain: r.get(0)?, component: r.get(1)?, title: r.get(2)?,
                snippet: String::new(), path: r.get(3)?, url: String::new(), trust: 3,
                priority: String::new(), body: r.get(4)?, bend: r.get(5)?,
            })
        }) {
            for row in mapped.flatten() {
                let mut c = row;
                c.snippet = c.bend.chars().take(180).collect();
                rows.push(c);
            }
        }
    }
    let count_sql = format!(
        "SELECT count(*) FROM triggers_fts JOIN triggers t ON t.rowid = triggers_fts.rowid WHERE {}",
        where_clause.join(" AND "));
    let base_rp: Vec<rusqlite::types::Value> = base_params.iter().map(|v| match v {
        Value::String(s) => rusqlite::types::Value::Text(s.clone()),
        Value::Number(n) => rusqlite::types::Value::Integer(n.as_i64().unwrap_or(0)),
        _ => rusqlite::types::Value::Null,
    }).collect();
    let base_refs: Vec<&dyn rusqlite::ToSql> = base_rp.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
    let total = con.query_row(&count_sql, base_refs.as_slice(), |r| r.get::<_, i64>(0))
        .unwrap_or(rows.len() as i64) as usize;
    (rerank(rows, query, limit, true, true), total)
}

// ---------------------------------------------------------------- commands

fn cmd_domains(repo: &mut Repo) -> Value {
    let mut rows = Vec::new();
    for d in repo.domains.values_mut() {
        d.load_components();
        rows.push(json!({
            "domain": d.id, "title": d.title, "components": d.components.len(),
            "principles": d.principle_count(), "knowledge": d.knowledge_count(),
            "core_priority": d.core.as_ref().map(|c| c.priority.clone()),
            "description": d.description, "path": d.path.display().to_string(),
        }));
    }
    json!({"count": rows.len(), "domains": rows})
}

fn cmd_components(repo: &mut Repo, name: &str) -> R<Value> {
    let did = repo.domain(name)?.id.clone();
    let d = repo.domains.get_mut(&did).unwrap();
    d.load_components();
    let rows: Vec<Value> = d.components.iter().map(|c| json!({
        "component": c.name, "principles": c.principles.len(),
        "standards": c.standards.len(), "practitioner": c.practitioner.len(),
        "path": c.path.display().to_string(),
    })).collect();
    Ok(json!({"domain": did, "count": rows.len(), "components": rows}))
}

const ADVISORY_NOTE: &str = "Component principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it, with a one-sentence reason. The domain core principle (Default.md) governs above them.";

fn cmd_show(repo: &mut Repo, target: &str) -> R<Value> {
    if !target.contains('/') {
        let k = normalise(target);
        let found = repo.domains.values().find(|d| normalise(&d.id) == k || normalise(&d.title) == k);
        if let Some(d) = found {
            let did = d.id.clone();
            let d = repo.domains.get_mut(&did).unwrap();
            d.load_components();
            return Ok(json!({
                "domain": did,
                "core": d.core.as_ref().map(|c| c.json()),
                "components": d.components.iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
                "guidance": ADVISORY_NOTE,
            }));
        }
    }
    let (did, cname) = repo.resolve(target)?;
    let c = repo.domains[&did].components.iter().find(|c| c.name == cname).unwrap().clone();
    let mut v = c.json(true);
    v["guidance"] = json!(ADVISORY_NOTE);
    Ok(v)
}

fn cmd_search(repo: &mut Repo, a: &Args, query: &str) -> Value {
    let db = db_of(a);
    let (rows, total) = if db_ready(&db) {
        let con = Connection::open(&db).unwrap();
        search_db(&con, query, a.limit, a.domain.as_deref(), a.component.as_deref(),
                  a.kind.as_deref(), a.min_trust)
    } else {
        let cands = scan_candidates(repo, a.domain.as_deref(), a.component.as_deref(), a.kind.as_deref());
        let total = cands.len();
        (rerank(cands, query, a.limit, false, false), total)
    };
    json!({"query": query, "count": total, "returned": rows.len(),
           "results": rows.iter().map(|r| cand_json(r, query)).collect::<Vec<_>>()})
}

fn cmd_symptoms(repo: &mut Repo, a: &Args, query: &str) -> Value {
    let db = db_of(a);
    let (rows, total) = if db_ready(&db) {
        let con = Connection::open(&db).unwrap();
        symptoms_db(&con, query, a.limit, a.domain.as_deref())
    } else {
        let mut cands = Vec::new();
        for d in repo.domains.values_mut() {
            if let Some(w) = &a.domain { if normalise(&d.id) != normalise(w) { continue; } }
            d.load_components();
            for c in &d.components {
                let body = std::iter::once(c.bend.clone())
                    .chain(c.principles.iter().map(|p| format!("{} {}", p.statement, p.action)))
                    .collect::<Vec<_>>().join(" ");
                cands.push(Cand {
                    kind: "component".into(), domain: c.domain.clone(), component: c.name.clone(),
                    title: c.name.clone(), snippet: c.bend.chars().take(180).collect(),
                    path: c.note.display().to_string(), url: String::new(), trust: 3,
                    priority: String::new(), body, bend: c.bend.clone(),
                });
            }
        }
        let total = cands.len();
        (rerank(cands, query, a.limit, true, true), total)
    };
    json!({"query": query, "count": total, "returned": rows.len(),
           "results": rows.iter().map(|r| cand_json(r, query)).collect::<Vec<_>>()})
}

fn principle_card(p: &Principle) -> String {
    let mut out = vec![format!("# {}", p.name), String::new(), p.statement.clone()];
    out.push(format!("*{}*", ADVISORY_NOTE)); out.push(String::new());
    if !p.rationale.is_empty() { out.push(String::new()); out.push(p.rationale.clone()); }
    if !p.action.is_empty() { out.push(String::new()); out.push(format!("\u{2192} {}", p.action)); }
    out.push(String::new());
    out.push(format!("`{}/{}`", p.domain, p.component));
    out.push(String::new());
    out.join("\n").trim().to_string()
}

fn knowledge_card(k: &Knowledge) -> String {
    let mut out = vec![format!("# {}", k.title), String::new()];
    if !k.kind.is_empty() { out.push(format!("*{}*", k.kind)); out.push(String::new()); }
    if !k.summary.is_empty() { out.push(k.summary.clone()); out.push(String::new()); }
    if !k.url.is_empty() { out.push(format!("<{}>", k.url)); out.push(String::new()); }
    out.join("\n").trim().to_string()
}

fn component_card(c: &Component, sec: &str) -> String {
    let sec = sec.to_lowercase();
    match sec.as_str() {
        "bend" | "bends" | "where this bends" => {
            let mut body = if c.bend.is_empty() { "No bend recorded.".to_string() } else { c.bend.clone() };
            if !c.resolves_to.is_empty() {
                body += &format!("\n\nResolved by: {}",
                    c.resolves_to.iter().map(|r| r.0.clone()).collect::<Vec<_>>().join(", "));
            }
            format!("# {} \u{2014} where this bends\n\n{}", c.name, body)
        }
        "knowledge" | "sources" => {
            let mut out = vec![format!("# {} \u{2014} knowledge", c.name), String::new()];
            for k in &c.standards {
                out.push(format!("- **{}** (standard) \u{2014} {}", k.title, if k.url.is_empty() { k.path.display().to_string() } else { k.url.clone() }));
            }
            for k in &c.practitioner {
                out.push(format!("- **{}** ({}) \u{2014} {}", k.title, if k.kind.is_empty() { "practitioner".into() } else { k.kind.clone() },
                    if k.url.is_empty() { k.path.display().to_string() } else { k.url.clone() }));
            }
            out.join("\n").trim().to_string()
        }
        "principles" | "principle" => {
            let mut out = vec![format!("# {} \u{2014} principles", c.name), String::new()];
            out.push(format!("*{}*", ADVISORY_NOTE)); out.push(String::new());
            for p in &c.principles {
                out.push(format!("- **{}.)** {}{}", p.name, p.statement,
                    if p.action.is_empty() { String::new() } else { format!(" \u{2192} {}", p.action) })
                    .replace(".)**", ".**"));
            }
            out.join("\n").trim().to_string()
        }
        _ => {
            let mut out = vec![format!("# {} \u{2014} {}", c.name, c.domain), String::new()];
            if !c.bend.is_empty() { out.push(c.bend.clone()); out.push(String::new()); }
            if !c.principles.is_empty() {
                out.push("## Principles".into());
                for p in &c.principles {
                    out.push(format!("- **{}.)** {}{}", p.name, p.statement,
                        if p.action.is_empty() { String::new() } else { format!(" \u{2192} {}", p.action) })
                        .replace(".)**", ".**"));
                }
                out.push(String::new());
            }
            if !c.standards.is_empty() || !c.practitioner.is_empty() {
                out.push("## Knowledge".into());
                for k in c.standards.iter().chain(c.practitioner.iter()) {
                    out.push(format!("- **{}** ({}) \u{2014} {}", k.title,
                        if k.kind.is_empty() { "knowledge".into() } else { k.kind.clone() },
                        if k.url.is_empty() { k.path.display().to_string() } else { k.url.clone() }));
                }
                out.push(String::new());
            }
            if !c.support.is_empty() { out.push("## Support".into()); out.push(c.support.clone()); out.push(String::new()); }
            out.join("\n").trim().to_string()
        }
    }
}

fn cmd_retrieve(repo: &mut Repo, target: &str) -> R<Value> {
    let (path_part, sec) = match target.split_once('#') {
        Some((p, s)) => (p.to_string(), s.to_string()),
        None => (target.to_string(), String::new()),
    };
    let parts: Vec<&str> = path_part.split('/').collect();
    if parts.len() >= 3 {
        let did = repo.domain(parts[0])?.id.clone();
        let d = repo.domains.get_mut(&did).unwrap();
        d.load_components();
        let cname = parts[1];
        let name = parts[2..].join("/");
        if let Some(c) = d.component(cname).cloned() {
            if let Some(p) = c.principles.iter().find(|p| normalise(&p.name) == normalise(&name)) {
                let md = principle_card(p);
                return Ok(json!({"target": target, "section": sec, "markdown": md,
                    "tokens": estimate_tokens(&md), "path": p.path.display().to_string()}));
            }
            for k in c.standards.iter().chain(c.practitioner.iter()) {
                if normalise(&k.title) == normalise(&name) {
                    let md = knowledge_card(k);
                    return Ok(json!({"target": target, "section": sec, "markdown": md,
                        "tokens": estimate_tokens(&md), "path": k.path.display().to_string()}));
                }
            }
            return Err(LucidError::new("unknown_note",
                format!("no principle or knowledge note '{}' in {}/{}", name, did, cname)));
        }
        return Err(LucidError::new("unknown_component",
            format!("no component '{}' in {}", cname, did)));
    }
    let (did, cname) = repo.resolve(&path_part)?;
    let c = repo.domains[&did].components.iter().find(|c| c.name == cname).unwrap().clone();
    let md = component_card(&c, &sec);
    Ok(json!({"target": target, "section": sec, "markdown": md,
              "tokens": estimate_tokens(&md), "path": c.note.display().to_string()}))
}

fn estimate_tokens(s: &str) -> usize { (s.chars().count() / 4).max(1) }

fn route_state_path(a: &Args, session: &str) -> PathBuf {
    let safe: String = session.chars().map(|c| {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }
    }).collect();
    let safe = if safe.is_empty() { "default".to_string() } else { safe };
    let db = db_of(a);
    let dir = db.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    dir.join(format!("route-state-{}.json", safe))
}


fn cmd_brief(repo: &mut Repo, a: &Args, request: &str) -> Value {
    let routed = cmd_route(repo, a, request, 3);
    for r in routed["results"].as_array().cloned().unwrap_or_default() {
        let did = r["domain"].as_str().unwrap_or("").to_string();
        if let Some(d) = repo.domains.get_mut(&did) { d.load_components(); }
    }
    let mut entries: Vec<Value> = Vec::new();
    if let Some(results) = routed["results"].as_array() {
        for (idx, r) in results.iter().enumerate() {
            let did = r["domain"].as_str().unwrap_or("");
            let comp_name = r["component"].as_str().filter(|x| !x.is_empty()).map(|x| x.to_string());
            let mut entry = json!({
                "domain": did,
                "score": r["score"],
                "component": comp_name,
                "core_priority": r["core_priority"],
            });
            if let Some(d) = repo.domains.get(did) {
                if let Some(core) = &d.core {
                    entry["core_priority"] = json!(core.priority.clone());
                    entry["core"] = json!({
                        "priority": core.priority,
                        "statement": core.statement,
                        "action": core.action,
                    });
                }
                if idx < 2 { if let Some(cn) = &comp_name {
                    if let Some(c) = d.components.iter().find(|c| &c.name == cn) {
                        entry["principles"] = json!(c.principles.iter().map(|pr| json!({
                            "name": pr.name, "statement": pr.statement, "action": pr.action,
                        })).collect::<Vec<_>>());
                        entry["bend"] = json!({
                            "situation": c.bend,
                            "resolves_to": c.resolves_to.iter().map(|x| x.0.clone()).collect::<Vec<_>>(),
                        });
                        let know = |v: &Vec<Knowledge>| v.iter().map(|k| json!({
                            "title": k.title, "path": k.path.display().to_string(),
                        })).collect::<Vec<_>>();
                        entry["standards"] = json!(know(&c.standards));
                        entry["practitioner"] = json!(know(&c.practitioner));
                    }
                } }
            }
            entries.push(entry);
        }
    }
    let mut out = json!({
        "request": request,
        "guidance": ADVISORY_NOTE,
        "brief": entries,
    });
    if let Some(sv) = routed.get("session") { out["session"] = sv.clone(); }
    out
}

fn route_scan_out(repo: &mut Repo, terms: &Vec<String>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for d in repo.domains.values_mut() {
        d.load_components();
        let mut score = 0.0f64;
        let mut matched: HashSet<String> = HashSet::new();
        let positive = d.description.split("Not for:").next().unwrap_or("");
        for t in terms.iter() {
            if normalise(&d.id).contains(t) || positive.to_lowercase().contains(t) {
                score += 2.0; matched.insert(t.clone());
            }
            for c in &d.components {
                if normalise(&c.name).contains(t) { score += 3.0; matched.insert(t.clone()); break; }
            }
            for c in &d.components {
                if c.principles.iter().any(|p| normalise(&p.statement).contains(t)) {
                    score += 0.5; matched.insert(t.clone()); break;
                }
            }
        }
        if score == 0.0 { continue; }
        let mut best: Option<String> = None;
        let mut bests = 0usize;
        for c in &d.components {
            let s = terms.iter().filter(|t| normalise(&c.name).contains(t.as_str())).count();
            if s > bests { bests = s; best = Some(c.name.clone()); }
        }
        let mut m: Vec<String> = matched.into_iter().collect();
        m.sort();
        out.push(json!({"domain": d.id, "score": (score * 100.0).round() / 100.0,
                        "matched": m, "component": best}));
    }
    out
}

fn route_db(repo: &Repo, a: &Args, terms: &[String]) -> Option<Vec<Value>> {
    let db = db_of(a);
    let owned = owned_dirs(repo);
    if !db_fresh(&db, &repo.root, Some(&owned)) { return None; }
    let con = Connection::open(&db).ok()?;
    let expr = terms.iter()
        .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
        .collect::<Vec<_>>().join(" OR ");
    if expr.is_empty() { return None; }
    let weight = |kind: &str| match kind {
        "domain" => 3.0, "component" => 2.0, "principle" => 1.0, _ => 0.5,
    };
    let mut scores: std::collections::HashMap<String, f64> = Default::default();
    let mut best_comp: std::collections::HashMap<String, (f64, String)> = Default::default();
    let mut best_prin: std::collections::HashMap<String, (f64, String)> = Default::default();
    {
        let mut stmt = con.prepare(
            "SELECT domain, kind, component, bm25(docs_fts) AS rank FROM docs_fts WHERE docs_fts MATCH ?1 ORDER BY rank LIMIT 400").ok()?;
        let rows = stmt.query_map(params![expr], |r| Ok((
            r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, f64>(3)?))).ok()?;
        for row in rows.flatten() {
            let (domain, kind, component, rank) = row;
            *scores.entry(domain.clone()).or_insert(0.0) += weight(&kind) * (-rank).max(0.0);
            if !component.is_empty() && kind == "component" {
                let e = best_comp.entry(domain.clone()).or_insert((f64::INFINITY, String::new()));
                if rank < e.0 { *e = (rank, component.clone()); }
            } else if !component.is_empty() && kind == "principle" {
                let e = best_prin.entry(domain.clone()).or_insert((f64::INFINITY, String::new()));
                if rank < e.0 { *e = (rank, component.clone()); }
            }
        }
    }
    if scores.is_empty() { return None; }
    let mut matched: std::collections::HashMap<String, Vec<String>> = Default::default();
    for t in terms {
        let q = format!("\"{}\"", t.replace('"', "\"\""));
        if let Ok(mut st) = con.prepare("SELECT DISTINCT domain FROM docs_fts WHERE docs_fts MATCH ?1 LIMIT 200") {
            if let Ok(rows) = st.query_map(params![q], |r| r.get::<_, String>(0)) {
                for dom in rows.flatten() { matched.entry(dom).or_default().push(t.clone()); }
            }
        }
    }
    let mut out: Vec<Value> = Vec::new();
    for (domain, score) in scores {
        let component = best_comp.get(&domain).filter(|e| !e.1.is_empty()).map(|e| e.1.clone())
            .or_else(|| best_prin.get(&domain).filter(|e| !e.1.is_empty()).map(|e| e.1.clone()));
        let mut m = matched.remove(&domain).unwrap_or_default();
        m.sort(); m.dedup();
        out.push(json!({
            "domain": domain,
            "score": (score * 100.0).round() / 100.0,
            "matched": m,
            "component": component,
        }));
    }
    Some(out)
}


fn parse_semver(tag: &str) -> Option<(u64, u64, u64)> {
    let t = tag.trim().strip_prefix('v').unwrap_or(tag.trim());
    let mut it = t.split('.');
    Some((it.next()?.parse().ok()?, it.next()?.parse().ok()?,
          it.next()?.split('-').next()?.parse().ok()?))
}

fn installed_version(root: &Path) -> String {
    if let Some(parent) = root.parent() {
        if let Ok(v) = fs::read_to_string(parent.join(".lucid-version")) {
            let v = v.trim().to_string();
            if !v.is_empty() { return v; }
        }
    }
    VERSION.to_string()
}

fn curl_download(url: &str, dest: &Path) -> R<()> {
    let st = std::process::Command::new("curl").args(["-fsSL", "-o"]).arg(dest).arg(url).status()
        .map_err(|e| LucidError::new("update", format!("could not run curl ({e}); install curl or update manually via install.py (see repo README)")))?;
    if !st.success() {
        return Err(LucidError::new("update", format!("download failed ({st}): {url}")));
    }
    Ok(())
}

fn latest_tag() -> R<String> {
    let url = env::var("LUCID_UPDATE_API_URL").unwrap_or_else(|_| "https://api.github.com/repos/comicsplug-cmd/lucid-skills/releases/latest".to_string());
    let dest = env::temp_dir().join(format!("lucid-latest-{}.json", std::process::id()));
    curl_download(&url, &dest)?;
    let text = fs::read_to_string(&dest).map_err(|e| LucidError::new("io", e.to_string()))?;
    let _ = fs::remove_file(&dest);
    let v: Value = serde_json::from_str(&text)
        .map_err(|e| LucidError::new("update", format!("could not parse latest-release response: {e}")))?;
    v["tag_name"].as_str().map(|x| x.to_string())
        .ok_or_else(|| LucidError::new("update", "latest-release response has no tag_name".into()))
}

fn update_asset() -> R<(&'static str, &'static str)> {
    match (env::consts::OS, env::consts::ARCH) {
        ("linux", "x86_64") => Ok(("lucid-x86_64-linux", "lucid")),
        ("windows", "x86_64") => Ok(("lucid-x86_64-windows.exe", "lucid.exe")),
        (os, arch) => Err(LucidError::new("update",
            format!("no prebuilt binary for {os}/{arch}; build from source (cargo build --release), then run: lucid index"))),
    }
}

fn copy_tree(src: &Path, dst: &Path) -> R<usize> {
    fs::create_dir_all(dst).map_err(|e| LucidError::new("io", e.to_string()))?;
    let mut n = 0usize;
    for e in fs::read_dir(src).map_err(|e| LucidError::new("io", e.to_string()))? {
        let e = e.map_err(|e| LucidError::new("io", e.to_string()))?;
        let (sp, dp) = (e.path(), dst.join(e.file_name()));
        if sp.is_dir() { n += copy_tree(&sp, &dp)?; }
        else { fs::copy(&sp, &dp).map_err(|e| LucidError::new("io", e.to_string()))?; n += 1; }
    }
    Ok(n)
}

fn cmd_update_inner(repo: &mut Repo, a: &Args, installed: &str, latest: &str, work: &Path) -> R<Value> {
    let (asset, _bin_name) = update_asset()?;
    let base = env::var("LUCID_UPDATE_BASE").unwrap_or_else(|_| "https://github.com/comicsplug-cmd/lucid-skills".to_string());
    let archive = work.join("corpus.tar.gz");
    curl_download(&format!("{base}/archive/refs/tags/{latest}.tar.gz"), &archive)?;
    let list_out = std::process::Command::new("tar").args(["-tzf"]).arg(&archive).output()
        .map_err(|e| LucidError::new("update", format!("could not run tar ({e}); update manually via install.py")))?;
    if !list_out.status.success() {
        return Err(LucidError::new("update", "could not read release archive".into()));
    }
    let listing = String::from_utf8_lossy(&list_out.stdout);
    let mut tops: std::collections::BTreeSet<String> = Default::default();
    for line in listing.lines() {
        let l = line.trim();
        if l.is_empty() { continue; }
        if l.starts_with('/') || l.split('/').any(|c| c == "..") {
            return Err(LucidError::new("update", format!("unsafe path in release archive: {l}")));
        }
        tops.insert(l.split('/').next().unwrap_or("").to_string());
    }
    let expected_a = format!("lucid-skills-{}", latest.trim_start_matches('v'));
    let expected_b = format!("lucid-skills-{latest}");
    if tops.len() != 1 || !(tops.contains(&expected_a) || tops.contains(&expected_b)) {
        return Err(LucidError::new("update", format!("archive does not match {latest}: expected top-level '{expected_a}'")));
    }
    let top = tops.iter().next().unwrap().clone();
    let extract_dir = work.join("extract");
    fs::create_dir_all(&extract_dir).map_err(|e| LucidError::new("io", e.to_string()))?;
    let st = std::process::Command::new("tar").args(["-xzf"]).arg(&archive).arg("-C").arg(&extract_dir).status()
        .map_err(|e| LucidError::new("update", format!("tar extraction failed to run ({e})")))?;
    if !st.success() { return Err(LucidError::new("update", "tar extraction failed".into())); }
    let src_root = extract_dir.join(&top);
    let src_skills = src_root.join("skills");
    if !src_skills.is_dir() { return Err(LucidError::new("update", "archive has no skills/ directory".into())); }
    let staged_bin = work.join(asset);
    curl_download(&format!("{base}/releases/download/{latest}/{asset}"), &staged_bin)?;

    let mut replaced: Vec<String> = Vec::new();
    for e in fs::read_dir(&src_skills).map_err(|e| LucidError::new("io", e.to_string()))? {
        let e = e.map_err(|e| LucidError::new("io", e.to_string()))?;
        if !e.path().is_dir() { continue; }
        let name = e.file_name().to_string_lossy().to_string();
        let target = repo.root.join(&name);
        if target.exists() {
            if !target.is_dir() { return Err(LucidError::new("update", format!("not a directory, refusing to replace: {}", target.display()))); }
            fs::remove_dir_all(&target).map_err(|e| LucidError::new("io", e.to_string()))?;
        }
        copy_tree(&e.path(), &target)?;
        replaced.push(name);
    }
    if src_root.join("retrieval").is_dir() {
        if let Some(parent) = repo.root.parent() {
            let rdest = parent.join("retrieval");
            let _ = fs::create_dir_all(&rdest);
            if let Ok(rd) = fs::read_dir(src_root.join("retrieval")) {
                for e in rd.flatten() {
                    if e.path().extension().map(|x| x == "tsv").unwrap_or(false) {
                        let _ = fs::copy(e.path(), rdest.join(e.file_name()));
                    }
                }
            }
        }
    }
    // index: prefer the release's prebuilt DB when its fingerprint matches the new skills
    let dbdest = db_of(a);
    let mut index_status = "rebuilt";
    let prebuilt = work.join("lucid-index.db");
    let mut installed_prebuilt = false;
    if curl_download(&format!("{base}/releases/download/{latest}/lucid-index.db"), &prebuilt).is_ok() {
        let fp_ok = match Connection::open(&prebuilt) {
            Ok(con) => {
                let stored: Option<String> = con.query_row(
                    "SELECT value FROM meta WHERE key='fingerprint'", [], |r| r.get(0)).ok();
                stored.map(|v| v == corpus_fingerprint(&repo.root, Some(&owned_dirs(repo)))).unwrap_or(false)
            }
            Err(_) => false,
        };
        if fp_ok {
            if let Some(parent) = dbdest.parent() { let _ = fs::create_dir_all(parent); }
            installed_prebuilt = fs::copy(&prebuilt, &dbdest).is_ok();
        }
    }
    if installed_prebuilt {
        index_status = "prebuilt";
    } else {
        let mut fresh = Repo::load(&repo.root)?;
        build_index(&mut fresh, &dbdest)?;
    }
    if let Some(parent) = repo.root.parent() {
        let _ = fs::create_dir_all(parent);
        fs::write(parent.join(".lucid-version"), format!("{latest}\n"))
            .map_err(|e| LucidError::new("io", e.to_string()))?;
    }
    // binary last: replace the running executable
    let exe = env::current_exe().map_err(|e| LucidError::new("io", e.to_string()))?;
    #[cfg(windows)]
    {
        let backup = exe.with_extension("old");
        let _ = fs::remove_file(&backup);
        fs::rename(&exe, &backup).map_err(|e| LucidError::new("update", format!("could not move running binary aside: {e}")))?;
        if let Err(e) = fs::copy(&staged_bin, &exe) {
            let _ = fs::rename(&backup, &exe);
            return Err(LucidError::new("update", format!("could not install new binary ({e}); previous binary restored")));
        }
        let _ = fs::remove_file(&backup);
    }
    #[cfg(not(windows))]
    {
        let tmp_dest = exe.with_extension("new");
        fs::copy(&staged_bin, &tmp_dest).map_err(|e| LucidError::new("io", e.to_string()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp_dest, fs::Permissions::from_mode(0o755));
        }
        fs::rename(&tmp_dest, &exe).map_err(|e| LucidError::new("update", format!("could not replace binary: {e}")))?;
    }
    Ok(json!({
        "installed": installed,
        "installed_before": installed,
        "latest": latest,
        "updated": true,
        "skills_replaced": replaced,
        "index": index_status,
        "binary": exe.display().to_string(),
    }))
}

fn cmd_update(repo: &mut Repo, a: &Args) -> R<Value> {
    let installed = installed_version(&repo.root);
    let latest = latest_tag()?;
    let cmp = match (parse_semver(&installed), parse_semver(&latest)) {
        (Some(i), Some(l)) => l.cmp(&i),
        _ => std::cmp::Ordering::Equal,
    };
    if a.check {
        return Ok(json!({"installed": installed, "latest": latest,
                         "update_available": cmp == std::cmp::Ordering::Greater, "checked_only": true}));
    }
    if cmp == std::cmp::Ordering::Less && !a.force {
        return Err(LucidError::new("update",
            format!("installed {installed} is newer than latest {latest}; refusing downgrade (use --force to reinstall anyway)")));
    }
    if cmp == std::cmp::Ordering::Equal && !a.force {
        return Ok(json!({"installed": installed, "latest": latest, "updated": false, "reason": "already up to date"}));
    }
    let work = env::temp_dir().join(format!("lucid-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|e| LucidError::new("io", e.to_string()))?;
    let out = cmd_update_inner(repo, a, &installed, &latest, &work);
    let _ = fs::remove_dir_all(&work);
    out
}


fn cmd_index(repo: &mut Repo, a: &Args) -> R<Value> {
    let db = db_of(a);
    let owned = owned_dirs(repo);
    if !a.force && db_fresh(&db, &repo.root, Some(&owned)) {
        let mut m = Map::new();
        m.insert("db".into(), json!(db.display().to_string()));
        m.insert("skipped".into(), json!(true));
        if let Ok(con) = Connection::open(&db) {
            if let Ok(mut st) = con.prepare("SELECT key, value FROM meta") {
                if let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
                    for kv in rows.flatten() { m.insert(kv.0, json!(kv.1)); }
                }
            }
        }
        return Ok(Value::Object(m));
    }
    build_index(repo, &db).map(Value::Object)
}

fn cmd_route(repo: &mut Repo, a: &Args, request: &str, limit: usize) -> Value {
    let terms = expand_terms(request, true);
    let mut out: Vec<Value> = match route_db(repo, a, &terms) {
        Some(v) => v,
        None => route_scan_out(repo, &terms),
    };
    out.sort_by(|a, b| {
        let sa = a["score"].as_f64().unwrap_or(0.0);
        let sb = b["score"].as_f64().unwrap_or(0.0);
        sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a["domain"].as_str().cmp(&b["domain"].as_str()))
    });
    out.truncate(limit);
    let load: Vec<Value> = out.iter().map(|r| {
        let dom = r["domain"].as_str().unwrap_or("");
        let core_priority = repo.domains.get(dom)
            .and_then(|d| d.core.as_ref().map(|c| c.priority.clone()));
        json!({"domain": dom, "component": r["component"],
               "core_priority": core_priority})
    }).collect();
    let mut result = json!({"request": request, "count": out.len(),
                            "results": out, "load": load, "guidance": ADVISORY_NOTE});
    if let Some(session) = &a.session {
        let ranked: Vec<String> = result["load"].as_array().cloned().unwrap_or_default()
            .iter().filter_map(|r| r["domain"].as_str().map(|s| s.to_string())).collect();
        let top3: Vec<String> = ranked.iter().take(3).cloned().collect();
        let path = route_state_path(a, session);
        let mut previous: Vec<String> = Vec::new();
        let mut trail: Vec<Value> = Vec::new();
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(state) = serde_json::from_str::<Value>(&text) {
                previous = state["current"].as_array().cloned().unwrap_or_default()
                    .iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
                trail = state["trail"].as_array().cloned().unwrap_or_default();
            }
        }
        let first = previous.is_empty();
        let promoted: Vec<String> = top3.iter().filter(|d| !previous.contains(d)).cloned().collect();
        let demoted: Vec<String> = previous.iter().filter(|d| !top3.contains(d)).cloned().collect();
        let primary_changed = previous.first() != top3.first();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs()).unwrap_or(0);
        trail.push(json!({"request": request, "ranked": ranked, "at": now}));
        if trail.len() > 50 { trail.drain(0..trail.len() - 50); }
        let state = json!({"session": session, "current": top3, "updated_at": now, "trail": trail});
        if let Some(parent) = path.parent() { let _ = fs::create_dir_all(parent); }
        let _ = fs::write(&path, serde_json::to_string_pretty(&state).unwrap_or_default());
        result["session"] = json!({
            "id": session, "first": first, "previous": previous,
            "promoted": promoted, "demoted": demoted,
            "primary_changed": primary_changed, "state_path": path.display().to_string(),
        });
    }
    result
}

fn tsv_escape(s: &str) -> String {
    if s.contains('\t') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else { s.to_string() }
}

fn cmd_export(repo: &mut Repo, a: &Args) -> R<Value> {
    let outdir = match &a.out {
        Some(o) => expand(o),
        None => repo.root.parent().map(|p| p.join("tables"))
            .unwrap_or_else(|| PathBuf::from("tables")),
    };
    fs::create_dir_all(&outdir).map_err(|e| LucidError::new("io", e.to_string()))?;
    let mut tables: BTreeMap<String, Vec<Vec<String>>> = BTreeMap::new();
    for name in ["components", "principles", "knowledge", "sources", "edges", "triggers"] {
        tables.insert(name.into(), Vec::new());
    }
    let mut sources: BTreeMap<String, (String, String, std::collections::BTreeSet<String>, i64)> = BTreeMap::new();
    for d in repo.domains.values_mut() {
        d.load_components();
        if let Some(core) = &d.core {
            tables.get_mut("principles").unwrap().push(vec![d.id.clone(), String::new(),
                core.name.clone(), core.statement.clone(), core.action.clone(),
                core.rationale.clone(), core.priority.clone()]);
            tables.get_mut("edges").unwrap().push(vec![
                format!("principle:{}/Default", d.id), format!("domain:{}", d.id), "core_of".into()]);
        }
        for c in &d.components {
            tables.get_mut("components").unwrap().push(vec![d.id.clone(), c.name.clone(),
                c.principles.len().to_string(), c.standards.len().to_string(),
                c.practitioner.len().to_string(), c.bend.clone()]);
            tables.get_mut("triggers").unwrap().push(vec![d.id.clone(), c.name.clone(),
                "component".into(), c.bend.clone()]);
            for p in &c.principles {
                tables.get_mut("principles").unwrap().push(vec![d.id.clone(), c.name.clone(),
                    p.name.clone(), p.statement.clone(), p.action.clone(), p.rationale.clone(),
                    p.priority.clone()]);
                tables.get_mut("edges").unwrap().push(vec![
                    format!("principle:{}/{}/{}", d.id, c.name, p.name),
                    format!("component:{}/{}", d.id, c.name), "stated_by".into()]);
            }
            for k in c.standards.iter().chain(c.practitioner.iter()) {
                let kind = if k.kind.is_empty() { "knowledge".to_string() } else { k.kind.clone() };
                tables.get_mut("knowledge").unwrap().push(vec![d.id.clone(), c.name.clone(),
                    kind.clone(), trust_of(&kind).to_string(), k.title.clone(), k.url.clone(),
                    k.summary.clone()]);
                tables.get_mut("edges").unwrap().push(vec![
                    format!("component:{}/{}", d.id, c.name),
                    format!("knowledge:{}/{}/{}", d.id, c.name, k.title), "cites".into()]);
                if !k.url.is_empty() {
                    let e = sources.entry(k.url.clone())
                        .or_insert_with(|| (k.title.clone(), kind.clone(), Default::default(), 0));
                    e.2.insert(d.id.clone());
                    e.3 += 1;
                }
            }
        }
    }
    for (u, (title, kind, doms, uses)) in sources {
        tables.get_mut("sources").unwrap().push(vec![u, title, kind,
            doms.into_iter().collect::<Vec<_>>().join(","), uses.to_string()]);
    }
    let headers: HashMap<&str, Vec<&str>> = HashMap::from([
        ("components", vec!["domain", "component", "principles", "standards", "practitioner", "bend"]),
        ("principles", vec!["domain", "component", "principle", "statement", "action", "rationale", "priority"]),
        ("knowledge", vec!["domain", "component", "kind", "trust", "title", "url", "summary"]),
        ("sources", vec!["url", "title", "kind", "domains", "uses"]),
        ("edges", vec!["from", "to", "kind"]),
        ("triggers", vec!["domain", "component", "kind", "text"]),
    ]);
    let mut written = Map::new();
    for (name, rows) in &tables {
        let mut text = headers[name.as_str()].join("\t") + "\n";
        for r in rows {
            text.push_str(&r.iter().map(|c| tsv_escape(c)).collect::<Vec<_>>().join("\t"));
            text.push('\n');
        }
        fs::write(outdir.join(format!("{}.tsv", name)), text)
            .map_err(|e| LucidError::new("io", e.to_string()))?;
        written.insert(name.clone(), json!(rows.len()));
    }
    Ok(json!({"out": outdir.display().to_string(), "files": written}))
}

fn cmd_validate(repo: &mut Repo) -> Value {
    let mut problems: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut counts = json!({"domains": repo.domains.len(), "components": 0,
        "principles": 0, "knowledge": 0, "links": 0, "core_principles": 0});
    let mut ncomp = 0usize; let mut nprin = 0usize; let mut nknow = 0usize;
    let mut nlinks = 0usize; let mut ncore = 0usize;

    // The CLI is the router (lucid route, with --session state). A leftover
    // classifier skill from an older install is harmless but deprecated.
    if repo.router_path.is_some() {
        warnings.push("classifier skill present: deprecated, routing is done by `lucid route`".into());
    }

    let mut seen_desc: HashMap<String, String> = HashMap::new();
    let domain_ids: Vec<String> = repo.domains.keys().cloned().collect();
    for did in &domain_ids {
        let d = repo.domains.get(did).unwrap();
        if d.name != d.id { problems.push(format!("{}: frontmatter name does not match folder", did)); }
        if !d.agent_created { problems.push(format!("{}: agent_created is not true", did)); }
        if d.description.chars().count() < 80 { problems.push(format!("{}: description too short", did)); }
        if !d.description.contains("Not for:") {
            warnings.push(format!("{}: description has no 'Not for:' clause", did));
        }
        if let Some(prev) = seen_desc.get(&d.description) {
            problems.push(format!("{}: description duplicates {}", did, prev));
        }
        seen_desc.insert(d.description.clone(), did.clone());

        let dpath = d.path.clone();
        let dmut = repo.domains.get_mut(did).unwrap();
        dmut.load_components();
        if let Some(core) = &dmut.core {
            ncore += 1;
            if let Some(expected) = tier_of(did) {
                if core.priority != expected {
                    problems.push(format!("{}: core priority '{}' != tier tag '{}'", did, core.priority, expected));
                }
            }
            if core.statement.is_empty() || core.action.is_empty() {
                problems.push(format!("{}: core principle lacks statement or action", did));
            }
        } else {
            problems.push(format!("{}: no core principle (Default.md)", did));
        }
        let d = &repo.domains[did];
        if d.components.is_empty() { problems.push(format!("{}: no components", did)); }
        for c in &d.components {
            ncomp += 1;
            nprin += c.principles.len();
            nknow += c.standards.len() + c.practitioner.len();
            if !c.note.exists() {
                problems.push(format!("{}/{}: no component note", c.domain, c.name));
            }
            for p in &c.principles {
                if !p.priority.is_empty() {
                    problems.push(format!("{}/{}/{}: priority tag belongs only on the domain core principle",
                        c.domain, c.name, p.name));
                }
            }
            if c.principles.is_empty() {
                warnings.push(format!("{}/{}: no principles", c.domain, c.name));
            }
            if c.standards.is_empty() {
                warnings.push(format!("{}/{}: no standards", c.domain, c.name));
            }
        }
        let canon_domain = fs::canonicalize(&dpath).unwrap_or_else(|_| dpath.clone());
        for md in all_files(&dpath, "md") {
            for (_, url) in link_labels(&read(&md)) {
                if url.starts_with("http") || url.starts_with("mailto") || url.starts_with('#') { continue; }
                nlinks += 1;
                let target = md.parent().map(|p| p.join(url.split('#').next().unwrap_or("")))
                    .unwrap_or_default();
                match fs::canonicalize(&target) {
                    Err(_) => problems.push(format!("{}: broken link -> {}",
                        md.strip_prefix(&dpath).unwrap_or(&md).display(), url)),
                    Ok(canon) => {
                        if canon != canon_domain && !canon.starts_with(&canon_domain) {
                            problems.push(format!("{}: link leaves the skill -> {}",
                                md.strip_prefix(&dpath).unwrap_or(&md).display(), url));
                        }
                    }
                }
            }
        }
    }
    counts["components"] = json!(ncomp);
    counts["principles"] = json!(nprin);
    counts["knowledge"] = json!(nknow);
    counts["links"] = json!(nlinks);
    counts["core_principles"] = json!(ncore);
    json!({"ok": problems.is_empty(), "counts": counts, "problems": problems,
           "warnings": warnings.clone(), "warnings_count": warnings.len()})
}

fn cmd_doctor(repo: &mut Repo, a: &Args) -> Value {
    let mut tot_c = 0usize; let mut tot_p = 0usize; let mut tot_k = 0usize;
    let mut no_p: Vec<String> = Vec::new();
    let mut no_s: Vec<String> = Vec::new();
    for d in repo.domains.values_mut() {
        d.load_components();
        for c in &d.components {
            tot_c += 1; tot_p += c.principles.len();
            tot_k += c.standards.len() + c.practitioner.len();
            if c.principles.is_empty() { no_p.push(format!("{}/{}", c.domain, c.name)); }
            if c.standards.is_empty() { no_s.push(format!("{}/{}", c.domain, c.name)); }
        }
    }
    let db = db_of(a);
    let ready = db_ready(&db);
    let mut dbinfo = json!({"path": db.display().to_string(), "ready": ready});
    let owned = owned_dirs(repo);
    dbinfo["fresh"] = json!(ready && db_fresh(&db, &repo.root, Some(&owned)));
    if ready {
        if let Ok(con) = Connection::open(&db) {
            let mut meta = Map::new();
            if let Ok(mut st) = con.prepare("SELECT key, value FROM meta") {
                if let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
                    for kv in rows.flatten() { meta.insert(kv.0, json!(kv.1)); }
                }
            }
            dbinfo["meta"] = json!(meta);
        }
    }
    let (symptoms, symptom_path) = load_symptoms(repo);
    let mut covered = 0usize;
    let mut untriggered: Vec<String> = Vec::new();
    for d in repo.domains.values() {
        for c in &d.components {
            if symptoms.contains_key(&(d.id.clone(), c.name.clone())) { covered += 1; }
            else { untriggered.push(format!("{}/{}", d.id, c.name)); }
        }
    }
    json!({
        "version": VERSION,
        "runtime": "rust",
        "root": repo.root.display().to_string(),
        "root_writable": fs::metadata(&repo.root).map(|m| !m.permissions().readonly()).unwrap_or(false),
        "router": repo.router,
        "counts": {"domains": repo.domains.len(), "components": tot_c,
                   "principles": tot_p, "knowledge": tot_k,
                   "core_principles": repo.domains.values().filter(|d| d.core.is_some()).count()},
        "gaps": {"no_principles": no_p.len(), "no_standards": no_s.len(),
                 "components_without_principles": no_p},
        "db": dbinfo,
        "triggers": {"file": symptom_path.map(|p| p.display().to_string()),
                     "components_with_triggers": covered,
                     "components_without_triggers": untriggered.len(),
                     "untriggered": untriggered},
    })
}

// ---------------------------------------------------------------- human

fn human(command: &str, data: &Value) {
    match command {
        "domains" => {
            println!("{:<24} {:>5} {:>5} {:>5}", "domain", "comp", "prin", "know");
            for d in data["domains"].as_array().cloned().unwrap_or_default() {
                println!("{:<24} {:>5} {:>5} {:>5}  {}", d["domain"].as_str().unwrap_or(""),
                    d["components"].as_u64().unwrap_or(0), d["principles"].as_u64().unwrap_or(0),
                    d["knowledge"].as_u64().unwrap_or(0),
                    d["core_priority"].as_str().unwrap_or(""));
            }
            println!("{} domains", data["count"]);
        }
        "components" => {
            println!("{}: {} components", data["domain"].as_str().unwrap_or(""), data["count"]);
            for c in data["components"].as_array().cloned().unwrap_or_default() {
                println!("  {:<32} {} principles  {} standards  {} practitioner",
                    c["component"].as_str().unwrap_or(""), c["principles"], c["standards"], c["practitioner"]);
            }
        }
        "show" => {
            if data.get("core").is_some() {
                let core = &data["core"];
                println!("{} core: {}", data["domain"].as_str().unwrap_or(""),
                    core["priority"].as_str().unwrap_or("none"));
                if !core.is_null() { println!("  {}", core["statement"].as_str().unwrap_or("")); }
                let names: Vec<String> = data["components"].as_array().cloned().unwrap_or_default()
                    .iter().map(|c| c.as_str().unwrap_or("").to_string()).collect();
                println!("  components: {}", names.join(", "));
                println!("  advisory: {}", ADVISORY_NOTE);
            } else {
                let c = &data["counts"];
                println!("{}/{}  ({} principles, {} standards, {} practitioner)",
                    data["domain"].as_str().unwrap_or(""), data["component"].as_str().unwrap_or(""),
                    c["principles"], c["standards"], c["practitioner"]);
                println!("  advisory: {}", ADVISORY_NOTE);
                for p in data["principles"].as_array().cloned().unwrap_or_default() {
                    println!("  - {}: {}", p["name"].as_str().unwrap_or(""), p["statement"].as_str().unwrap_or(""));
                }
                if data["bend"]["situation"].as_str().map(|s| !s.is_empty()).unwrap_or(false) {
                    println!("  bend: {}", data["bend"]["situation"].as_str().unwrap_or(""));
                }
            }
        }
        "search" | "symptoms" => {
            println!("{} matches for '{}', showing {}", data["count"],
                data["query"].as_str().unwrap_or(""), data["returned"]);
            for r in data["results"].as_array().cloned().unwrap_or_default() {
                let comp = r["component"].as_str().unwrap_or("");
                let where_ = if comp.is_empty() { r["domain"].as_str().unwrap_or("").to_string() }
                    else { format!("{}/{}", r["domain"].as_str().unwrap_or(""), comp) };
                println!("  [{}] {} - {}", r["kind"].as_str().unwrap_or(""), where_, r["title"].as_str().unwrap_or(""));
                println!("      {}", r["snippet"].as_str().unwrap_or("").chars().take(120).collect::<String>());
            }
        }
        "retrieve" => {
            println!("{}", data["markdown"].as_str().unwrap_or(""));
            println!("\n({}t, {})", data["tokens"], data["path"].as_str().unwrap_or(""));
        }
        "route" => {
            println!("{} matches for '{}'", data["count"], data["request"].as_str().unwrap_or(""));
            for r in data["results"].as_array().cloned().unwrap_or_default() {
                let comp = r["component"].as_str().and_then(|s| if s.is_empty() { None } else { Some(format!(" -> {}", s)) }).unwrap_or_default();
                let matched: Vec<String> = r["matched"].as_array().cloned().unwrap_or_default()
                    .iter().map(|m| m.as_str().unwrap_or("").into()).collect();
                println!("  {:<24} score {:>4.0}{}   [{}]",
                    r["domain"].as_str().unwrap_or(""), r["score"].as_f64().unwrap_or(0.0), comp, matched.join(", "));
            }
            if let Some(s) = data.get("session") {
                let names = |k: &str| s[k].as_array().map(|a| a.iter()
                    .filter_map(|v| v.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                if s["first"].as_bool().unwrap_or(false) {
                    println!("session {}: first route, load: {}", s["id"].as_str().unwrap_or(""), names("promoted"));
                } else {
                    println!("session {}: promoted [{}] demoted [{}]{}",
                        s["id"].as_str().unwrap_or(""), names("promoted"), names("demoted"),
                        if s["primary_changed"].as_bool().unwrap_or(false) { " (primary changed)" } else { "" });
                }
            }
            println!("advisory: {}", ADVISORY_NOTE);
        }
        "brief" => {
            println!("brief for '{}'", data["request"].as_str().unwrap_or(""));
            for r in data["brief"].as_array().cloned().unwrap_or_default() {
                let comp = r["component"].as_str().and_then(|x| if x.is_empty() { None } else { Some(format!(" -> {}", x)) }).unwrap_or_default();
                println!("{} (core: {}){}  score {}",
                    r["domain"].as_str().unwrap_or(""),
                    r["core"]["priority"].as_str().unwrap_or("none"), comp,
                    r["score"].as_f64().unwrap_or(0.0));
                if !r["core"].is_null() {
                    println!("  core: {} \u{2192} {}", r["core"]["statement"].as_str().unwrap_or(""), r["core"]["action"].as_str().unwrap_or(""));
                }
                for pr in r["principles"].as_array().cloned().unwrap_or_default() {
                    println!("  - {}: {} \u{2192} {}", pr["name"].as_str().unwrap_or(""), pr["statement"].as_str().unwrap_or(""), pr["action"].as_str().unwrap_or(""));
                }
                if !r["bend"]["situation"].as_str().map(|x| x.is_empty()).unwrap_or(true) {
                    println!("  bend: {}", r["bend"]["situation"].as_str().unwrap_or(""));
                }
                let know_names = |k: &str| r[k].as_array().map(|arr| arr.iter().filter_map(|x| x["title"].as_str().map(|t| t.to_string())).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                let (std_names, prac_names) = (know_names("standards"), know_names("practitioner"));
                if !std_names.is_empty() || !prac_names.is_empty() {
                    println!("  knowledge: standards=[{}] practitioner=[{}]", std_names, prac_names);
                }
            }
            if let Some(sv) = data.get("session") {
                let names = |k: &str| sv[k].as_array().map(|arr| arr.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                if sv["first"].as_bool().unwrap_or(false) {
                    println!("session {}: first route, load: {}", sv["id"].as_str().unwrap_or(""), names("promoted"));
                } else {
                    println!("session {}: promoted [{}] demoted [{}]{}",
                        sv["id"].as_str().unwrap_or(""), names("promoted"), names("demoted"),
                        if sv["primary_changed"].as_bool().unwrap_or(false) { " (primary changed)" } else { "" });
                }
            }
            println!("advisory: {}", ADVISORY_NOTE);
        }
        "update" => {
            if data["checked_only"].as_bool().unwrap_or(false) {
                println!("installed {} - latest {} ({})", data["installed"].as_str().unwrap_or(""),
                    data["latest"].as_str().unwrap_or(""),
                    if data["update_available"].as_bool().unwrap_or(false) { "update available" } else { "up to date" });
            } else if data["updated"].as_bool().unwrap_or(false) {
                println!("updated {} -> {}", data["installed_before"].as_str().unwrap_or(""), data["latest"].as_str().unwrap_or(""));
                let names: Vec<String> = data["skills_replaced"].as_array().cloned().unwrap_or_default()
                    .iter().map(|x| x.as_str().unwrap_or("").to_string()).collect();
                println!("skills replaced ({}): {}", names.len(), names.join(", "));
                println!("index: {}", data["index"].as_str().unwrap_or(""));
                println!("binary: {}", data["binary"].as_str().unwrap_or(""));
            } else {
                println!("up to date: {} (latest {})", data["installed"].as_str().unwrap_or(""), data["latest"].as_str().unwrap_or(""));
            }
        }
        "validate" => {
            let c = &data["counts"];
            println!("domains {}  components {}  principles {}  knowledge {}  links {}",
                c["domains"], c["components"], c["principles"], c["knowledge"], c["links"]);
            for p in data["problems"].as_array().cloned().unwrap_or_default() {
                println!("  PROBLEM {}", p.as_str().unwrap_or(""));
            }
            println!("{} problems, {} warnings", data["problems"].as_array().map(|a| a.len()).unwrap_or(0), data["warnings_count"]);
        }
        _ => println!("{}", serde_json::to_string_pretty(data).unwrap_or_default()),
    }
}

// ---------------------------------------------------------------- main

fn run(repo: &mut Repo, a: &Args) -> R<Value> {
    match a.command.as_str() {
        "domains" => Ok(cmd_domains(repo)),
        "components" => cmd_components(repo, a.pos.first().map(|s| s.as_str()).unwrap_or("")),
        "show" => cmd_show(repo, a.pos.first().map(|s| s.as_str()).unwrap_or("")),
        "search" => Ok(cmd_search(repo, a, &a.pos.join(" "))),
        "symptoms" => Ok(cmd_symptoms(repo, a, &a.pos.join(" "))),
        "retrieve" => cmd_retrieve(repo, a.pos.first().map(|s| s.as_str()).unwrap_or("")),
        "route" => Ok(cmd_route(repo, a, &a.pos.join(" "), if a.limit == 20 { 3 } else { a.limit })),
        "brief" => Ok(cmd_brief(repo, a, &a.pos.join(" "))),
        "update" => cmd_update(repo, a),
        "index" => cmd_index(repo, a),
        "export" => cmd_export(repo, a),
        "validate" => Ok(cmd_validate(repo)),
        "doctor" => Ok(cmd_doctor(repo, a)),
        other => Err(LucidError::new("unknown_command", format!("unknown command '{}'", other))),
    }
}

fn main() {
    let a = parse_args();
    let root = root_of(&a);
    match Repo::load(&root) {
        Err(e) => {
            if a.json {
                println!("{}", json!({"ok": false, "error": {"code": e.code, "message": e.message}}));
            } else {
                eprintln!("error: {}", e.message);
            }
            exit(1);
        }
        Ok(mut repo) => match run(&mut repo, &a) {
            Err(e) => {
                if a.json {
                    println!("{}", json!({"ok": false, "error": {"code": e.code, "message": e.message}}));
                } else {
                    eprintln!("error: {}", e.message);
                }
                exit(1);
            }
            Ok(data) => {
                let failed = a.command == "validate" && data["ok"].as_bool() == Some(false);
                if a.json {
                    println!("{}", serde_json::to_string_pretty(
                        &json!({"ok": !failed, "command": a.command, "data": data})).unwrap_or_default());
                } else {
                    human(&a.command, &data);
                }
                exit(if failed { 2 } else { 0 });
            }
        },
    }
}
