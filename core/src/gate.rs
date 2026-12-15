//! Gate v2: fail-closed validation of the Lucid JSONL store (FORMAT.md §6).
//! Mirrors `plan/format/gate.py` check for check.

use crate::compile::{
    check_budgets, compile_guide, compile_laws, compile_skill, kebab, skill_body, validate,
    BUDGET_GUIDE, BUDGET_LAW_LINE, BUDGET_SKILL_BODY,
};
use crate::store::{self, DomainStore, Law};
use crate::token::tok;
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub const KINDS: [&str; 2] = ["standard", "practitioner"];
pub const DATE_MIN: (i32, u32, u32) = (2026, 1, 1);

const IMPERATIVES: [&str; 11] = [
    "use",
    "always",
    "never",
    "avoid",
    "prefer",
    "consider",
    "don't",
    "do not",
    "make sure",
    "remember to",
    "try to",
];
const IMPERATIVES_EXTRA: [&str; 1] = ["ensure that"];

#[derive(Debug, Clone, Default)]
pub struct DomainReport {
    pub domain: String,
    pub components: usize,
    pub laws: usize,
    pub guides: usize,
    pub sources: usize,
    pub skill_body_tok: usize,
    pub max_law_tok: usize,
    pub max_law: String,
    pub max_guide_tok: usize,
    pub max_guide: String,
    pub errors: usize,
    pub warnings: usize,
}

#[derive(Debug, Clone, Default)]
pub struct GateOutcome {
    pub ok: bool,
    pub reports: Vec<DomainReport>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

fn nonempty(s: &str) -> bool {
    !s.trim().is_empty()
}

fn valid_date(v: &str) -> Result<(i32, u32, u32), DateError> {
    let b = v.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return Err(DateError::Format);
    }
    if !b
        .iter()
        .enumerate()
        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return Err(DateError::Format);
    }
    let y: i32 = v[0..4].parse().map_err(|_| DateError::Format)?;
    let m: u32 = v[5..7].parse().map_err(|_| DateError::Format)?;
    let d: u32 = v[8..10].parse().map_err(|_| DateError::Format)?;
    if !(1..=12).contains(&m) || d == 0 {
        return Err(DateError::NotReal);
    }
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        _ => return Err(DateError::NotReal),
    };
    if d > days {
        return Err(DateError::NotReal);
    }
    Ok((y, m, d))
}

/// Parse a `YYYY-MM-DD` date into (year, month, day); None when malformed or not a real date.
pub fn date_tuple(v: &str) -> Option<(i32, u32, u32)> {
    valid_date(v).ok()
}

enum DateError {
    Format,
    NotReal,
}

fn check_date(errs: &mut Vec<String>, where_: &str, value: &str) {
    match valid_date(value) {
        Err(DateError::Format) => errs.push(format!(
            "{}: updated must be YYYY-MM-DD, got '{}'",
            where_, value
        )),
        Err(DateError::NotReal) => errs.push(format!(
            "{}: updated is not a real date: '{}'",
            where_, value
        )),
        Ok((y, m, d)) => {
            if (y, m, d) < DATE_MIN {
                errs.push(format!(
                    "{}: updated {} predates the corpus (stale?)",
                    where_, value
                ));
            }
        }
    }
}

