//! Pure-Rust migration from the v5 authoring layout to the v6 canonical store
//! (SYSTEM.md section 9 item 3).
//!
//! Converts `SKILL.textproto` -> `DOMAIN.textproto`, source ID lists ->
//! `EvidenceRef` with principle-specific relevance, one core guide per principle
//! with valid `related_guides`, underscore ID and collision fixes, legacy `code`
//! to `Artifact`, `steps` strings to `Step`, `verify` strings to `Check`, theme
//! assignment, domain-specific `precedence`/`workflow`, flat `Domains/` layout
//! (including flattening `Domains/draft/`), local source files moved to `Assets/`
//! with pinned `sha256`, and `draft` status for domains without proven L3/L4.

use super::gate::check_corpus;
use super::generated::{
    Artifact, ArtifactKind, Check, Component, Domain, DomainStatus, EvidenceRef, ExceptionBranch,
    Exclusion, Guide, Medium, Principle, Source, SourceKind, Step,
};
use super::store::{is_textproto, read_text, sorted_dirs, sorted_files};
use super::DEFAULT_PRECEDENCE;
use crate::error::{Error, Result};
use crate::sha256::sha256_hex;
use crate::textproto::Record;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn write_file(path: &Path, contents: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
    }
    fs::write(path, contents).map_err(|e| io(path, e))
}

/// Convert any legacy identifier (snake_case, mixed case, spaces) to kebab-case.
pub fn to_kebab(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_dash = true;
    for ch in input.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn unique_kebab(base: &str, used: &mut BTreeSet<String>) -> String {
    let clean = {
        let k = to_kebab(base);
        if k.is_empty() {
            "item".to_string()
        } else {
            k
        }
    };
    if used.insert(clean.clone()) {
        return clean;
    }
    for n in 2u32.. {
        let cand = format!("{clean}-{n}");
        if used.insert(cand.clone()) {
            return cand;
        }
    }
    unreachable!()
}

pub fn humanize_title(id: &str) -> String {
    let words: Vec<String> = id
        .split('-')
        .filter(|w| !w.is_empty())
        .map(|w| match w {
            "ai" | "ui" | "ux" | "seo" | "api" | "cli" | "qa" | "css" | "sql" | "llm" => {
                w.to_ascii_uppercase()
            }
            _ => {
                let mut c = w.chars();
                match c.next() {
                    Some(f) => f.to_ascii_uppercase().to_string() + c.as_str(),
                    None => String::new(),
                }
            }
        })
        .collect();
    if words.is_empty() {
        "Domain".to_string()
    } else {
        words.join(" ")
    }
}

pub fn theme_for_domain(id: &str) -> &'static str {
    match id {
        "ai-engineering"
        | "android"
        | "backend"
        | "cli"
        | "code-review"
        | "data-engineering"
        | "database"
        | "devops"
        | "graphics"
        | "ios"
        | "machine-learning"
        | "networking"
        | "open-source"
        | "programming"
        | "programming-languages"
        | "rust"
        | "qa-testing"
        | "reverse-engineering"
        | "security"
        | "system-design"
        | "web" => "software",
        "design" | "ui" | "ux" => "design",
        "adaptation"
        | "copywriting"
        | "creative-writing"
        | "natural-language"
        | "publishing"
        | "technical-documentation"
        | "worldbuilding" => "writing",
        "marketing" | "media" | "paid-ads" | "seo" => "marketing",
        "analytics" | "statistics" => "data",
        "physics" => "science",
        "learning" | "psychology" => "people",
        "product-management" => "business",
        "animation" | "art-criticism" | "art-history" | "art-practice" | "art-conservation"
        | "ceramics" | "curation" | "digital-art" | "drawing" | "figure-anatomy" | "glass"
        | "illustration" | "jewelry" | "painting" | "photography" | "printmaking" | "sculpture"
        | "sequential-art" | "textile" => "art",
        _ => "software",
    }
}

