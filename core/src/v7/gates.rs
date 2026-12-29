//! v7 gates. L1 and L2 mirror the schema and reference-integrity tiers; L3 and
//! L4 enforce what makes this system different from advisory guidance:
//!
//! - every guide carries at least one obligation with a detection condition and
//!   a named violation;
//! - every obligation cites knowledge that exists in the framework store;
//! - every guide carries exactly one verification with a declared blind spot;
//! - every framework declares substrate triggers, so it can bind at all;
//! - no banned filler, no boilerplate preamble.
//!
//! An obligation without a citation, or a guide without a check that can fail,
//! does not compile.

use super::binder::{is_known_pattern, trigger_defect};
use super::generated::{BindLevel, DetectionKind, Framework, FrameworkStatus, Guide, VerifyForm};
use super::store::{check_l1, check_l2, valid_ident};
use crate::error::{Error, Result};
use std::collections::{BTreeMap, BTreeSet};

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

    pub fn parse(s: &str) -> Result<Self> {
        match s.to_ascii_uppercase().as_str() {
            "L1" => Ok(Self::L1),
            "L2" => Ok(Self::L2),
            "L3" => Ok(Self::L3),
            "L4" => Ok(Self::L4),
            other => Err(Error::Model(format!("unknown gate tier '{other}'"))),
        }
    }

    pub fn all() -> [Self; 4] {
        [Self::L1, Self::L2, Self::L3, Self::L4]
    }
}

/// Tiers required before a framework may be marked active.
pub fn required_tiers(status: FrameworkStatus) -> Vec<GateTier> {
    match status {
        FrameworkStatus::Active => vec![GateTier::L1, GateTier::L2, GateTier::L3, GateTier::L4],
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

impl std::fmt::Display for GateIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}: {}", self.tier.as_str(), self.path, self.message)
    }
}

/// Banned filler words. These signal marketing prose rather than a rule, and a
/// rule stated in filler cannot be checked.
pub const BANNED_WORDS: [&str; 10] = [
    "seamless",
    "seamlessly",
    "robust",
    "best-in-class",
    "leverage",
    "leveraged",
    "leveraging",
    "synergy",
    "cutting-edge",
    "world-class",
];

/// Return the first banned word found in `text`, matched on word segments.
pub fn contains_banned_word(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    for word in BANNED_WORDS {
        for segment in lower.split(|c: char| !c.is_ascii_alphanumeric() && c != '-') {
            if segment == word {
                return Some(word);
            }
        }
    }
    None
}

/// The generic anti-default preamble that v6 had to ban globally. A framework
/// that needs an anti-default method states it as an obligation with evidence.
pub fn is_banned_boilerplate(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("name the default answer") && lower.contains("name its opposite")
}

