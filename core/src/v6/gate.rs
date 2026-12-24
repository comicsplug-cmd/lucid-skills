//! v6 L1 (schema and storage) and L2 (graph and reference integrity) gates.
//! Fail-closed and reports all issues per tier (SYSTEM.md section 6).

use super::generated::{Domain, DomainStatus};
use super::store::{find_banned_files, inspect_domain_dir};
use super::{decode_pack, encode_pack, is_known_theme};
use crate::sha256::sha256_hex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component as PathComponent, Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GateTier {
    L1,
    L2,
    L3,
    L4,
}

impl GateTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::L1 => "L1",
            Self::L2 => "L2",
            Self::L3 => "L3",
            Self::L4 => "L4",
        }
    }
}

/// Required compile/publish tiers by domain status: draft -> L1+L2, active -> L1-L4.
pub fn required_tiers(status: DomainStatus) -> Vec<GateTier> {
    match status {
        DomainStatus::Active => vec![GateTier::L1, GateTier::L2, GateTier::L3, GateTier::L4],
        _ => vec![GateTier::L1, GateTier::L2],
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateIssue {
    pub tier: GateTier,
    pub path: String,
    pub message: String,
}

impl GateIssue {
    pub fn new(tier: GateTier, path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            tier,
            path: path.into(),
            message: message.into(),
        }
    }
}

/// Kebab-case identifier: ^[a-z0-9]+(-[a-z0-9]+)*$ (SYSTEM.md L1 rule 5).
pub fn valid_ident(value: &str) -> bool {
    if value.is_empty() || !value.is_ascii() {
        return false;
    }
    for part in value.split('-') {
        if part.is_empty()
            || !part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            return false;
        }
    }
    true
}

fn check_ident(value: &str, label: &str, path: &str, issues: &mut Vec<GateIssue>) {
    if !valid_ident(value) {
        issues.push(GateIssue::new(
            GateTier::L1,
            path,
            format!("{label} '{value}' must match kebab-case ^[a-z0-9]+(-[a-z0-9]+)*$"),
        ));
    }
}

fn check_non_empty(value: &str, field: &str, path: &str, issues: &mut Vec<GateIssue>) {
    if value.trim().is_empty() {
        issues.push(GateIssue::new(
            GateTier::L1,
            path,
            format!("required DOMAIN.textproto field '{field}' is empty"),
        ));
    }
}

fn check_l1_model(d: &Domain, dir_label: &str, issues: &mut Vec<GateIssue>) {
    let dpath = format!("{dir_label}/DOMAIN.textproto");
    check_ident(&d.id, "domain id", &dpath, issues);
    check_non_empty(&d.id, "id", &dpath, issues);
    check_non_empty(&d.title, "title", &dpath, issues);
    check_non_empty(&d.description, "description", &dpath, issues);
    check_non_empty(&d.theme, "theme", &dpath, issues);
    check_non_empty(&d.precedence, "precedence", &dpath, issues);
    check_non_empty(&d.workflow, "workflow", &dpath, issues);
    if d.status == DomainStatus::Unspecified {
        issues.push(GateIssue::new(
            GateTier::L1,
            &dpath,
            "status must be DOMAIN_STATUS_DRAFT or DOMAIN_STATUS_ACTIVE",
        ));
    }
    for s in d.standards.iter().chain(&d.practitioner_notes) {
        check_ident(&s.id, "source id", &dpath, issues);
    }
    for c in &d.components {
        let cpath = format!("{dir_label}/{}/COMPONENT.textproto", c.id);
        check_ident(&c.id, "component id", &cpath, issues);
        for p in &c.principles {
            let ppath = format!(
                "{dir_label}/{}/Principles/{}/PRINCIPLE.textproto",
                c.id, p.id
            );
            check_ident(&p.id, "principle id", &ppath, issues);
            for g in &p.guides {
                let gpath = format!(
                    "{dir_label}/{}/Principles/{}/Guides/{}.textproto",
                    c.id, p.id, g.id
                );
                check_ident(&g.id, "guide id", &gpath, issues);
                if !g.variant.is_empty() {
                    check_ident(&g.variant, "guide variant", &gpath, issues);
                }
            }
        }
    }
}

fn safe_relative_path(rel: &str) -> bool {
    if rel.trim().is_empty() || rel.contains('\\') {
        return false;
    }
    !Path::new(rel).components().any(|c| {
        matches!(
            c,
            PathComponent::ParentDir | PathComponent::RootDir | PathComponent::Prefix(_)
        )
    })
}