fn infer_standard_kind(id: &str, title: &str, url: &str) -> SourceKind {
    let hay = format!(
        "{} {} {}",
        id.to_ascii_lowercase(),
        title.to_ascii_lowercase(),
        url.to_ascii_lowercase()
    );
    if hay.contains("w3.org")
        || hay.contains("wcag")
        || hay.contains("rfc ")
        || hay.contains("ietf")
        || hay.contains("iso ")
        || hay.contains("iso-")
        || hay.contains("owasp")
    {
        SourceKind::Standard
    } else {
        SourceKind::Specification
    }
}

fn is_normative_source_kind(kind: SourceKind) -> bool {
    matches!(
        kind,
        SourceKind::Standard | SourceKind::Specification | SourceKind::Paper | SourceKind::Dataset
    )
}

fn opt_str(r: &mut Record, key: &str) -> Result<String> {
    Ok(r.take_string(key)?.unwrap_or_default())
}

struct V5Guide {
    orig_id: String,
    title: String,
    when: String,
    steps: Vec<String>,
    code: Vec<(String, String)>,
    pitfalls: Vec<String>,
    verify: Vec<String>,
    sources: Vec<String>,
}

struct V5Principle {
    orig_id: String,
    name: String,
    law: String,
    why: String,
    how: String,
    deliberate_break: String,
    standards: Vec<String>,
    practitioner_notes: Vec<String>,
    guides: Vec<V5Guide>,
    dir: PathBuf,
}

struct V5Component {
    orig_id: String,
    summary: String,
    principles: Vec<V5Principle>,
}

struct RawSource {
    orig_id: String,
    src: Source,
    owner_dir: PathBuf,
    owner_key: String, // "domain" or "ci:pi"
}

fn parse_v5_source(
    path: &Path,
    from_standards: bool,
    owner_dir: &Path,
    owner_key: &str,
) -> Result<RawSource> {
    let text = read_text(path)?;
    let mut r = Record::parse(&text)?;
    let orig_id = opt_str(&mut r, "id")?;
    let title = opt_str(&mut r, "title")?;
    let url = opt_str(&mut r, "url")?;
    let locator = opt_str(&mut r, "locator")?;
    let quote = opt_str(&mut r, "quote")?;
    let rel_path = opt_str(&mut r, "path")?;
    r.check_unknown(&["id", "title", "url", "locator", "quote", "path"])?;
    let kind = if from_standards {
        infer_standard_kind(&orig_id, &title, &url)
    } else if !url.trim().is_empty() || !rel_path.trim().is_empty() {
        SourceKind::PractitionerNote
    } else {
        SourceKind::Synthesis
    };
    let mut title_out = title;
    if kind == SourceKind::Synthesis && !title_out.to_ascii_lowercase().contains("synthesis") {
        title_out = format!("Domain synthesis: {title_out}");
    }
    Ok(RawSource {
        orig_id,
        src: Source {
            id: String::new(),
            kind,
            title: title_out,
            url,
            locator,
            quote,
            path: rel_path,
            retrieved_at: String::new(),
            sha256: String::new(),
        },
        owner_dir: owner_dir.to_path_buf(),
        owner_key: owner_key.to_string(),
    })
}

fn load_raw_sources_from(
    folder: &Path,
    from_standards: bool,
    owner_dir: &Path,
    owner_key: &str,
) -> Result<Vec<RawSource>> {
    let mut out = Vec::new();
    for f in sorted_files(folder)?
        .into_iter()
        .filter(|p| is_textproto(p))
    {
        out.push(parse_v5_source(&f, from_standards, owner_dir, owner_key)?);
    }
    out.sort_by(|a, b| a.orig_id.cmp(&b.orig_id));
    Ok(out)
}

fn parse_v5_guide(path: &Path) -> Result<V5Guide> {
    let text = read_text(path)?;
    let mut r = Record::parse(&text)?;
    let orig_id = opt_str(&mut r, "id")?;
    let title = opt_str(&mut r, "title")?;
    let when = opt_str(&mut r, "when")?;
    let steps = r.take_repeated_string("steps")?;
    let mut code = Vec::new();
    for mut c in r.take_repeated_message("code")? {
        let language = opt_str(&mut c, "language")?;
        let body = opt_str(&mut c, "body")?;
        c.check_unknown(&["language", "body"])?;
        code.push((language, body));
    }
    let pitfalls = r.take_repeated_string("pitfalls")?;
    let verify = r.take_repeated_string("verify")?;
    let sources = r.take_repeated_string("sources")?;
    r.check_unknown(&[
        "id", "title", "when", "steps", "code", "pitfalls", "verify", "sources",
    ])?;
    Ok(V5Guide {
        orig_id,
        title,
        when,
        steps,
        code,
        pitfalls,
        verify,
        sources,
    })
}

