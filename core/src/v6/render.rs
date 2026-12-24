//! Pure text renderers for the binary-pack runtime: `retrieve`, `list`, `index`,
//! `show principle`, domain `SKILL.md`, and the single router/updater skills
//! (SYSTEM.md sections 1.5 and 5).

use super::generated::{Component, Domain, DomainStatus, Guide, Principle};
use crate::error::{Error, Result};
use std::collections::{BTreeMap, BTreeSet};

pub fn find_guide<'a>(
    d: &'a Domain,
    guide_id: &str,
) -> Option<(&'a Component, &'a Principle, &'a Guide)> {
    for c in &d.components {
        for p in &c.principles {
            for g in &p.guides {
                if g.id == guide_id {
                    return Some((c, p, g));
                }
            }
        }
    }
    None
}

fn artifact_kind_label(kind: super::generated::ArtifactKind) -> &'static str {
    use super::generated::ArtifactKind::*;
    match kind {
        Code => "CODE",
        Markup => "MARKUP",
        Config => "CONFIG",
        Formula => "FORMULA",
        Specimen => "SPECIMEN",
        WorkedExample => "WORKED_EXAMPLE",
        Diagram => "DIAGRAM",
        ChecklistSpec => "CHECKLIST_SPEC",
        Unspecified => "UNSPECIFIED",
    }
}

fn push_guide_sections(
    out: &mut String,
    d: &Domain,
    _c: &Component,
    p: &Principle,
    g: &Guide,
    cited_only: bool,
) {
    out.push_str(&format!("LAW: {}\n", p.law));
    out.push_str(&format!("WHY: {}\n", p.why));
    out.push_str(&format!("HOW: {}\n", p.how));
    out.push_str(&format!("SCOPE: {}\n", p.scope));
    out.push_str(&format!("PRECEDENCE: {}\n", d.precedence));
    match &p.deliberate_break {
        Some(br) if p.break_allowed => {
            out.push_str("BREAK: allowed (deliberate, bounded exception only)\n");
            out.push_str(&format!("  condition: {}\n", br.condition));
            out.push_str(&format!("  justification: {}\n", br.justification));
            out.push_str(&format!("  cost_or_risk: {}\n", br.cost_or_risk));
        }
        _ => out.push_str("BREAK: not allowed\n"),
    }

    out.push_str(&format!(
        "\nGUIDE: {} — {} (mode: {})\n",
        g.id,
        g.title,
        if g.variant.is_empty() {
            "core".to_string()
        } else {
            format!("variant {}", g.variant)
        }
    ));
    out.push_str(&format!("WHEN: {}\n", g.when));
    out.push_str(&format!("WHEN NOT: {}\n", g.when_not));
    out.push_str("PREREQUISITES:\n");
    if g.prerequisites.is_empty() {
        out.push_str("  - (none listed beyond domain scope)\n");
    } else {
        for p in &g.prerequisites {
            out.push_str(&format!("  - {p}\n"));
        }
    }

    out.push_str("STEPS:\n");
    for (i, s) in g.steps.iter().enumerate() {
        let cond = if s.condition.trim().is_empty() {
            "always"
        } else {
            s.condition.trim()
        };
        out.push_str(&format!("  {}. [{}] {}\n", i + 1, cond, s.instruction));
        out.push_str(&format!("     expected: {}\n", s.expected));
    }

    out.push_str("ARTIFACTS:\n");
    if g.artifacts.is_empty() {
        out.push_str("  (no artifact records on this draft guide)\n");
    }
    for a in &g.artifacts {
        out.push_str(&format!(
            "  - [{}] {}{}\n",
            artifact_kind_label(a.kind),
            a.label,
            if a.language.is_empty() {
                String::new()
            } else {
                format!(" (language: {})", a.language)
            }
        ));
        if !a.body.trim().is_empty() {
            for line in a.body.lines() {
                out.push_str(&format!("      {line}\n"));
            }
        }
        if !a.path.is_empty() {
            out.push_str(&format!("    path: {}\n", a.path));
        }
    }

    out.push_str("FALLBACKS:\n");
    if g.fallbacks.is_empty() {
        out.push_str("  - (no domain fallback records on this guide)\n");
    }
    for f in &g.fallbacks {
        out.push_str(&format!("  - when {}: {}\n", f.condition, f.strategy));
    }

    out.push_str("PITFALLS:\n");
    for pit in &g.pitfalls {
        out.push_str(&format!("  - {pit}\n"));
    }

    out.push_str("VERIFY:\n");
    for v in &g.verify {
        out.push_str(&format!(
            "  - [{}] pass: {} | limit: {}",
            v.method, v.pass_condition, v.limit
        ));
        if !v.command.trim().is_empty() {
            out.push_str(&format!(" | command: {}", v.command));
        }
        out.push('\n');
    }

    out.push_str("SRC (verbatim quotes and locators from this domain pack only):\n");
    let mut wanted: Vec<String> = g.sources.clone();
    if !cited_only {
        for ev in &p.evidence {
            if !wanted.contains(&ev.source_id) {
                wanted.push(ev.source_id.clone());
            }
        }
    }
    for sid in wanted {
        if let Some(s) = d.source(&sid) {
            out.push_str(&format!(
                "  - [{}] {} | locator: {}\n",
                s.id, s.title, s.locator
            ));
            out.push_str(&format!("    quote: \"{}\"\n", s.quote));
            if !s.url.trim().is_empty() {
                out.push_str(&format!("    url: {}", s.url));
                if !s.retrieved_at.trim().is_empty() {
                    out.push_str(&format!(" (retrieved_at: {})", s.retrieved_at));
                }
                out.push('\n');
            }
            if !s.path.trim().is_empty() {
                out.push_str(&format!("    path: {} (sha256: {})\n", s.path, s.sha256));
            }
        }
    }
}