fn resolve_inside_domain(domain_dir: &Path, rel: &str) -> Option<PathBuf> {
    if !safe_relative_path(rel) {
        return None;
    }
    let joined = domain_dir.join(rel);
    let canon_root = domain_dir.canonicalize().ok()?;
    let canon_file = joined.canonicalize().ok()?;
    if canon_file.starts_with(&canon_root) && canon_file.is_file() {
        Some(canon_file)
    } else {
        None
    }
}

fn check_dep_cycles(d: &Domain, comp_ids: &BTreeSet<String>, issues: &mut Vec<GateIssue>) {
    let mut deps: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in &d.components {
        for dep in &c.depends_on {
            deps.entry(c.id.clone()).or_default().push(dep.clone());
        }
    }
    // state: 0 unseen, 1 visiting, 2 done
    let mut state: BTreeMap<String, u8> = comp_ids.iter().map(|s| (s.clone(), 0)).collect();
    fn visit(
        node: &str,
        deps: &BTreeMap<String, Vec<String>>,
        state: &mut BTreeMap<String, u8>,
        stack: &mut Vec<String>,
        cycles: &mut Vec<String>,
    ) {
        state.insert(node.to_string(), 1);
        stack.push(node.to_string());
        if let Some(children) = deps.get(node) {
            for child in children {
                match state.get(child.as_str()).copied().unwrap_or(0) {
                    2 => continue,
                    1 => {
                        let start = stack.iter().position(|s| s == child).unwrap_or(0);
                        let mut cycle: Vec<&str> =
                            stack[start..].iter().map(String::as_str).collect();
                        cycle.push(child.as_str());
                        cycles.push(cycle.join(" -> "));
                    }
                    _ => visit(child, deps, state, stack, cycles),
                }
            }
        }
        stack.pop();
        state.insert(node.to_string(), 2);
    }
    let mut cycles = Vec::new();
    let mut stack = Vec::new();
    for id in comp_ids {
        if state.get(id.as_str()).copied() == Some(0) {
            visit(id, &deps, &mut state, &mut stack, &mut cycles);
        }
    }
    for cyc in cycles {
        issues.push(GateIssue::new(
            GateTier::L2,
            format!("{}/DOMAIN.textproto", d.id),
            format!("Component.depends_on cycle detected: {cyc}"),
        ));
    }
}