/// L3 checks on a single framework: obligation substance, verification, and
/// citation coverage. Runs only on `active` frameworks.
pub fn check_l3(framework: &Framework, path: &str) -> Vec<GateIssue> {
    let mut issues = Vec::new();

    if framework.triggers.is_empty() && !has_any_guide_trigger(framework) {
        issues.push(GateIssue::new(
            GateTier::L3,
            path,
            "framework declares no substrate trigger at any level and can never bind",
        ));
    }

    // Summoning surface: a framework with no trigger phrases gives a harness
    // nothing to match a task against, so it never gets loaded.
    if framework.summon_triggers.is_empty() {
        issues.push(GateIssue::new(
            GateTier::L3,
            path,
            "framework declares no summon_triggers; a harness has nothing to match against",
        ));
    }
    if framework.do_not_trigger.is_empty() {
        issues.push(GateIssue::new(
            GateTier::L3,
            path,
            "framework declares no do_not_trigger boundaries",
        ));
    }

    // Framework-level triggers must be well formed.
    for t in &framework.triggers {
        if let Some(defect) = trigger_defect(t) {
            issues.push(GateIssue::new(
                GateTier::L3,
                path,
                format!("framework trigger on '{}': {defect}", t.substrate),
            ));
        }
        if t.rationale.trim().is_empty() {
            issues.push(GateIssue::new(
                GateTier::L3,
                path,
                format!(
                    "framework trigger on '{}' states no rationale for why this means the substrate is present",
                    t.substrate
                ),
            ));
        }
    }

    let mut guide_count = 0usize;
    for c in &framework.components {
        for g in &c.guides {
            guide_count += 1;
            let gpath = format!("{path}/{}/Guides/{}", c.id, g.id);

            if g.obligation_summary.trim().is_empty() {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    &gpath,
                    "guide states no obligation summary",
                ));
            }

            if g.obligations.is_empty() {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    &gpath,
                    "guide carries no obligation; advice without an obligation is ignorable",
                ));
            }

            if g.triggers.is_empty() {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    &gpath,
                    "guide declares no substrate trigger, so binding cannot reach it",
                ));
            }
            for t in &g.triggers {
                if let Some(defect) = trigger_defect(t) {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        format!("trigger on '{}': {defect}", t.substrate),
                    ));
                }
            }

            // Verification: exactly one check, with a declared blind spot.
            match &g.verify {
                None => issues.push(GateIssue::new(
                    GateTier::L3,
                    &gpath,
                    "guide carries no verify check; a guide must state how failure is proven",
                )),
                Some(v) => {
                    if v.criterion.trim().is_empty() {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &gpath,
                            "guide verify states no criterion",
                        ));
                    }
                    if v.pass_condition.trim().is_empty() {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &gpath,
                            "guide verify states no pass condition",
                        ));
                    }
                    if v.limit.trim().is_empty() {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &gpath,
                            "guide verify declares no limit; every check has a blind spot",
                        ));
                    }
                    if v.form == VerifyForm::Unspecified {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &gpath,
                            "guide verify declares no form (numeric, structural, or categorical)",
                        ));
                    }
                }
            }

            // Obligations: each names a detection, a violation, and a cost.
            let mut seen_obligations: BTreeSet<&str> = BTreeSet::new();
            for o in &g.obligations {
                let opath = format!("{gpath}#{}", o.id);
                if o.id.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        "obligation declares no id",
                    ));
                    continue;
                }
                if !seen_obligations.insert(o.id.as_str()) {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        format!("duplicate obligation id '{}'", o.id),
                    ));
                }
                if !valid_ident(&o.id) {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &opath,
                        format!("obligation id '{}' is not kebab-case", o.id),
                    ));
                }
                if o.statement.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &opath,
                        "obligation states no rule",
                    ));
                }
                if o.detection.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &opath,
                        "obligation states no detection condition",
                    ));
                }
                if o.violation.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &opath,
                        "obligation names no violation; without it the rule cannot be checked",
                    ));
                }
                if o.consequence.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &opath,
                        "obligation states no consequence for breach",
                    ));
                }
                if o.citations.is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &opath,
                        "obligation cites no knowledge; unsupported rules do not ship",
                    ));
                }
                if let Some(word) = contains_banned_word(&o.statement) {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &opath,
                        format!("obligation statement uses banned filler word '{word}'"),
                    ));
                }
            }

            // Out of scope: naming the boundary prevents misapplication.
            if g.out_of_scope.is_empty() {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    &gpath,
                    "guide names no out-of-scope topic; misapplication is the other failure mode",
                ));
            }
            for oos in &g.out_of_scope {
                if oos.topic.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        "out-of-scope entry names no topic",
                    ));
                }
                if oos.reason.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        format!("out-of-scope entry '{}' states no reason", oos.topic),
                    ));
                }
            }

            if let Some(word) = contains_banned_word(&g.obligation_summary) {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    &gpath,
                    format!("obligation summary uses banned filler word '{word}'"),
                ));
            }
            if is_banned_boilerplate(&g.obligation_summary) {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    &gpath,
                    "obligation summary uses the banned anti-default boilerplate",
                ));
            }
        }
    }

    if guide_count == 0 {
        issues.push(GateIssue::new(
            GateTier::L3,
            path,
            "framework holds no guides",
        ));
    }

    // Knowledge provenance for active frameworks.
    if framework.knowledge.is_empty() {
        issues.push(GateIssue::new(
            GateTier::L3,
            path,
            "framework cites no knowledge records",
        ));
    }
    for k in &framework.knowledge {
        let kpath = format!("{path}/Knowledge/{}", k.id);
        if k.title.trim().is_empty() {
            issues.push(GateIssue::new(
                GateTier::L3,
                &kpath,
                "knowledge record has no title",
            ));
        }
        if k.locator.trim().is_empty() {
            issues.push(GateIssue::new(
                GateTier::L3,
                &kpath,
                "knowledge record has no locator",
            ));
        }
        if k.quote.trim().is_empty() {
            issues.push(GateIssue::new(
                GateTier::L3,
                &kpath,
                "knowledge record has no verbatim quote",
            ));
        } else if k.quote.trim().chars().count() < 40 {
            issues.push(GateIssue::new(
                GateTier::L3,
                &kpath,
                format!(
                    "knowledge quote is {} chars; external quotes must be at least 40",
                    k.quote.trim().chars().count()
                ),
            ));
        }
        let has_url = !k.url.trim().is_empty();
        let has_path = !k.path.trim().is_empty();
        if !has_url && !has_path {
            issues.push(GateIssue::new(
                GateTier::L3,
                &kpath,
                "knowledge record has neither url nor path",
            ));
        }
        if has_url && k.retrieved_at.trim().is_empty() {
            issues.push(GateIssue::new(
                GateTier::L3,
                &kpath,
                "url-sourced knowledge record has no retrieved_at date",
            ));
        }
        if has_url && !is_iso_date(k.retrieved_at.trim()) {
            issues.push(GateIssue::new(
                GateTier::L3,
                &kpath,
                format!(
                    "retrieved_at '{}' is not an ISO date (YYYY-MM-DD)",
                    k.retrieved_at
                ),
            ));
        }
        if has_path && k.sha256.trim().is_empty() {
            issues.push(GateIssue::new(
                GateTier::L3,
                &kpath,
                "path-sourced knowledge record has no sha256 pin",
            ));
        }
        if k.id.starts_with("example-") {
            issues.push(GateIssue::new(
                GateTier::L3,
                &kpath,
                "knowledge id starts with 'example-'; placeholder ids are banned in active frameworks",
            ));
        }
    }

    issues
}