/// Canonical multi-ID retrieve output (SYSTEM.md 1.5 render order).
/// Reads only from `d` — never resolves guides from other packs.
pub fn render_retrieve(d: &Domain, guide_ids: &[String]) -> Result<String> {
    let mut unique_ids = Vec::new();
    let mut seen = BTreeSet::new();
    for id in guide_ids {
        let id = id.trim();
        if !id.is_empty() && seen.insert(id.to_string()) {
            unique_ids.push(id.to_string());
        }
    }
    if unique_ids.is_empty() {
        return Err(Error::Model("retrieve needs at least one guide ID".into()));
    }
    let missing: Vec<&str> = unique_ids
        .iter()
        .filter(|id| find_guide(d, id).is_none())
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(Error::Model(format!(
            "guide ID(s) {} not found in pack for domain '{}' (never reads other packs)",
            missing.join(", "),
            d.id
        )));
    }

    let mut out = String::new();
    out.push_str(&format!(
        "# {} ({}) — domain pack retrieve\n",
        d.title, d.id
    ));
    for (idx, id) in unique_ids.iter().enumerate() {
        let (c, p, g) = find_guide(d, id).unwrap();
        if idx > 0 {
            out.push_str("\n---\n\n");
        }
        out.push_str(&format!(
            "PRINCIPLE: {} (id: {}, component: {})\n",
            p.name, p.id, c.id
        ));
        push_guide_sections(&mut out, d, c, p, g, false);
    }
    Ok(out)
}

pub fn render_list(d: &Domain, component_filter: Option<&str>) -> Result<String> {
    if let Some(cid) = component_filter {
        if d.component(cid).is_none() {
            return Err(Error::Model(format!(
                "unknown component '{cid}' in domain '{}'",
                d.id
            )));
        }
    }
    let status = match d.status {
        DomainStatus::Active => "active",
        DomainStatus::Draft => "draft",
        _ => "unspecified",
    };
    let mut out = String::new();
    out.push_str(&format!(
        "# {} ({}) [{} | theme: {}]\n",
        d.title, d.id, status, d.theme
    ));
    for c in &d.components {
        if let Some(cid) = component_filter {
            if c.id != cid {
                continue;
            }
        }
        out.push_str(&format!("- {} ({}) — {}\n", c.id, c.title, c.summary));
        for p in &c.principles {
            out.push_str(&format!("  - {} ({}) — {}\n", p.id, p.name, p.law));
            for g in &p.guides {
                out.push_str(&format!(
                    "    - guide {} — {} [{}]\n",
                    g.id,
                    g.title,
                    if g.variant.is_empty() {
                        "core".to_string()
                    } else {
                        format!("variant {}", g.variant)
                    }
                ));
            }
        }
    }
    Ok(out)
}