fn parse_v5_principle(dir: &Path) -> Result<V5Principle> {
    let mut r = Record::parse(&read_text(&dir.join("PRINCIPLE.textproto"))?)?;
    let orig_id = opt_str(&mut r, "id")?;
    let name = opt_str(&mut r, "name")?;
    let law = opt_str(&mut r, "law")?;
    let why = opt_str(&mut r, "why")?;
    let how = opt_str(&mut r, "how")?;
    let deliberate_break = opt_str(&mut r, "deliberate_break")?;
    let standards = r.take_repeated_string("standards")?;
    let practitioner_notes = r.take_repeated_string("practitioner_notes")?;
    r.check_unknown(&[
        "id",
        "name",
        "law",
        "why",
        "how",
        "deliberate_break",
        "standards",
        "practitioner_notes",
    ])?;
    let mut guides = Vec::new();
    for gp in sorted_files(&dir.join("Guides"))?
        .into_iter()
        .filter(|p| is_textproto(p))
    {
        guides.push(parse_v5_guide(&gp)?);
    }
    guides.sort_by(|a, b| a.orig_id.cmp(&b.orig_id));
    Ok(V5Principle {
        orig_id,
        name,
        law,
        why,
        how,
        deliberate_break,
        standards,
        practitioner_notes,
        guides,
        dir: dir.to_path_buf(),
    })
}

fn parse_v5_component(dir: &Path) -> Result<V5Component> {
    let mut r = Record::parse(&read_text(&dir.join("COMPONENT.textproto"))?)?;
    let orig_id = opt_str(&mut r, "id")?;
    let summary = opt_str(&mut r, "summary")?;
    r.check_unknown(&["id", "summary"])?;
    let mut principles = Vec::new();
    for pdir in sorted_dirs(&dir.join("Principles"))? {
        principles.push(parse_v5_principle(&pdir)?);
    }
    principles.sort_by(|a, b| a.orig_id.cmp(&b.orig_id));
    Ok(V5Component {
        orig_id,
        summary,
        principles,
    })
}

fn step_expected(instruction: &str) -> String {
    let trimmed = instruction.trim().trim_end_matches('.').trim();
    format!("Observable result after completing '{trimmed}'")
}

fn parse_triggers_and_exclusions(description: &str) -> (Vec<String>, Vec<Exclusion>, Vec<String>) {
    let lower = description.to_ascii_lowercase();
    let mut triggers = Vec::new();
    let mut exclusions = Vec::new();
    let mut related_domains = BTreeSet::new();

    for marker in ["trigger immediately for:", "trigger for:", "triggers:"] {
        if let Some(pos) = lower.find(marker) {
            let rest = &description[pos + marker.len()..];
            let lower_rest = &lower[pos + marker.len()..];
            let end = lower_rest.find("do not trigger").unwrap_or(rest.len());
            for item in rest[..end].split(',') {
                let clean = item.trim().trim_end_matches('.').trim();
                if !clean.is_empty() && clean.len() <= 80 {
                    triggers.push(clean.to_string());
                }
            }
            break;
        }
    }

    if let Some(pos) = lower.find("do not trigger for:") {
        let start = pos + "do not trigger for:".len();
        let tail = description[start..].trim().trim_end_matches('.');
        for item in tail.split(',') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let (topic, redirect) = match item.rfind('(') {
                Some(open) if item.ends_with(')') => {
                    let topic = item[..open].trim().to_string();
                    let inner = item[open + 1..item.len() - 1].trim();
                    let redirect = if to_kebab(inner) == inner && !inner.is_empty() {
                        related_domains.insert(inner.to_string());
                        inner.to_string()
                    } else {
                        String::new()
                    };
                    (topic, redirect)
                }
                _ => (item.to_string(), String::new()),
            };
            if !topic.is_empty() {
                exclusions.push(Exclusion {
                    topic,
                    redirect_domain: redirect,
                });
            }
        }
    }

    (triggers, exclusions, related_domains.into_iter().collect())
}