/// L2 graph and reference integrity checks on an assembled `Domain`.
/// `domain_dir` enables L2.7 on-disk file and sha256 checks.
pub fn check_l2_model(d: &Domain, domain_dir: Option<&Path>) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    let dpath = format!("Domains/{}", d.id);

    // L2.8 theme and status.
    if d.theme.trim().is_empty() || !is_known_theme(&d.theme) {
        issues.push(GateIssue::new(
            GateTier::L2,
            &dpath,
            format!("theme '{}' must be a non-empty known theme tag", d.theme),
        ));
    }
    if !matches!(d.status, DomainStatus::Active | DomainStatus::Draft) {
        issues.push(GateIssue::new(
            GateTier::L2,
            &dpath,
            "status must be active or draft",
        ));
    }

    // Component IDs and L2.5 depends_on DAG.
    let mut comp_ids: BTreeSet<String> = BTreeSet::new();
    for c in &d.components {
        if !comp_ids.insert(c.id.clone()) {
            issues.push(GateIssue::new(
                GateTier::L2,
                &dpath,
                format!("duplicate component id '{}' in domain", c.id),
            ));
        }
    }
    for c in &d.components {
        for dep in &c.depends_on {
            if !comp_ids.contains(dep.as_str()) {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    format!("{dpath}/{}/COMPONENT.textproto", c.id),
                    format!("depends_on references unknown component '{dep}' in this domain"),
                ));
            }
        }
    }
    check_dep_cycles(d, &comp_ids, &mut issues);

    // Source store global ID uniqueness (L2.3) and local path/sha256 (L2.7).
    let mut source_ids: BTreeMap<String, &'static str> = BTreeMap::new();
    for s in d.standards.iter().chain(&d.practitioner_notes) {
        if source_ids.contains_key(s.id.as_str()) {
            issues.push(GateIssue::new(
                GateTier::L2,
                &dpath,
                format!(
                    "source id '{}' is not globally unique in domain (duplicate definition)",
                    s.id
                ),
            ));
        } else {
            source_ids.insert(s.id.clone(), "store");
        }
        if !s.path.trim().is_empty() {
            let spath = format!("{dpath} ({})", s.path);
            if !safe_relative_path(&s.path) {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    &spath,
                    format!(
                        "Source '{}' path '{}' escapes or is invalid relative to domain directory",
                        s.id, s.path
                    ),
                ));
            } else if let Some(dir) = domain_dir {
                match resolve_inside_domain(dir, &s.path) {
                    None => issues.push(GateIssue::new(
                        GateTier::L2,
                        &spath,
                        format!(
                            "Source '{}' file '{}' does not exist inside the domain folder",
                            s.id, s.path
                        ),
                    )),
                    Some(file) => match std::fs::read(&file) {
                        Ok(bytes) => {
                            let actual = sha256_hex(&bytes);
                            if s.sha256.trim().is_empty() || !s.sha256.eq_ignore_ascii_case(&actual)
                            {
                                issues.push(GateIssue::new(
                                    GateTier::L2,
                                    &spath,
                                    format!(
                                        "Source '{}' sha256 '{}' does not match file bytes hash {actual}",
                                        s.id, s.sha256
                                    ),
                                ));
                            }
                        }
                        Err(e) => issues.push(GateIssue::new(
                            GateTier::L2,
                            &spath,
                            format!("cannot read Source '{}' file: {e}", s.id),
                        )),
                    },
                }
            }
        }
    }

    // Guide global ID map for related_guides / see_also / guide uniqueness (L2.2, L2.4).
    let mut guide_ids: BTreeMap<String, String> = BTreeMap::new();
    for c in &d.components {
        let mut prin_ids = BTreeSet::new();
        for p in &c.principles {
            let ppath = format!("{dpath}/{}/Principles/{}", c.id, p.id);
            if !prin_ids.insert(p.id.as_str()) {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    &ppath,
                    format!(
                        "duplicate principle id '{}' within component '{}'",
                        p.id, c.id
                    ),
                ));
            }
            for g in &p.guides {
                if guide_ids.insert(g.id.clone(), p.id.clone()).is_some() {
                    issues.push(GateIssue::new(
                        GateTier::L2,
                        format!("{ppath}/Guides/{}.textproto", g.id),
                        format!(
                            "guide id '{}' is not globally unique within the domain",
                            g.id
                        ),
                    ));
                }
            }
        }
    }

    for c in &d.components {
        for p in &c.principles {
            let ppath = format!("{dpath}/{}/Principles/{}", c.id, p.id);

            // L2.2 core guide and variants.
            let core_count = p.guides.iter().filter(|g| g.variant.is_empty()).count();
            if core_count != 1 {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    &ppath,
                    format!("principle must own exactly one default core guide (variant empty), found {core_count}"),
                ));
            }
            let mut variants = BTreeSet::new();
            for g in &p.guides {
                if !g.variant.is_empty() && !variants.insert(g.variant.as_str()) {
                    issues.push(GateIssue::new(
                        GateTier::L2,
                        format!("{ppath}/Guides/{}.textproto", g.id),
                        format!("duplicate guide variant '{}' within principle", g.variant),
                    ));
                }
                // L2.1 principle_id matches owner.
                if g.principle_id != p.id {
                    issues.push(GateIssue::new(
                        GateTier::L2,
                        format!("{ppath}/Guides/{}.textproto", g.id),
                        format!(
                            "guide.principle_id '{}' does not equal owner principle id '{}'",
                            g.principle_id, p.id
                        ),
                    ));
                }
                // L2.4 guide.sources subset of principle.evidence and in store.
                let evidence_ids: BTreeSet<&str> =
                    p.evidence.iter().map(|e| e.source_id.as_str()).collect();
                for sid in &g.sources {
                    if !evidence_ids.contains(sid.as_str()) {
                        issues.push(GateIssue::new(
                            GateTier::L2,
                            format!("{ppath}/Guides/{}.textproto", g.id),
                            format!("guide.sources id '{sid}' is not in principle.evidence"),
                        ));
                    }
                    if !source_ids.contains_key(sid.as_str()) {
                        issues.push(GateIssue::new(
                            GateTier::L2,
                            format!("{ppath}/Guides/{}.textproto", g.id),
                            format!("guide.sources id '{sid}' does not exist in the domain source store"),
                        ));
                    }
                }
                for sid in &g.see_also {
                    if sid.trim().is_empty() || !guide_ids.contains_key(sid.as_str()) {
                        issues.push(GateIssue::new(
                            GateTier::L2,
                            format!("{ppath}/Guides/{}.textproto", g.id),
                            format!("guide.see_also id '{sid}' is not an existing guide ID in this domain"),
                        ));
                    }
                }
                // Artifact.path file existence (L2.7).
                for a in &g.artifacts {
                    if !a.path.trim().is_empty() {
                        let apath = format!("{ppath}/Guides/{}.textproto", g.id);
                        if !safe_relative_path(&a.path) {
                            issues.push(GateIssue::new(
                                GateTier::L2,
                                &apath,
                                format!("Artifact path '{}' escapes domain directory", a.path),
                            ));
                        } else if let Some(dir) = domain_dir {
                            if resolve_inside_domain(dir, &a.path).is_none() {
                                issues.push(GateIssue::new(
                                    GateTier::L2,
                                    &apath,
                                    format!("Artifact.path '{}' does not exist inside the domain folder", a.path),
                                ));
                            }
                        }
                    }
                }
            }

            // L2.3 evidence source IDs exist in domain store.
            for ev in &p.evidence {
                if ev.source_id.trim().is_empty() || !source_ids.contains_key(ev.source_id.as_str())
                {
                    issues.push(GateIssue::new(
                        GateTier::L2,
                        &ppath,
                        format!(
                            "evidence source_id '{}' does not exist in this domain's source store",
                            ev.source_id
                        ),
                    ));
                }
            }

            // L2.4 related_guides valid intra-domain IDs.
            for rid in &p.related_guides {
                if rid.trim().is_empty() || !guide_ids.contains_key(rid.as_str()) {
                    issues.push(GateIssue::new(
                        GateTier::L2,
                        &ppath,
                        format!(
                            "related_guides id '{rid}' is not an existing guide ID in this domain"
                        ),
                    ));
                }
            }
        }
    }

    // L2.9 skill.pb roundtrips losslessly and deterministically.
    let bytes = encode_pack(d, "");
    match decode_pack(&bytes) {
        Ok(back) => {
            if back != *d || back.encode_to_vec() != d.encode_to_vec() {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    &dpath,
                    "skill.pb decode did not roundtrip losslessly",
                ));
            } else if encode_pack(&back, "") != bytes {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    &dpath,
                    "skill.pb re-encoding is not deterministic",
                ));
            }
        }
        Err(e) => issues.push(GateIssue::new(
            GateTier::L2,
            &dpath,
            format!("skill.pb failed integrity-checked decode: {e}"),
        )),
    }

    issues
}