/// Installed domain index grouped by theme (binary pack metadata only).
pub fn render_index(packs: &[Domain]) -> String {
    let mut by_theme: BTreeMap<String, Vec<&Domain>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for d in packs {
        if !seen.insert(d.id.as_str()) {
            continue;
        }
        by_theme.entry(d.theme.clone()).or_default().push(d);
    }
    let mut out = String::new();
    if by_theme.is_empty() {
        out.push_str("no installed Lucid packs found (pass --root DIR or install domains)\n");
        return out;
    }
    for (theme, mut list) in by_theme {
        list.sort_by(|a, b| a.id.cmp(&b.id));
        out.push_str(&format!("theme: {theme}\n"));
        for d in list {
            let status = if d.status == DomainStatus::Active {
                "active"
            } else {
                "draft"
            };
            let desc = d.description.split(". ").next().unwrap_or(&d.description);
            let excl: Vec<String> = d.exclusions.iter().map(|e| e.topic.clone()).collect();
            out.push_str(&format!(
                "  {} ({}, {}) | components: {}",
                d.id,
                status,
                desc,
                d.components.len()
            ));
            if !excl.is_empty() {
                out.push_str(&format!(" | exclusions: {}", excl.join(", ")));
            }
            out.push('\n');
        }
    }
    out
}

pub fn render_show_principle(d: &Domain, component_id: &str, principle_id: &str) -> Result<String> {
    let c = d.component(component_id).ok_or_else(|| {
        Error::Model(format!(
            "unknown component '{component_id}' in domain '{}'",
            d.id
        ))
    })?;
    let p = c
        .principles
        .iter()
        .find(|p| p.id == principle_id)
        .ok_or_else(|| {
            Error::Model(format!(
                "unknown principle '{principle_id}' in {}/{}",
                d.id, component_id
            ))
        })?;
    let core: Vec<&str> = p
        .guides
        .iter()
        .filter(|g| g.variant.is_empty())
        .map(|g| g.id.as_str())
        .collect();
    let variants: Vec<String> = p
        .guides
        .iter()
        .filter(|g| !g.variant.is_empty())
        .map(|g| format!("{} ({})", g.id, g.variant))
        .collect();
    let mut out = String::new();
    out.push_str(&format!("domain: {}\ncomponent: {}\n", d.id, c.id));
    out.push_str(&format!("principle: {} ({})\n", p.name, p.id));
    out.push_str(&format!(
        "law: {}\nwhy: {}\nhow: {}\nscope: {}\n",
        p.law, p.why, p.how, p.scope
    ));
    if let Some(br) = &p.deliberate_break {
        out.push_str(&format!(
            "break: {} | justification: {} | cost: {}\n",
            br.condition, br.justification, br.cost_or_risk
        ));
    }
    out.push_str(&format!("core_guide: {}\n", core.join(", ")));
    if !variants.is_empty() {
        out.push_str(&format!("variant_guides: {}\n", variants.join(", ")));
    }
    Ok(out)
}

fn skill_description_for_frontmatter(d: &Domain) -> String {
    let mut s = d
        .description
        .replace("MANDATORY:", "Use when:")
        .replace("mandatory:", "use when:");
    if !s.to_ascii_lowercase().contains("do not trigger") && !d.exclusions.is_empty() {
        let excl: Vec<&str> = d.exclusions.iter().map(|e| e.topic.as_str()).collect();
        s.push_str(&format!(" DO NOT trigger for: {}.", excl.join(", ")));
    }
    s
}