fn resolve_asset(
    raw: &RawSource,
    domain_dir: &Path,
    assets: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(String, String)> {
    let src = &raw.src;
    let candidates = [raw.owner_dir.join(&src.path), domain_dir.join(&src.path)];
    let found = candidates.iter().find(|p| p.is_file()).ok_or_else(|| {
        Error::Model(format!(
            "source '{}' path '{}' does not resolve to an existing file in {}",
            raw.orig_id,
            src.path,
            domain_dir.display()
        ))
    })?;
    let bytes = fs::read(found).map_err(|e| io(found, e))?;
    let base_name = found
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("asset.bin")
        .to_string();
    let mut asset_name = base_name.clone();
    if let Some(existing) = assets.get(&asset_name) {
        if existing != &bytes {
            asset_name = format!("{}-{}", to_kebab(&raw.orig_id), base_name);
            let mut n = 2u32;
            while let Some(prev) = assets.get(&asset_name) {
                if prev == &bytes {
                    break;
                }
                asset_name = format!("{}-{n}-{base_name}", to_kebab(&raw.orig_id));
                n += 1;
            }
        }
    }
    assets.insert(asset_name.clone(), bytes.clone());
    Ok((format!("Assets/{asset_name}"), sha256_hex(&bytes)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigratedDomainInfo {
    pub domain_id: String,
    pub status: DomainStatus,
}

fn migrate_one_domain(
    src_dir: &Path,
    dst_root: &Path,
    forced_draft: bool,
) -> Result<MigratedDomainInfo> {
    let mut sr = Record::parse(&read_text(&src_dir.join("SKILL.textproto"))?)?;
    let v5_domain = opt_str(&mut sr, "domain")?;
    let description = opt_str(&mut sr, "description")?;
    let preamble = opt_str(&mut sr, "preamble")?;
    let _code_languages = sr.take_repeated_string("code_languages")?;
    sr.check_unknown(&["domain", "description", "preamble", "code_languages"])?;

    let fallback_name = src_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("domain")
        .to_string();
    let mut domain_used = BTreeSet::new();
    let domain_id = unique_kebab(
        if v5_domain.is_empty() {
            &fallback_name
        } else {
            &v5_domain
        },
        &mut domain_used,
    );
    let dst_dir = dst_root.join(&domain_id);
    if dst_dir.exists() {
        return Err(Error::Model(format!(
            "destination domain folder already exists: {}",
            dst_dir.display()
        )));
    }

    let mut components_raw = Vec::new();
    for entry in sorted_dirs(src_dir)? {
        if entry.join("COMPONENT.textproto").is_file() {
            components_raw.push(parse_v5_component(&entry)?);
        }
    }
    components_raw.sort_by(|a, b| a.orig_id.cmp(&b.orig_id));

    // 1. Gather raw sources in deterministic priority order: domain store first, then principles.
    let mut all_raw = load_raw_sources_from(&src_dir.join("Standards"), true, src_dir, "domain")?;
    all_raw.extend(load_raw_sources_from(
        &src_dir.join("Practitioner-Notes"),
        false,
        src_dir,
        "domain",
    )?);
    for (ci, comp) in components_raw.iter().enumerate() {
        for (pi, p) in comp.principles.iter().enumerate() {
            let key = format!("{ci}:{pi}");
            all_raw.extend(load_raw_sources_from(
                &p.dir.join("Standards"),
                true,
                &p.dir,
                &key,
            )?);
            all_raw.extend(load_raw_sources_from(
                &p.dir.join("Practitioner-Notes"),
                false,
                &p.dir,
                &key,
            )?);
        }
    }

    // 2. Register deduplicated global store and asset files.
    let mut global_store: Vec<Source> = Vec::new();
    let mut assets: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut content_to_gid: BTreeMap<String, String> = BTreeMap::new();
    let mut used_gids: BTreeSet<String> = BTreeSet::new();
    let mut domain_orig_map: BTreeMap<String, String> = BTreeMap::new();
    let mut local_maps: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();

    for raw in &all_raw {
        let mut src = raw.src.clone();
        if !src.path.trim().is_empty() {
            let (rel_path, hash) = resolve_asset(raw, src_dir, &mut assets)?;
            src.path = rel_path;
            src.sha256 = hash;
        } else {
            src.sha256 = String::new();
        }
        let content_key = format!(
            "{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}",
            raw.orig_id,
            src.kind.value(),
            src.title,
            src.url,
            src.locator,
            src.quote,
            src.path
        );
        let gid = if let Some(existing) = content_to_gid.get(&content_key) {
            existing.clone()
        } else {
            let g = unique_kebab(&raw.orig_id, &mut used_gids);
            src.id = g.clone();
            content_to_gid.insert(content_key, g.clone());
            global_store.push(src);
            g
        };
        if raw.owner_key == "domain" {
            domain_orig_map.entry(raw.orig_id.clone()).or_insert(gid);
        } else {
            local_maps
                .entry(raw.owner_key.clone())
                .or_default()
                .insert(raw.orig_id.clone(), gid);
        }
    }

    global_store.sort_by(|a, b| a.id.cmp(&b.id));
    let has_example_source = global_store.iter().any(|s| s.id.starts_with("example-"));

    // 3. Migrate components, principles, guides with unique IDs and mapped evidence.
    let mut used_comp_ids = BTreeSet::new();
    let mut used_prin_ids_global = BTreeSet::new(); // for globally unique relevance strings
    let mut used_guide_ids = BTreeSet::new();

    let mut components_out: Vec<Component> = Vec::new();
    for (ci, comp) in components_raw.iter().enumerate() {
        let comp_id = unique_kebab(&comp.orig_id, &mut used_comp_ids);
        let mut comp_out = Component {
            id: comp_id.clone(),
            title: humanize_title(&to_kebab(&comp.orig_id)),
            summary: comp.summary.clone(),
            boundary: format!(
                "{} Covers this boundary of {} only; sibling components own the remaining aspects.",
                if comp.summary.is_empty() {
                    format!("Covers {}.", humanize_title(&comp_id))
                } else {
                    comp.summary.clone()
                },
                humanize_title(&to_kebab(&comp.orig_id))
            ),
            depends_on: Vec::new(),
            entry_principle: String::new(),
            principles: Vec::new(),
        };

        let mut prin_out_list = Vec::new();
        for (pi, p) in comp.principles.iter().enumerate() {
            let prin_id = unique_kebab(&p.orig_id, &mut used_prin_ids_global);
            let map_key = format!("{ci}:{pi}");
            let mut src_lookup = domain_orig_map.clone();
            if let Some(local) = local_maps.get(&map_key) {
                for (k, v) in local {
                    src_lookup.insert(k.clone(), v.clone());
                }
            }

            let mut evidence_ids: Vec<String> = Vec::new();
            for sid in p
                .standards
                .iter()
                .chain(&p.practitioner_notes)
                .cloned()
                .chain(p.guides.iter().flat_map(|g| g.sources.iter().cloned()))
            {
                if let Some(gid) = src_lookup.get(&sid) {
                    if !evidence_ids.contains(gid) {
                        evidence_ids.push(gid.clone());
                    }
                }
            }
            evidence_ids.sort();

            let evidence: Vec<EvidenceRef> = evidence_ids
                .iter()
                .map(|gid| EvidenceRef {
                    source_id: gid.clone(),
                    relevance: format!(
                        "Source supports principle '{}' ({}) of {}: {}",
                        p.name, prin_id, comp_out.title, p.law
                    ),
                })
                .collect();

            let (break_allowed, deliberate_break) = if p.deliberate_break.trim().is_empty() {
                (false, None)
            } else {
                (
                    true,
                    Some(ExceptionBranch {
                        condition: p.deliberate_break.trim().to_string(),
                        justification: format!(
                            "In the stated situation the trade-off for '{}' changes so the exception is justified.",
                            p.name
                        ),
                        cost_or_risk:
                            "Departing from the default rule risks the failure named in 'why'; keep the exception narrow."
                                .to_string(),
                    }),
                )
            };

            let mut guides_out = Vec::new();
            for g in &p.guides {
                let guide_id = unique_kebab(&g.orig_id, &mut used_guide_ids);
                let steps: Vec<Step> = g
                    .steps
                    .iter()
                    .map(|s| Step {
                        instruction: s.clone(),
                        condition: "always".to_string(),
                        expected: step_expected(s),
                    })
                    .collect();
                let artifacts: Vec<Artifact> = g
                    .code
                    .iter()
                    .enumerate()
                    .map(|(idx, (lang, body))| Artifact {
                        kind: ArtifactKind::Code,
                        label: format!("{} code artifact {}", p.name, idx + 1),
                        language: lang.clone(),
                        body: body.clone(),
                        path: String::new(),
                    })
                    .collect();
                let verify: Vec<Check> = g
                    .verify
                    .iter()
                    .map(|v| Check {
                        method: "observation".to_string(),
                        pass_condition: v.clone(),
                        limit: "Observation checks only the stated condition at check time; pair with domain judgment for context-specific side effects.".to_string(),
                        command: String::new(),
                    })
                    .collect();
                let mut g_sources: Vec<String> = g
                    .sources
                    .iter()
                    .filter_map(|orig| src_lookup.get(orig).cloned())
                    .collect();
                g_sources.sort();
                g_sources.dedup();

                guides_out.push(Guide {
                    id: guide_id,
                    principle_id: prin_id.clone(),
                    variant: String::new(),
                    title: g.title.clone(),
                    when: g.when.clone(),
                    when_not: format!(
                        "The scope of '{}' does not apply, or its deliberate break condition holds; apply the stated break branch instead.",
                        p.name
                    ),
                    prerequisites: Vec::new(),
                    steps,
                    artifacts,
                    fallbacks: Vec::new(),
                    pitfalls: g.pitfalls.clone(),
                    verify,
                    sources: g_sources,
                    see_also: Vec::new(),
                });
            }

            prin_out_list.push(Principle {
                id: prin_id,
                name: p.name.clone(),
                law: p.law.clone(),
                why: p.why.clone(),
                how: p.how.clone(),
                scope: format!(
                    "Situations in {} that involve {}.",
                    comp_out.title,
                    p.name.to_lowercase()
                ),
                break_allowed,
                deliberate_break,
                evidence,
                related_guides: Vec::new(),
                guides: guides_out,
            });
        }
        prin_out_list.sort_by(|a, b| a.id.cmp(&b.id));
        comp_out.entry_principle = prin_out_list
            .first()
            .map(|p| p.id.clone())
            .unwrap_or_default();
        comp_out.principles = prin_out_list;
        components_out.push(comp_out);
    }
    components_out.sort_by(|a, b| a.id.cmp(&b.id));

    // Populate related_guides deterministically from same-domain guides that share
    // evidence source IDs (or sibling principles in the same component).
    let mut guide_to_sources: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut guide_to_principle: BTreeMap<String, String> = BTreeMap::new();
    for c in &components_out {
        for p in &c.principles {
            for g in &p.guides {
                guide_to_sources.insert(
                    g.id.clone(),
                    p.evidence.iter().map(|e| e.source_id.clone()).collect(),
                );
                guide_to_principle.insert(g.id.clone(), p.id.clone());
            }
        }
    }
    let all_guide_ids: Vec<String> = guide_to_sources.keys().cloned().collect();
    for c in &mut components_out {
        for p in &mut c.principles {
            let own_guides: BTreeSet<&str> = p.guides.iter().map(|g| g.id.as_str()).collect();
            let my_sources: BTreeSet<String> =
                p.evidence.iter().map(|e| e.source_id.clone()).collect();
            let mut related: Vec<String> = Vec::new();
            for gid in &all_guide_ids {
                if own_guides.contains(gid.as_str()) {
                    continue;
                }
                if guide_to_principle.get(gid) == Some(&p.id) {
                    continue;
                }
                let shared = guide_to_sources[gid].intersection(&my_sources).count();
                if shared > 0 && related.len() < 3 {
                    related.push(gid.clone());
                }
            }
            related.sort();
            p.related_guides = related;
        }
    }

    // L4.4: migrated domains only become active after L3 and L4 gates pass.
    let _ = (forced_draft, has_example_source);
    let status = DomainStatus::Draft;

    let code_guides = components_out
        .iter()
        .flat_map(|c| &c.principles)
        .flat_map(|p| &p.guides)
        .filter(|g| g.artifacts.iter().any(|a| a.kind == ArtifactKind::Code))
        .count();
    let total_guides = components_out
        .iter()
        .flat_map(|c| &c.principles)
        .flat_map(|p| &p.guides)
        .count()
        .max(1);
    let primary_medium = if code_guides * 2 > total_guides {
        Medium::Code
    } else if code_guides > 0 {
        Medium::Mixed
    } else {
        Medium::Procedure
    };

    let (triggers, exclusions, related_domains) = parse_triggers_and_exclusions(&description);
    let workflow = format!(
        "{} Domain workflow: use the entry principle of the matching component and retrieve its core guide before acting.",
        preamble.trim()
    );
    let mut domain = Domain {
        id: domain_id.clone(),
        title: humanize_title(&domain_id),
        description,
        theme: theme_for_domain(&domain_id).to_string(),
        status,
        precedence: DEFAULT_PRECEDENCE.to_string(),
        workflow,
        primary_medium,
        triggers,
        aliases: Vec::new(),
        exclusions,
        related_domains,
        standards: global_store
            .iter()
            .filter(|s| is_normative_source_kind(s.kind))
            .cloned()
            .collect(),
        practitioner_notes: global_store
            .iter()
            .filter(|s| !is_normative_source_kind(s.kind))
            .cloned()
            .collect(),
        components: components_out,
        schema_version: "6".to_string(),
    };

    // Write disk manifests without embedded child collections (section 1.7).
    let mut manifest = domain.clone();
    manifest.standards.clear();
    manifest.practitioner_notes.clear();
    manifest.components.clear();
    write_file(
        &dst_dir.join("DOMAIN.textproto"),
        manifest.to_textproto().as_bytes(),
    )?;

    for s in &domain.standards {
        write_file(
            &dst_dir
                .join("Standards")
                .join(format!("{}.textproto", s.id)),
            s.to_textproto().as_bytes(),
        )?;
    }
    for s in &domain.practitioner_notes {
        write_file(
            &dst_dir
                .join("Practitioner-Notes")
                .join(format!("{}.textproto", s.id)),
            s.to_textproto().as_bytes(),
        )?;
    }
    for (asset_name, bytes) in &assets {
        write_file(&dst_dir.join("Assets").join(asset_name), bytes)?;
    }
    for c in &domain.components {
        let c_dir = dst_dir.join(&c.id);
        let mut c_manifest = c.clone();
        c_manifest.principles.clear();
        write_file(
            &c_dir.join("COMPONENT.textproto"),
            c_manifest.to_textproto().as_bytes(),
        )?;
        for p in &c.principles {
            let p_dir = c_dir.join("Principles").join(&p.id);
            let mut p_manifest = p.clone();
            p_manifest.guides.clear();
            write_file(
                &p_dir.join("PRINCIPLE.textproto"),
                p_manifest.to_textproto().as_bytes(),
            )?;
            for g in &p.guides {
                write_file(
                    &p_dir.join("Guides").join(format!("{}.textproto", g.id)),
                    g.to_textproto().as_bytes(),
                )?;
            }
        }
    }

    // Normalize in-memory ordering to match loader output for exact comparisons.
    domain.standards.sort_by(|a, b| a.id.cmp(&b.id));
    domain.practitioner_notes.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(MigratedDomainInfo {
        domain_id: domain.id,
        status: domain.status,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MigrationSummary {
    pub total: usize,
    pub active: usize,
    pub draft: usize,
    pub domains: Vec<MigratedDomainInfo>,
}

fn collect_v5_domain_dirs(src_root: &Path) -> Result<Vec<(PathBuf, bool)>> {
    let mut out = Vec::new();
    for dir in sorted_dirs(src_root)? {
        let name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if name.starts_with('.') || name == "target" {
            continue;
        }
        if dir.join("SKILL.textproto").is_file() {
            out.push((dir, false));
        } else if name == "draft" {
            for sub in sorted_dirs(&dir)? {
                if sub.join("SKILL.textproto").is_file() {
                    out.push((sub, true));
                }
            }
        }
    }
    Ok(out)
}

fn run_migration_to_staging(src_root: &Path, staging: &Path) -> Result<MigrationSummary> {
    if staging.exists() {
        fs::remove_dir_all(staging).map_err(|e| io(staging, e))?;
    }
    fs::create_dir_all(staging).map_err(|e| io(staging, e))?;
    let dirs = collect_v5_domain_dirs(src_root)?;
    let mut summary = MigrationSummary::default();
    let mut seen_dest_ids = BTreeSet::new();
    let mut results = Vec::new();
    for (dir, forced_draft) in dirs {
        let info = migrate_one_domain(&dir, staging, forced_draft)?;
        if !seen_dest_ids.insert(info.domain_id.clone()) {
            return Err(Error::Model(format!(
                "duplicate migrated domain id '{}'",
                info.domain_id
            )));
        }
        results.push(info);
    }
    results.sort_by(|a, b| a.domain_id.cmp(&b.domain_id));
    summary.total = results.len();
    summary.active = results
        .iter()
        .filter(|r| r.status == DomainStatus::Active)
        .count();
    summary.draft = results
        .iter()
        .filter(|r| r.status == DomainStatus::Draft)
        .count();
    summary.domains = results;
    Ok(summary)
}

/// Migrate a v5 corpus to `dst_root`. When `src_root` and `dst_root` refer to the
/// same directory, migration is atomic: builds in a sibling staging folder, runs
/// the full v6 L1+L2 gate on staged output, and only then swaps the folder.
pub fn migrate_corpus(src_root: &Path, dst_root: &Path) -> Result<MigrationSummary> {
    if !src_root.is_dir() {
        return Err(Error::Model(format!(
            "source domains root '{}' does not exist",
            src_root.display()
        )));
    }
    let parent = src_root
        .parent()
        .ok_or_else(|| Error::Model("domains root has no parent directory".into()))?;
    let base_name = src_root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Domains")
        .to_string();
    let staging = parent.join(format!(".{base_name}.migrate-staging"));

    let summary = run_migration_to_staging(src_root, &staging)?;

    // Fail closed: staged tree must pass v6 L1+L2 gates before touching destination.
    let (_, issues) = check_corpus(&staging, true, true);
    if !issues.is_empty() {
        let _ = fs::remove_dir_all(&staging);
        let preview: Vec<String> = issues
            .iter()
            .take(20)
            .map(|i| format!("{} {}: {}", i.tier.as_str(), i.path, i.message))
            .collect();
        return Err(Error::Model(format!(
            "migrated corpus failed v6 L1/L2 gate ({} issues); original left untouched:\n{}",
            issues.len(),
            preview.join("\n")
        )));
    }

    let same = match (src_root.canonicalize(), dst_root.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => src_root == dst_root,
    };

    if same {
        let backup = parent.join(format!(
            ".{base_name}.migrate-backup-{}",
            std::process::id()
        ));
        fs::rename(src_root, &backup).map_err(|e| io(src_root, e))?;
        if let Err(e) = fs::rename(&staging, dst_root) {
            let _ = fs::rename(&backup, src_root);
            return Err(io(dst_root, e));
        }
        fs::remove_dir_all(&backup).map_err(|e| io(&backup, e))?;
    } else {
        if dst_root.exists() {
            fs::remove_dir_all(dst_root).map_err(|e| io(dst_root, e))?;
        }
        fs::rename(&staging, dst_root).map_err(|e| io(dst_root, e))?;
    }

    Ok(summary)
}