fn slug_ok(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    s.split('-').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

/// Python `IMPERATIVE_RE.match(text)` — starts with an imperative tip.
pub fn reads_as_imperative(text: &str) -> bool {
    let lower = text.to_lowercase();
    let check = |p: &str| -> bool {
        if let Some(rest) = lower.strip_prefix(p) {
            match rest.chars().next() {
                None => true,
                Some(c) => !(c.is_alphanumeric() || c == '_'),
            }
        } else {
            false
        }
    };
    IMPERATIVES.iter().any(|p| check(p)) || IMPERATIVES_EXTRA.iter().any(|p| check(p))
}

/// Gate one domain directory. Returns (errors, warnings, report).
pub fn gate_domain(
    store_root: &Path,
    domain: &str,
) -> (Vec<String>, Vec<String>, Option<DomainReport>) {
    let mut errs: Vec<String> = Vec::new();
    let mut warns: Vec<String> = Vec::new();
    let d = store_root.join(domain);
    let mut missing = false;
    for n in [
        "meta.json",
        "components.jsonl",
        "laws.jsonl",
        "guides.jsonl",
        "sources.jsonl",
    ] {
        if !d.join(n).is_file() {
            errs.push(format!("{}: missing {}", domain, n));
            missing = true;
        }
    }
    if missing {
        return (errs, warns, None);
    }
    let ds: DomainStore = match store::load_domain(&d) {
        Ok(ds) => ds,
        Err(e) => {
            return (
                vec![format!(
                    "{}: store does not parse: {}",
                    domain,
                    e.join("; ")
                )],
                warns,
                None,
            );
        }
    };
    let meta = &ds.meta;
    let components = &ds.components;
    let laws = &ds.laws;
    let guides = &ds.guides;
    let sources = &ds.sources;

    // ---- meta / SKILL contract
    if !nonempty(&meta.name) {
        errs.push(format!("{}: meta.name missing or empty", domain));
    }
    if !nonempty(&meta.description) {
        errs.push(format!("{}: meta.description missing or empty", domain));
    }
    if !nonempty(&meta.preamble) {
        errs.push(format!("{}: meta.preamble missing or empty", domain));
    }
    if !nonempty(&meta.updated) {
        errs.push(format!("{}: meta.updated missing or empty", domain));
    }
    if meta.name != domain {
        errs.push(format!(
            "{}: meta.name '{}' does not match directory",
            domain, meta.name
        ));
    }
    for marker in [
        "MANDATORY",
        "Trigger immediately for:",
        "DO NOT trigger for:",
    ] {
        if !meta.description.contains(marker) {
            errs.push(format!("{}: description missing '{}'", domain, marker));
        }
    }
    check_date(&mut errs, &format!("{}: meta", domain), &meta.updated);

    // ---- compiler-level validation + token budgets
    let (c_errs, c_warns, _guide_ids) = validate(components, laws, guides, sources);
    let mut all_c_errs = c_errs;
    all_c_errs.extend(check_budgets(meta, components, laws, guides, sources));
    errs.extend(all_c_errs.iter().map(|e| format!("{}: {}", domain, e)));
    warns.extend(c_warns.iter().map(|w| format!("{}: {}", domain, w)));

    // ---- components
    let mut comp_ids: Vec<String> = Vec::new();
    for c in components {
        let cid = &c.id;
        if !nonempty(cid) {
            errs.push(format!("{}: component without id", domain));
            continue;
        }
        if comp_ids.contains(cid) {
            errs.push(format!("{}: duplicate component {}", domain, cid));
        }
        comp_ids.push(cid.clone());
        if c.laws.is_empty() {
            errs.push(format!("{}/{}: laws list missing", domain, cid));
            continue;
        }
        if !(3..=8).contains(&c.laws.len()) {
            errs.push(format!(
                "{}/{}: {} laws (must be 3-8)",
                domain,
                cid,
                c.laws.len()
            ));
        }
        let uniq: HashSet<&String> = c.laws.iter().collect();
        if uniq.len() != c.laws.len() {
            errs.push(format!(
                "{}/{}: duplicate law names in component",
                domain, cid
            ));
        }
    }

    // ---- sources
    let mut src_ids: Vec<String> = Vec::new();
    for s in sources {
        if !nonempty(&s.id) {
            errs.push(format!("{}: source without id", domain));
            continue;
        }
        let sid = s.id.clone();
        if src_ids.contains(&sid) {
            errs.push(format!("{}: duplicate source id {}", domain, sid));
        }
        src_ids.push(sid.clone());
        if !KINDS.contains(&s.kind.as_str()) {
            errs.push(format!(
                "{}/{}: kind '{}' not in [\"practitioner\", \"standard\"]",
                domain, sid, s.kind
            ));
        }
        if s.level.as_deref() == Some("publisher") || s.kind == "publisher" {
            errs.push(format!("{}/{}: publisher stub (hard failure)", domain, sid));
        }
        if !(nonempty(&s.url) && s.url.starts_with("http")) {
            errs.push(format!("{}/{}: url missing or not http(s)", domain, sid));
        }
        if !nonempty(&s.title) {
            errs.push(format!("{}/{}: title missing", domain, sid));
        }
        if s.quotes.is_empty() {
            errs.push(format!("{}/{}: no locator quotes", domain, sid));
            continue;
        }
        let mut seen: HashSet<&str> = HashSet::new();
        for (i, q) in s.quotes.iter().enumerate() {
            if !(q.len() == 2 && nonempty(&q[0]) && nonempty(&q[1])) {
                errs.push(format!(
                    "{}/{}: quote[{}] must be [text, locator]",
                    domain, sid, i
                ));
                continue;
            }
            if !seen.insert(q[0].as_str()) {
                let preview: String = q[0].chars().take(50).collect();
                errs.push(format!(
                    "{}/{}: duplicate quote text '{}'",
                    domain, sid, preview
                ));
            }
        }
    }

    // ---- laws
    let mut law_by_name: HashMap<String, HashMap<String, &Law>> = HashMap::new();
    let mut seen_law_ids: HashSet<String> = HashSet::new();
    for l in laws {
        let where_ = format!("{}/{}", domain, l.id);
        if !seen_law_ids.insert(l.id.clone()) {
            errs.push(format!("{}: duplicate law id", where_));
        }
        if !comp_ids.contains(&l.component) {
            errs.push(format!(
                "{}: component '{}' not in components.jsonl",
                where_, l.component
            ));
        }
        if !nonempty(&l.name) {
            errs.push(format!("{}: name missing", where_));
            continue;
        }
        if comp_ids.contains(&l.component) {
            let want = format!("{}.{}.{}", domain, kebab(&l.component), kebab(&l.name));
            if l.id != want {
                errs.push(format!("{}: id should be {}", where_, want));
            }
            if law_by_name
                .get(&l.component)
                .map(|m| m.contains_key(&l.name))
                .unwrap_or(false)
            {
                errs.push(format!(
                    "{}: duplicate law name '{}' inside {}",
                    where_, l.name, l.component
                ));
            }
        }
        law_by_name
            .entry(l.component.clone())
            .or_default()
            .insert(l.name.clone(), l);
        if !nonempty(&l.law) {
            errs.push(format!("{}: law missing or empty", where_));
        }
        if !nonempty(&l.why) {
            errs.push(format!("{}: why missing or empty", where_));
        }
        if !nonempty(&l.do_) {
            errs.push(format!("{}: do missing or empty", where_));
        }
        if !nonempty(&l.break_) {
            errs.push(format!("{}: break missing or empty", where_));
        }
        if l.law.chars().count() > 160 {
            errs.push(format!(
                "{}: law is {} chars (> 160)",
                where_,
                l.law.chars().count()
            ));
        }
        if reads_as_imperative(&l.law) {
            errs.push(format!(
                "{}: law reads as an imperative tip, not a declarative invariant",
                where_
            ));
        }
        if l.src.is_empty() {
            errs.push(format!("{}: src missing (law must be grounded)", where_));
        } else {
            for s in &l.src {
                if !src_ids.contains(s) {
                    errs.push(format!("{}: src '{}' does not resolve", where_, s));
                }
            }
        }
        let guide_ids: HashSet<&str> = guides.iter().map(|g| g.id.as_str()).collect();
        if l.guides.is_empty() {
            errs.push(format!(
                "{}: guides missing (law must be served by >= 1 guide)",
                where_
            ));
        } else {
            for gid in &l.guides {
                if !guide_ids.contains(gid.as_str()) {
                    errs.push(format!(
                        "{}: guide '{}' does not exist (planned guides fail the gate)",
                        where_, gid
                    ));
                }
            }
        }
    }

    // component law lists must match law records 1:1
    for c in components {
        let cid = &c.id;
        let empty = HashMap::new();
        let recorded = law_by_name.get(cid).unwrap_or(&empty);
        for n in &c.laws {
            if !recorded.contains_key(n) {
                errs.push(format!(
                    "{}/{}: component lists law '{}' with no record",
                    domain, cid, n
                ));
            }
        }
        let listed: HashSet<&String> = c.laws.iter().collect();
        for n in recorded.keys() {
            if !listed.contains(n) {
                errs.push(format!(
                    "{}/{}: law record '{}' missing from components.jsonl",
                    domain, cid, n
                ));
            }
        }
    }

    // ---- guides
    let mut guide_by_id: HashSet<String> = HashSet::new();
    let law_names: HashSet<&str> = laws.iter().map(|l| l.name.as_str()).collect();
    for g in guides {
        let where_ = format!("{}/{}", domain, g.id);
        if !guide_by_id.insert(g.id.clone()) {
            errs.push(format!("{}: duplicate guide id", where_));
        }
        if !comp_ids.contains(&g.component) {
            errs.push(format!(
                "{}: component '{}' not in components.jsonl",
                where_, g.component
            ));
        } else {
            let prefix = format!("{}/", kebab(&g.component));
            let ok = match g.id.strip_prefix(&prefix) {
                Some(slug) => slug_ok(slug),
                None => false,
            };
            if !ok {
                errs.push(format!(
                    "{}: guide id must be <component-slug>/<slug> ({}/<slug>)",
                    where_,
                    kebab(&g.component)
                ));
            }
        }
        if !nonempty(&g.title) {
            errs.push(format!("{}: title missing or empty", where_));
        }
        if !nonempty(&g.description) {
            errs.push(format!("{}: description missing or empty", where_));
        }
        check_date(&mut errs, &where_, &g.updated);
        if g.principles.is_empty() {
            errs.push(format!(
                "{}: principles missing (guide must cite >= 1 law)",
                where_
            ));
        }
        let uniq: HashSet<&String> = g.principles.iter().collect();
        if uniq.len() != g.principles.len() {
            errs.push(format!("{}: duplicate principle names", where_));
        }
        for p in &g.principles {
            if !law_names.contains(p.as_str()) {
                errs.push(format!(
                    "{}: principle '{}' has no law record in {}",
                    where_, p, domain
                ));
                continue;
            }
            let owned = laws
                .iter()
                .any(|l| l.name == *p && l.guides.iter().any(|gid| gid == &g.id));
            if !owned {
                errs.push(format!(
                    "{}: cites '{}' but that law's guides list does not name this guide",
                    where_, p
                ));
            }
        }
        if !(2..=4).contains(&g.when.len()) || !g.when.iter().all(|x| nonempty(x)) {
            errs.push(format!("{}: when must hold 2-4 non-empty triggers", where_));
        }
        if !(3..=7).contains(&g.do_.len()) || !g.do_.iter().all(|x| nonempty(x)) {
            errs.push(format!("{}: do must hold 3-7 non-empty steps", where_));
        } else {
            for (i, st) in g.do_.iter().enumerate() {
                let words = st.split_whitespace().count();
                if words > 30 {
                    errs.push(format!(
                        "{}: step {} is {} words (> 30)",
                        where_,
                        i + 1,
                        words
                    ));
                }
            }
        }
        if g.code.is_empty() {
            errs.push(format!("{}: no code/artifact block (G2)", where_));
        } else {
            for (i, blk) in g.code.iter().enumerate() {
                let ok = blk.len() == 2 && nonempty(&blk[0]) && nonempty(&blk[1]);
                if !ok {
                    errs.push(format!("{}: code[{}] must be [lang, source]", where_, i));
                }
            }
        }
        if !(3..=8).contains(&g.pitfalls.len()) || !g.pitfalls.iter().all(|x| nonempty(x)) {
            errs.push(format!(
                "{}: pitfalls must hold 3-8 non-empty items",
                where_
            ));
        }
        if !(3..=8).contains(&g.verify.len()) || !g.verify.iter().all(|x| nonempty(x)) {
            errs.push(format!("{}: verify must hold 3-8 non-empty items", where_));
        }
        if g.sources.is_empty() {
            errs.push(format!("{}: sources missing", where_));
        } else {
            for s in &g.sources {
                if !src_ids.contains(s) {
                    errs.push(format!("{}: source '{}' does not resolve", where_, s));
                }
            }
        }
    }

    // ---- coverage
    for cid in &comp_ids {
        if !guides.iter().any(|g| &g.component == cid) {
            errs.push(format!("{}/{}: component has no guide", domain, cid));
        }
    }
    for l in laws {
        let served = l.guides.iter().any(|gid| guide_by_id.contains(gid));
        if !served {
            errs.push(format!(
                "{}/{}: law is not served by any existing guide",
                domain, l.id
            ));
        }
    }

    // ---- payload budgets measured for the report
    let skill = compile_skill(meta, components, guides);
    let body_tok = tok(skill_body(&skill));
    let mut max_law_tok = 0usize;
    let mut max_law = "-".to_string();
    let guide_ids: HashSet<String> = guides.iter().map(|g| g.id.clone()).collect();
    for cid in &comp_ids {
        let cl: Vec<&Law> = laws.iter().filter(|l| &l.component == cid).collect();
        if cl.is_empty() {
            continue;
        }
        let txt = compile_laws(&meta.name, cid, &cl, &guide_ids);
        let trimmed = txt.trim();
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
    for g in guides {
        let t = tok(&compile_guide(&meta.name, g));
        if t > max_guide_tok {
            max_guide_tok = t;
            max_guide = g.id.clone();
        }
    }

    let report = DomainReport {
        domain: domain.to_string(),
        components: comp_ids.len(),
        laws: laws.len(),
        guides: guides.len(),
        sources: sources.len(),
        skill_body_tok: body_tok,
        max_law_tok,
        max_law,
        max_guide_tok,
        max_guide,
        errors: errs.len(),
        warnings: warns.len(),
    };
    (errs, warns, Some(report))
}

/// Gate a store root. `domains`: explicit domain list, or None for every dir with meta.json.
/// Err means no domains were found at all.
pub fn gate_store(store_root: &Path, domains: Option<&[String]>) -> Result<GateOutcome, String> {
    let list: Vec<String> = match domains {
        Some(ds) => ds.to_vec(),
        None => store::list_domains(store_root)?,
    };
    if list.is_empty() {
        return Err(format!(
            "gate: no domains found under {}",
            store_root.display()
        ));
    }
    let mut outcome = GateOutcome::default();
    for d in &list {
        let (errs, warns, report) = gate_domain(store_root, d);
        outcome.errors.extend(errs);
        outcome.warnings.extend(warns);
        if let Some(r) = report {
            outcome.reports.push(r);
        }
    }
    outcome.ok = outcome.errors.is_empty();
    Ok(outcome)
}

/// Human report for `lucid gate` (same shape as gate.py).
pub fn format_gate(outcome: &GateOutcome) -> String {
    let mut out = String::new();
    for w in &outcome.warnings {
        out.push_str(&format!("WARN  {}\n", w));
    }
    for e in &outcome.errors {
        out.push_str(&format!("FAIL  {}\n", e));
    }
    for s in &outcome.reports {
        let status = if s.errors == 0 { "PASS" } else { "FAIL" };
        out.push_str(&format!(
            "{:<8} {}  {} components · {} laws · {} guides · {} sources · skill body {}/{} tok · max law {}/{} tok ({}) · max guide {}/{} tok ({})\n",
            s.domain, status, s.components, s.laws, s.guides, s.sources,
            s.skill_body_tok, BUDGET_SKILL_BODY, s.max_law_tok, BUDGET_LAW_LINE, s.max_law,
            s.max_guide_tok, BUDGET_GUIDE, s.max_guide
        ));
    }
    out.push_str(&format!(
        "gate: {} ({} domain(s), {} error(s), {} warning(s))\n",
        if outcome.ok { "PASS" } else { "FAIL" },
        outcome.reports.len(),
        outcome.errors.len(),
        outcome.warnings.len()
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imperative_detection() {
        assert!(reads_as_imperative("Use a timeout for every call."));
        assert!(reads_as_imperative("Never trust the client."));
        assert!(reads_as_imperative("Don't mix streams."));
        assert!(!reads_as_imperative(
            "Elements that belong together sit closer."
        ));
        assert!(!reads_as_imperative("Users should never see this."));
        assert!(!reads_as_imperative("Useful defaults win."));
    }

    #[test]
    fn date_validation() {
        assert!(valid_date("2026-12-15").is_ok());
        assert!(valid_date("2025-12-15").is_ok());
        assert!(valid_date("2026-02-29").is_err());
        assert!(valid_date("2024-02-29").is_ok());
        assert!(valid_date("2026-13-01").is_err());
        assert!(valid_date("2026-1-01").is_err());
    }

    #[test]
    fn slugs() {
        assert!(slug_ok("group-related-fields"));
        assert!(!slug_ok("Group-Related"));
        assert!(!slug_ok("a--b"));
        assert!(!slug_ok(""));
    }
}