/// Render the standalone domain `SKILL.md` installed next to `skill.pb`
/// (SYSTEM.md 5.4: frontmatter, precedence, workflow, law index with guide IDs,
/// and exact retrieve/search commands with the pack path).
pub fn render_domain_skill_md(d: &Domain, pack_path: &str) -> String {
    let pack_posix = pack_path.replace('\\', "/");
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("name: {}\n", d.id));
    out.push_str("description: |\n");
    for line in skill_description_for_frontmatter(d).lines() {
        out.push_str(&format!("  {line}\n"));
    }
    out.push_str("lucid: domain\n");
    out.push_str("---\n\n");
    out.push_str(&format!("# {} ({})\n\n", d.title, d.id));
    out.push_str(&format!("## Precedence\n\n{}\n\n", d.precedence));
    out.push_str(&format!("## Workflow\n\n{}\n\n", d.workflow));
    if !d.exclusions.is_empty() {
        out.push_str("## Out of scope (do not use this domain for)\n\n");
        for e in &d.exclusions {
            if e.redirect_domain.is_empty() {
                out.push_str(&format!("- {}\n", e.topic));
            } else {
                out.push_str(&format!(
                    "- {} (consider catalog domain `{}`)\n",
                    e.topic, e.redirect_domain
                ));
            }
        }
        out.push('\n');
    }
    out.push_str("## Component and law index (guide IDs)\n\n");
    for c in &d.components {
        out.push_str(&format!("### {} — {}\n\n", c.id, c.title));
        out.push_str(&format!("{}\n\n", c.summary));
        for p in &c.principles {
            let gids: Vec<&str> = p.guides.iter().map(|g| g.id.as_str()).collect();
            out.push_str(&format!(
                "- **{}** (`{}`): {} [guides: {}]\n",
                p.name,
                p.id,
                p.law,
                gids.join(", ")
            ));
        }
        out.push('\n');
    }
    out.push_str("## Retrieve and search from the binary pack\n\n");
    out.push_str("This skill is self-contained. Read guides from `skill.pb` with the `lucid` CLI (never read source trees):\n\n");
    out.push_str("```sh\n");
    out.push_str(&format!(
        "lucid search \"<2-5 word action query>\" --pack \"{pack_posix}\"\n"
    ));
    out.push_str(&format!(
        "lucid retrieve <guide-id> --pack \"{pack_posix}\"\n"
    ));
    out.push_str(&format!("lucid list --pack \"{pack_posix}\"\n"));
    out.push_str("```\n\n");
    out.push_str("Fallback ladder: if search is weak, rephrase once with a concrete noun, run `lucid list`, then proceed without unrelated guides rather than forcing a bad match. Cross-check work against the retrieved guide's `verify` and `fallbacks` within `precedence`.\n");
    out
}

pub const ROUTER_SKILL_NAME: &str = "lucid";
pub const UPDATER_SKILL_NAME: &str = "lucid-updater";

/// Small gateway router skill (SYSTEM.md 5.5): no domain craft knowledge.
pub fn router_skill_md() -> String {
    [
        "---",
        "name: lucid",
        "description: |",
        "  Route a task to installed Lucid standalone domain skills. Use to pick a domain pack",
        "  and pull exact guides from skill.pb instead of guessing or scanning source files.",
        "lucid: router",
        "---",
        "",
        "# Lucid Router",
        "",
        "Domain knowledge lives only in installed `skill.pb` packs. Keep one retrieval loop:",
        "",
        "1. Run `lucid search \"<2-5 word action query>\"` (add `--pack <path>` when one domain is already active, or across installed packs).",
        "   - Fallback ladder if results are weak or empty: rephrase once with a concrete noun or synonym; run `lucid list --pack <path>`; if still no match, proceed without unrelated guides rather than forcing a bad match.",
        "2. Run `lucid retrieve <guide-id>[,<guide-id>]` with the chosen pack (`--pack <path>`).",
        "3. Cross-check implementation against the guide's `verify` and `fallbacks`, respecting domain `precedence`.",
        "",
        "Run `lucid index` to see installed domains by theme and their exclusions.",
        "",
    ]
    .join("\n")
}

/// Single updater skill (SYSTEM.md 5.6).
pub fn updater_skill_md() -> String {
    [
        "---",
        "name: lucid-updater",
        "description: |",
        "  Update all installed Lucid domain skills at one time from upstream truth.",
        "lucid: updater",
        "---",
        "",
        "# Lucid Updater",
        "",
        "This is the only updater. Do not create per-domain updaters.",
        "Run `lucid update --auto` (or `lucid update --root <skills-root>`) to fetch upstream truth,",
        "re-verify and re-compile with the running `lucid` binary, atomically update all installed",
        "Lucid domains (with rollback), and leave foreign skills untouched.",
        "",
    ]
    .join("\n")
}

pub fn ownership_marker(skill_md_text: &str) -> Option<&'static str> {
    for line in skill_md_text.lines() {
        match line.trim() {
            "lucid: domain" => return Some("lucid: domain"),
            "lucid: router" => return Some("lucid: router"),
            "lucid: updater" => return Some("lucid: updater"),
            _ => {}
        }
    }
    None
}
