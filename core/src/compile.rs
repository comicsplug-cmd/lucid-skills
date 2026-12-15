//! Payload compiler (FORMAT.md §3): store -> compact model-facing payloads.
//! Mirrors `plan/format/compile.py` byte for byte.

use crate::store::{Component, Guide, Law, Meta, Source};
use crate::token::tok;
use std::collections::{HashMap, HashSet};

pub const BUDGET_SKILL_BODY: usize = 450;
pub const BUDGET_LAW_LINE: usize = 140;
pub const BUDGET_GUIDE: usize = 1600;
pub const BUDGET_SOURCE_LINE: usize = 120;

/// Kebab-case an id fragment: lowercase, runs of non-alphanumerics -> `-`, trimmed.
pub fn kebab(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in s.to_lowercase().chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.push(ch);
        } else {
            dash = true;
        }
    }
    out
}

pub fn compile_skill(meta: &Meta, components: &[Component], guides: &[Guide]) -> String {
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("name: {}\n", meta.name));
    out.push_str("lucid: domain\n");
    out.push_str("agent_created: true\n");
    out.push_str("description: |\n");
    out.push_str(&format!("  {}\n", meta.description));
    out.push_str("---\n\n");
    out.push_str(&format!(
        "{} | laws per component | guide lookup: lucid guide show {}/<id>\n",
        meta.name, meta.name
    ));
    out.push_str(&format!("RULE: {}\n\n", meta.preamble));
    out.push_str("COMPONENTS\n");
    for c in components {
        out.push_str(&format!("{}: {}\n", c.id, c.laws.join(", ")));
    }
    out.push_str("\nGUIDES\n");
    for g in guides {
        out.push_str(&format!("{} = {}\n", g.id, g.title));
    }
    out.push_str("\nPAYLOADS\n");
    out.push_str(&format!(
        "lucid laws {}/<Component>  ->  law lines (Name | law | why | do | break | guides | src)\n",
        meta.name
    ));
    out.push_str(&format!(
        "lucid guide show {}/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC\n",
        meta.name
    ));
    out.push_str("lucid guide search \"<job>\"  ->  guide ids\n");
    out
}

pub fn compile_laws(
    domain: &str,
    component: &str,
    comp_laws: &[&Law],
    guide_ids: &HashSet<String>,
) -> String {
    let mut referenced: Vec<String> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    for l in comp_laws {
        let mut gs: Vec<String> = Vec::new();
        for gid in &l.guides {
            if guide_ids.contains(gid) {
                gs.push(gid.clone());
            } else {
                gs.push(format!("{}?", gid));
            }
            if !referenced.contains(gid) {
                referenced.push(gid.clone());
            }
        }
        let src = if l.src.is_empty() {
            "-".to_string()
        } else {
            l.src.join(", ")
        };
        let guides = if gs.is_empty() {
            "-".to_string()
        } else {
            gs.join(", ")
        };
        lines.push(format!(
            "{} | law: {} | why: {} | do: {} | break: {} | guides: {} | src: {}",
            l.name, l.law, l.why, l.do_, l.break_, guides, src
        ));
    }
    let refs: Vec<String> = referenced
        .iter()
        .map(|g| {
            if guide_ids.contains(g) {
                g.clone()
            } else {
                format!("{}?", g)
            }
        })
        .collect();
    let header = format!(
        "{}/{} | {} laws | guides: {}",
        domain,
        component,
        comp_laws.len(),
        if refs.is_empty() {
            "-".to_string()
        } else {
            refs.join(", ")
        }
    );
    let mut out = header;
    out.push('\n');
    out.push_str(&lines.join("\n"));
    out.push('\n');
    out
}

pub fn compile_guide(domain: &str, g: &Guide) -> String {
    let mut out = String::new();
    out.push_str(&format!("{}/{} | {}\n", domain, g.id, g.title));
    out.push_str(&format!(
        "principles: {} | updated: {}\n",
        g.principles.join(", "),
        g.updated
    ));
    out.push_str(&format!("WHEN: {}\n", g.when.join("; ")));
    out.push_str("DO:\n");
    for (i, step) in g.do_.iter().enumerate() {
        out.push_str(&format!("{}. {}\n", i + 1, step));
    }
    for blk in &g.code {
        let lang = blk.first().map(|s| s.as_str()).unwrap_or("");
        let code = blk.get(1).map(|s| s.as_str()).unwrap_or("");
        out.push_str(&format!("CODE {}:\n", lang));
        out.push_str(&format!("```{}\n", lang));
        out.push_str(code);
        out.push_str("\n```\n");
    }
    out.push_str("PITFALLS:\n");
    for p in &g.pitfalls {
        out.push_str(&format!("- {}\n", p));
    }
    out.push_str("VERIFY:\n");
    for v in &g.verify {
        out.push_str(&format!("- {}\n", v));
    }
    out.push_str(&format!("SRC: {}\n", g.sources.join(", ")));
    out
}

pub fn compile_source(s: &Source) -> String {
    let mut out = String::new();
    if s.quotes.is_empty() {
        out.push_str(&format!("{} | {} | {} | - | -\n", s.id, s.kind, s.url));
        return out;
    }
    for q in &s.quotes {
        let quote = q
            .first()
            .map(|t| t.trim().trim_matches('"').to_string())
            .unwrap_or_default();
        let loc = q.get(1).map(|s| s.as_str()).unwrap_or("");
        out.push_str(&format!(
            "{} | {} | {} | \"{}\" | {}\n",
            s.id, s.kind, s.url, quote, loc
        ));
    }
    out
}