fn dedup(issues: &mut Vec<GateIssue>) {
    let mut seen = BTreeSet::new();
    issues.retain(|i| seen.insert((i.tier, i.path.clone(), i.message.clone())));
}

/// Run arbitrary tiers on one domain folder. `l3l4_active_only` restricts L3/L4 to
/// `active` domains (default corpus behavior); set false for explicit `--tier L3/L4`
/// to inspect `draft` readiness as well.
pub fn check_domain_tiers(
    dir: &Path,
    tiers: &[GateTier],
    l3l4_active_only: bool,
) -> Vec<GateIssue> {
    let inspection = inspect_domain_dir(dir);
    let dir_label = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("domain")
        .to_string();
    let mut issues = Vec::new();
    if tiers.contains(&GateTier::L1) {
        issues.extend(
            inspection
                .issues
                .iter()
                .filter(|i| i.tier == GateTier::L1)
                .cloned(),
        );
        check_l1_model(&inspection.domain, &dir_label, &mut issues);
        if let Ok(banned) = find_banned_files(dir) {
            for b in banned {
                issues.push(GateIssue::new(
                    GateTier::L1,
                    b.display().to_string(),
                    "banned file type (.json, .jsonl, or Default.md) inside domain",
                ));
            }
        }
    }
    if tiers.contains(&GateTier::L2) {
        issues.extend(check_l2_model(&inspection.domain, Some(dir)));
    }
    if tiers.contains(&GateTier::L3) {
        issues.extend(super::gates_l3l4::check_l3_model(
            &inspection.domain,
            Some(dir),
            !l3l4_active_only,
        ));
    }
    if tiers.contains(&GateTier::L4) {
        issues.extend(super::gates_l3l4::check_l4_domain(
            dir,
            &inspection.domain,
            !l3l4_active_only,
        ));
    }
    dedup(&mut issues);
    issues.sort_by(|a, b| {
        a.tier
            .cmp(&b.tier)
            .then(a.path.cmp(&b.path))
            .then(a.message.cmp(&b.message))
    });
    issues
}

/// Run L1 and/or L2 gates on one domain folder (L2 API kept for callers).
pub fn check_domain_dir(dir: &Path, l1: bool, l2: bool) -> Vec<GateIssue> {
    let mut tiers = Vec::new();
    if l1 {
        tiers.push(GateTier::L1);
    }
    if l2 {
        tiers.push(GateTier::L2);
    }
    check_domain_tiers(dir, &tiers, true)
}