fn has_any_guide_trigger(framework: &Framework) -> bool {
    framework
        .components
        .iter()
        .any(|c| c.guides.iter().any(|g| !g.triggers.is_empty()))
}

/// ISO date check: `YYYY-MM-DD` with plausible ranges. Pure Rust, no date crate.
pub fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    for (i, byte) in b.iter().enumerate() {
        if i == 4 || i == 7 {
            continue;
        }
        if !byte.is_ascii_digit() {
            return false;
        }
    }
    let year: i32 = s[0..4].parse().unwrap_or(0);
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    (1900..=2100).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// L4 checks: bind reachability. Every substrate declared by a guide must be
/// present in the compiled index, and every guide must be reachable from at
/// least one index row. This is the tier that proves the binder can actually
/// engage the framework rather than merely declaring triggers.
pub fn check_l4(
    framework: &Framework,
    path: &str,
    index: &super::generated::SubstrateIndex,
) -> Vec<GateIssue> {
    let mut issues = Vec::new();

    if index.entries.is_empty() {
        issues.push(GateIssue::new(
            GateTier::L4,
            path,
            "compiled substrate index is empty; nothing can bind",
        ));
        return issues;
    }

    // Every guide with triggers must appear in the index.
    let indexed_guides: BTreeSet<&str> = index
        .entries
        .iter()
        .filter(|e| !e.guide_id.is_empty())
        .map(|e| e.guide_id.as_str())
        .collect();
    for c in &framework.components {
        for g in &c.guides {
            if g.triggers.is_empty() {
                continue;
            }
            if !indexed_guides.contains(g.id.as_str()) {
                issues.push(GateIssue::new(
                    GateTier::L4,
                    format!("{path}/{}/Guides/{}", c.id, g.id),
                    "guide declares triggers but is absent from the compiled substrate index",
                ));
            }
        }
    }

    // Index rows must name real substrates the framework declares.
    let declared: BTreeSet<&str> = framework
        .all_triggers()
        .into_iter()
        .map(|(_, _, t)| t.substrate.as_str())
        .collect();
    for e in &index.entries {
        if !declared.contains(e.substrate.as_str()) {
            issues.push(GateIssue::new(
                GateTier::L4,
                path,
                format!(
                    "index row for '{}' names substrate '{}' the framework does not declare",
                    e.guide_id, e.substrate
                ),
            ));
        }
        if e.detection == DetectionKind::Pattern && !is_known_pattern(&e.pattern) {
            issues.push(GateIssue::new(
                GateTier::L4,
                path,
                format!(
                    "index row for '{}' names unrecognised pattern '{}'",
                    e.guide_id, e.pattern
                ),
            ));
        }
    }

    // Pattern-based rows must be able to match sample structural input, otherwise
    // the pattern name is decorative.
    for e in &index.entries {
        if e.detection != DetectionKind::Pattern {
            continue;
        }
        let probe = probe_for(&e.pattern);
        let hits = super::binder::count_pattern(probe, &e.pattern);
        if hits == 0 {
            issues.push(GateIssue::new(
                GateTier::L4,
                path,
                format!(
                    "pattern '{}' in index row for '{}' matches no canonical sample; the trigger cannot fire",
                    e.pattern, e.guide_id
                ),
            ));
        }
    }

    issues
}