/// Reference validation (compile.py `validate`): errors, warnings, existing guide ids.
pub fn validate(
    components: &[Component],
    laws: &[Law],
    guides: &[Guide],
    sources: &[Source],
) -> (Vec<String>, Vec<String>, HashSet<String>) {
    let mut errs: Vec<String> = Vec::new();
    let mut warns: Vec<String> = Vec::new();
    let mut law_by_comp: HashMap<&str, HashMap<&str, &Law>> = HashMap::new();
    for l in laws {
        law_by_comp
            .entry(l.component.as_str())
            .or_default()
            .insert(l.name.as_str(), l);
        if l.src.is_empty() {
            warns.push(format!("unsourced law: {} (no src)", l.id));
        }
    }
    let guide_ids: HashSet<String> = guides.iter().map(|g| g.id.clone()).collect();
    let src_ids: HashSet<&str> = sources.iter().map(|s| s.id.as_str()).collect();
    let law_names: HashSet<&str> = laws.iter().map(|l| l.name.as_str()).collect();
    for g in guides {
        for p in &g.principles {
            if !law_names.contains(p.as_str()) {
                errs.push(format!(
                    "guide {}: principle '{}' has no law record in this domain",
                    g.id, p
                ));
            }
        }
        for s in &g.sources {
            if !src_ids.contains(s.as_str()) {
                errs.push(format!("guide {}: source '{}' missing", g.id, s));
            }
        }
    }
    let mut missing_laws = 0usize;
    let mut comps_missing = 0usize;
    for c in components {
        let mut miss = 0usize;
        for name in &c.laws {
            let rec = law_by_comp
                .get(c.id.as_str())
                .and_then(|m| m.get(name.as_str()));
            match rec {
                None => miss += 1,
                Some(rec) => {
                    for gid in &rec.guides {
                        if !guide_ids.contains(gid) {
                            warns.push(format!(
                                "law {}: guide '{}' planned, not written",
                                rec.id, gid
                            ));
                        }
                    }
                }
            }
        }
        if miss > 0 {
            comps_missing += 1;
            missing_laws += miss;
        }
    }
    if missing_laws > 0 {
        warns.push(format!(
            "{} laws across {} components have no record yet (pilot slice)",
            missing_laws, comps_missing
        ));
    }
    (errs, warns, guide_ids)
}

/// Token budgets (FORMAT.md §6): any exceeded budget is an error.
pub fn check_budgets(
    meta: &Meta,
    components: &[Component],
    laws: &[Law],
    guides: &[Guide],
    sources: &[Source],
) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let domain = meta.name.as_str();
    let guide_ids: HashSet<String> = guides.iter().map(|g| g.id.clone()).collect();
    let skill = compile_skill(meta, components, guides);
    let body = skill_body(&skill);
    if tok(body) > BUDGET_SKILL_BODY {
        errs.push(format!(
            "SKILL body {} tok > {}",
            tok(body),
            BUDGET_SKILL_BODY
        ));
    }
    let mut order: Vec<&str> = Vec::new();
    let mut by_comp: HashMap<&str, Vec<&Law>> = HashMap::new();
    for l in laws {
        if !by_comp.contains_key(l.component.as_str()) {
            order.push(l.component.as_str());
        }
        by_comp.entry(l.component.as_str()).or_default().push(l);
    }
    for comp in order {
        let ls = &by_comp[comp];
        let txt = compile_laws(domain, comp, ls, &guide_ids);
        for line in txt.trim().split('\n').skip(1) {
            if tok(line) > BUDGET_LAW_LINE {
                let name = line.split(" | ").next().unwrap_or("");
                errs.push(format!(
                    "law line {:?} {} tok > {}",
                    name,
                    tok(line),
                    BUDGET_LAW_LINE
                ));
            }
        }
    }
    for g in guides {
        let t = tok(&compile_guide(domain, g));
        if t > BUDGET_GUIDE {
            errs.push(format!(
                "guide {}: payload {} tok > {}",
                g.id, t, BUDGET_GUIDE
            ));
        }
    }
    for s in sources {
        for line in compile_source(s).trim().split('\n') {
            if tok(line) > BUDGET_SOURCE_LINE {
                errs.push(format!(
                    "source {}: line {} tok > {}",
                    s.id,
                    tok(line),
                    BUDGET_SOURCE_LINE
                ));
            }
        }
    }
    errs
}

/// SKILL.md body after the closing frontmatter delimiter (compile.py: split("---\n", 2)[2]).
pub fn skill_body(skill: &str) -> &str {
    let mut it = skill.match_indices("---\n");
    let first = it.next();
    let second = it.next();
    match (first, second) {
        (Some((_, a)), Some((b, _))) => {
            let start = b + 4;
            let _ = a;
            &skill[start.min(skill.len())..]
        }
        _ => skill,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kebab_basics() {
        assert_eq!(kebab("Machine-Readable Output"), "machine-readable-output");
        assert_eq!(kebab("  N+1 Queries  "), "n-1-queries");
        assert_eq!(kebab("Enums and Matching"), "enums-and-matching");
    }

    #[test]
    fn skill_body_matches_python_split() {
        let s = "---\nname: x\n---\n\nbody here\n";
        // Python: s.split("---\n", 2) -> ["", "name: x\n", "\nbody here\n"]
        assert_eq!(skill_body(s), "\nbody here\n");
    }
}