/// Run selected tiers on a flat `Domains/` corpus directory, including repository-level
/// L3.8 cross-domain verbatim and L4.2 cross-pack checks when requested.
pub fn check_corpus_tiers(
    domains_root: &Path,
    tiers: &[GateTier],
    l3l4_active_only: bool,
) -> (usize, Vec<GateIssue>) {
    let mut issues = Vec::new();
    if !domains_root.is_dir() {
        issues.push(GateIssue::new(
            GateTier::L1,
            domains_root.display().to_string(),
            "domains root directory does not exist",
        ));
        return (0, issues);
    }
    let entries = match std::fs::read_dir(domains_root) {
        Ok(e) => e,
        Err(e) => {
            issues.push(GateIssue::new(
                GateTier::L1,
                domains_root.display().to_string(),
                format!("cannot read domains root: {e}"),
            ));
            return (0, issues);
        }
    };
    let mut dirs = Vec::new();
    for entry in entries.filter_map(|e| e.ok()) {
        let p = entry.path();
        if p.is_dir() {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !name.starts_with('.') {
                dirs.push(p);
            }
        }
    }
    dirs.sort();
    let mut count = 0usize;
    let l12: Vec<GateTier> = tiers
        .iter()
        .copied()
        .filter(|t| matches!(t, GateTier::L1 | GateTier::L2))
        .collect();
    let need_l3 = tiers.contains(&GateTier::L3);
    let need_l4 = tiers.contains(&GateTier::L4);
    let mut loaded_pairs: Vec<(PathBuf, Domain)> = Vec::new();

    for dir in dirs {
        if dir.join("DOMAIN.textproto").is_file() || dir.join("SKILL.textproto").is_file() {
            count += 1;
            if !l12.is_empty() {
                issues.extend(check_domain_tiers(&dir, &l12, l3l4_active_only));
            }
            if need_l3 || need_l4 {
                match super::store::load_domain(&dir) {
                    Ok(d) => loaded_pairs.push((dir.clone(), d)),
                    Err(e) => issues.push(GateIssue::new(
                        GateTier::L3,
                        dir.display().to_string(),
                        format!("cannot load domain for L3/L4 gate: {e}"),
                    )),
                }
            }
        } else if tiers.contains(&GateTier::L1) {
            issues.push(GateIssue::new(
                GateTier::L1,
                dir.display().to_string(),
                "directory directly under Domains/ is not a domain folder (missing DOMAIN.textproto); Domains/ must be flat",
            ));
        }
    }

    if need_l3 {
        for (dir, d) in &loaded_pairs {
            issues.extend(super::gates_l3l4::check_l3_model(
                d,
                Some(dir),
                !l3l4_active_only,
            ));
        }
        let domains: Vec<Domain> = loaded_pairs.iter().map(|(_, d)| d.clone()).collect();
        issues.extend(super::gates_l3l4::check_l3_cross_domain(
            &domains,
            !l3l4_active_only,
        ));
    }
    if need_l4 {
        for (dir, d) in &loaded_pairs {
            issues.extend(super::gates_l3l4::check_l4_domain(
                dir,
                d,
                !l3l4_active_only,
            ));
        }
        let domains: Vec<Domain> = loaded_pairs.iter().map(|(_, d)| d.clone()).collect();
        issues.extend(super::gates_l3l4::check_l4_cross_pack(
            &domains,
            !l3l4_active_only,
        ));
    }

    if tiers.contains(&GateTier::L1) {
        if let Ok(banned) = find_banned_files(domains_root) {
            for b in banned {
                issues.push(GateIssue::new(
                    GateTier::L1,
                    b.display().to_string(),
                    "banned file in Domains/ (.json, .jsonl, or Default.md are forbidden)",
                ));
            }
        }
    }
    dedup(&mut issues);
    issues.sort_by(|a, b| {
        a.tier
            .cmp(&b.tier)
            .then(a.path.cmp(&b.path))
            .then(a.message.cmp(&b.message))
    });
    (count, issues)
}

/// Default L2 helper kept for v5->v6 migration staging verification.
pub fn check_corpus(domains_root: &Path, l1: bool, l2: bool) -> (usize, Vec<GateIssue>) {
    let mut tiers = Vec::new();
    if l1 {
        tiers.push(GateTier::L1);
    }
    if l2 {
        tiers.push(GateTier::L2);
    }
    check_corpus_tiers(domains_root, &tiers, true)
}