/// Canonical sample input a structural pattern must match. Used to prove a
/// pattern trigger is real rather than a name.
fn probe_for(pattern: &str) -> &'static str {
    match pattern {
        super::binder::PATTERN_HEX_COLOR => "foreground #3b5f8f on background #f8fafb",
        super::binder::PATTERN_OKLCH => "oklch(45% 0.14 225deg)",
        super::binder::PATTERN_RGB => "rgb(59 95 143)",
        super::binder::PATTERN_INTERVAL_RATIO => "a perfect fifth spans 3:2",
        super::binder::PATTERN_ADJACENCY => "checkout -> payment -> ledger",
        super::binder::PATTERN_PERCENTAGE => "chroma 45%",
        _ => "",
    }
}

/// Corpus-level L3 check: two frameworks must not ship byte-identical guide
/// obligation bodies. Duplicate obligations mean one framework is a copy of
/// another rather than a distinct substrate framework.
pub fn check_l3_cross(corpus: &[Framework]) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    // body -> owning framework id
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    for f in corpus {
        for c in &f.components {
            for g in &c.guides {
                let body = guide_body_key(g);
                if body.is_empty() {
                    continue;
                }
                match owners.get(&body) {
                    Some(owner) if *owner != f.id => issues.push(GateIssue::new(
                        GateTier::L3,
                        format!("Frameworks/{}", f.id),
                        format!(
                            "guide '{}' duplicates the obligation body of framework '{owner}'",
                            g.id
                        ),
                    )),
                    _ => {
                        owners.insert(body, f.id.clone());
                    }
                }
            }
        }
    }
    issues.sort_by(|a, b| (&a.path, &a.message).cmp(&(&b.path, &b.message)));
    issues
}

/// Canonical body key for a guide: obligations plus verification, concatenated.
fn guide_body_key(g: &Guide) -> String {
    let mut parts: Vec<String> = Vec::new();
    for o in &g.obligations {
        parts.push(format!(
            "{}|{}|{}|{}",
            o.id, o.statement, o.violation, o.consequence
        ));
    }
    if let Some(v) = &g.verify {
        parts.push(format!(
            "{}|{}|{}",
            v.form as i32, v.criterion, v.pass_condition
        ));
    }
    parts.sort();
    parts.join("\n")
}

/// Run the full gate for one framework at the tiers its status requires.
pub fn check_framework(framework: &Framework, path: &str, include_draft: bool) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    let dummy = std::path::PathBuf::from(format!("Frameworks/{}", framework.id));
    issues.extend(check_l1(framework, &dummy));
    issues.extend(check_l2(framework, &dummy));

    let tiers = required_tiers(framework.status);
    let want_l3 = tiers.contains(&GateTier::L3) || include_draft;
    if want_l3 {
        issues.extend(check_l3(framework, path));
    }
    let want_l4 = tiers.contains(&GateTier::L4) || include_draft;
    if want_l4 {
        let index = super::binder::build_index(framework);
        issues.extend(check_l4(framework, path, &index));
    }
    issues
}

/// Corpus gate: L1/L2 on every framework, L3/L4 on active ones, plus the
/// cross-framework duplicate check.
pub fn check_corpus(corpus: &[Framework], include_draft: bool) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    for f in corpus {
        let path = format!("Frameworks/{}", f.id);
        issues.extend(check_framework(f, &path, include_draft));
    }
    issues.extend(check_l3_cross(corpus));
    issues.sort_by(|a, b| (a.tier, &a.path, &a.message).cmp(&(b.tier, &b.path, &b.message)));
    issues
}

/// Format issues for CLI output.
pub fn format_issues(issues: &[GateIssue]) -> String {
    issues
        .iter()
        .map(|i| format!("{} {}: {}", i.tier.as_str(), i.path, i.message))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Bind level a framework reaches on sample input. Used by tests and by the
/// gate to report reachability without invoking the CLI.
pub fn bind_level_for(framework: &Framework, sample: &str) -> BindLevel {
    let index = super::binder::build_index(framework);
    super::binder::bind(framework, sample, &index).level
}
