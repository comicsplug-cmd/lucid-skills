//! v1 gates. L1 and L2 enforce schema and reference integrity; L3 and L4 run
//! on active frameworks and enforce the structured results of the invariant
//! structure criteria plus routability.
//!
//! Every result is a machine-readable `GateReport`.

use super::generated::{
    Core, DetectionKind, Framework, FrameworkStatus, GateIssue as Issue, GateReport, Guide,
    RouteSignal, Verdict, VerifyForm,
};
use super::store::{find_banned_files, valid_ident, BANNED_EXTENSIONS};
use super::{GATEREPORT_MAGIC, SCHEMA_VERSION};
use crate::error::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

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
            other => Err(crate::Error::Model(format!("unknown gate tier '{other}'"))),
        }
    }

    pub fn number(self) -> u32 {
        match self {
            Self::L1 => 1,
            Self::L2 => 2,
            Self::L3 => 3,
            Self::L4 => 4,
        }
    }
}

/// Tiers run by the full gate.
pub fn all_tiers() -> [GateTier; 4] {
    [GateTier::L1, GateTier::L2, GateTier::L3, GateTier::L4]
}

fn issue(
    tier: GateTier,
    framework_id: &str,
    path: impl Into<String>,
    message: impl Into<String>,
) -> Issue {
    Issue {
        tier: tier.as_str().to_string(),
        framework_id: framework_id.to_string(),
        path: path.into(),
        message: message.into(),
    }
}

/// Run the requested tier across the framework tree, producing a machine-readable report.
pub fn run(
    frameworks: &[Framework],
    root: &Path,
    tier: GateTier,
    include_draft: bool,
) -> GateReport {
    let mut issues: Vec<Issue> = Vec::new();
    let selected: Vec<&Framework> = frameworks
        .iter()
        .filter(|f| include_draft || f.status == FrameworkStatus::Active)
        .collect();

    // Global uniqueness of framework ids.
    let mut seen_ids: BTreeSet<&str> = BTreeSet::new();
    for f in &selected {
        if !seen_ids.insert(f.id.as_str()) {
            issues.push(issue(
                tier,
                &f.id,
                "FRAMEWORK.textproto",
                "duplicate framework id",
            ));
        }
    }

    for f in &selected {
        let path = format!("frameworks/{}", f.id);
        // Tiers are cumulative: L4 includes L1, L2, L3, and L4.
        if tier >= GateTier::L1 {
            check_l1(f, root, &path, &mut issues);
        }
        if tier >= GateTier::L2 {
            check_l2(f, &path, &mut issues);
        }
        if tier >= GateTier::L3 {
            check_l3(f, &path, &mut issues);
        }
        if tier >= GateTier::L4 {
            check_l4(f, &path, &mut issues);
        }
    }

    issues.sort_by(|a, b| {
        (&a.tier, &a.framework_id, &a.path, &a.message).cmp(&(
            &b.tier,
            &b.framework_id,
            &b.path,
            &b.message,
        ))
    });
    issues.dedup();
    let result = if issues.is_empty() { "PASS" } else { "FAIL" };
    GateReport {
        magic: GATEREPORT_MAGIC.to_string(),
        tier: tier.number(),
        issue_count: issues.len() as u32,
        result: result.to_string(),
        issues,
    }
}

fn check_l1(f: &Framework, root: &Path, path: &str, out: &mut Vec<Issue>) {
    let t = GateTier::L1;
    if !valid_ident(&f.id) {
        out.push(issue(t, &f.id, path, "framework id is not kebab-case"));
    }
    if f.title.trim().is_empty() {
        out.push(issue(t, &f.id, path, "framework title is empty"));
    }
    if f.summary.trim().is_empty() {
        out.push(issue(t, &f.id, path, "framework summary is empty"));
    }
    if f.capability.trim().is_empty() {
        out.push(issue(t, &f.id, path, "framework capability is empty"));
    }
    if !f.category.is_known() {
        out.push(issue(
            t,
            &f.id,
            path,
            format!(
                "category '{}' is not a known tier classifier",
                f.category.as_str_name()
            ),
        ));
    }
    if f.status == FrameworkStatus::Unspecified {
        out.push(issue(t, &f.id, path, "framework status is unspecified"));
    }
    if f.schema_version != SCHEMA_VERSION {
        out.push(issue(
            t,
            &f.id,
            path,
            format!("schema_version must be '{SCHEMA_VERSION}'"),
        ));
    }
    if f.precedence.trim().is_empty() {
        out.push(issue(t, &f.id, path, "framework precedence is empty"));
    }
    let core = match &f.core {
        Some(c) => c,
        None => {
            out.push(issue(t, &f.id, path, "framework declares no core"));
            return;
        }
    };
    if core.conditional_statement.trim().is_empty() {
        out.push(issue(t, &f.id, path, "core conditional_statement is empty"));
    }
    if core.primitives.is_empty() {
        out.push(issue(t, &f.id, path, "core declares no primitives"));
    }
    if core.composition_rules.is_empty() {
        out.push(issue(t, &f.id, path, "core declares no composition_rules"));
    }
    if core.forbidden.is_empty() {
        out.push(issue(
            t,
            &f.id,
            path,
            "core declares no forbidden set (constraint bite)",
        ));
    }
    if core.verdict == Verdict::Unspecified {
        out.push(issue(t, &f.id, path, "core verdict is unspecified"));
    }
    if core.scope_marker.trim().is_empty() {
        out.push(issue(t, &f.id, path, "core scope_marker is empty"));
    }

    let dir = root.join(&f.id);
    match find_banned_files(&dir) {
        Ok(files) => {
            for file in files {
                out.push(issue(
                    t,
                    &f.id,
                    file.display().to_string(),
                    format!(
                        "banned file type; allowed extensions are textproto and pb, banned: {}",
                        BANNED_EXTENSIONS.join(", ")
                    ),
                ));
            }
        }
        Err(e) => out.push(issue(t, &f.id, path, e.to_string())),
    }
}

fn check_l2(f: &Framework, path: &str, out: &mut Vec<Issue>) {
    let t = GateTier::L2;
    let knowledge_ids: BTreeSet<&str> = f.knowledge.iter().map(|k| k.id.as_str()).collect();
    let mut inst_ids: BTreeSet<&str> = BTreeSet::new();
    let mut guide_ids: BTreeSet<&str> = BTreeSet::new();

    for c in &f.instantiations {
        if !valid_ident(&c.id) {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("instantiation id '{}' is not kebab-case", c.id),
            ));
        }
        if !inst_ids.insert(c.id.as_str()) {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("duplicate instantiation id '{}'", c.id),
            ));
        }
        if c.scope_marker.trim().is_empty() {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("instantiation '{}' names no scope_marker", c.id),
            ));
        }
        for g in &c.guides {
            if !valid_ident(&g.id) {
                out.push(issue(
                    t,
                    &f.id,
                    path,
                    format!("guide id '{}' is not kebab-case", g.id),
                ));
            }
            if !guide_ids.insert(g.id.as_str()) {
                out.push(issue(
                    t,
                    &f.id,
                    path,
                    format!("duplicate guide id '{}'", g.id),
                ));
            }
            if g.instantiation_id != c.id {
                out.push(issue(
                    t,
                    &f.id,
                    path,
                    format!(
                        "guide '{}' names instantiation '{}' but lives in '{}'",
                        g.id, g.instantiation_id, c.id
                    ),
                ));
            }
            for cite in &g.citations {
                if !knowledge_ids.contains(cite.source_id.as_str()) {
                    out.push(issue(
                        t,
                        &f.id,
                        path,
                        format!(
                            "guide '{}' cites unknown knowledge '{}'",
                            g.id, cite.source_id
                        ),
                    ));
                }
            }
        }
    }

    // Acyclic instantiation dependencies.
    let deps: BTreeMap<&str, Vec<&str>> = f
        .instantiations
        .iter()
        .map(|c| {
            (
                c.id.as_str(),
                c.depends_on.iter().map(|s| s.as_str()).collect(),
            )
        })
        .collect();
    for (id, dep_list) in &deps {
        for dep in dep_list {
            if !inst_ids.contains(dep) {
                out.push(issue(
                    t,
                    &f.id,
                    path,
                    format!("instantiation '{id}' depends on unknown instantiation '{dep}'"),
                ));
            }
        }
        if has_cycle(id, &deps, &mut BTreeSet::new(), &mut BTreeSet::new()) {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("instantiation '{id}' is part of a dependency cycle"),
            ));
        }
    }
}

fn has_cycle(
    node: &str,
    deps: &BTreeMap<&str, Vec<&str>>,
    visiting: &mut BTreeSet<String>,
    visited: &mut BTreeSet<String>,
) -> bool {
    if visited.contains(node) {
        return false;
    }
    if !visiting.insert(node.to_string()) {
        return true;
    }
    if let Some(children) = deps.get(node) {
        for child in children {
            if deps.contains_key(child) && has_cycle(child, deps, visiting, visited) {
                return true;
            }
        }
    }
    visiting.remove(node);
    visited.insert(node.to_string());
    false
}

fn check_l3(f: &Framework, path: &str, out: &mut Vec<Issue>) {
    let t = GateTier::L3;
    let core: &Core = match &f.core {
        Some(c) => c,
        None => return, // L1 already reported
    };
    if f.status != FrameworkStatus::Active {
        return;
    }
    if !core.verdict.is_discovered_core() {
        out.push(issue(
            t,
            &f.id,
            path,
            format!(
                "active framework core verdict '{}' is not a discovered core",
                core.verdict.as_str_name()
            ),
        ));
    }
    if core.qualification.len() != 7 {
        out.push(issue(
            t,
            &f.id,
            path,
            format!(
                "core must record all 7 qualification tests, found {}",
                core.qualification.len()
            ),
        ));
    }
    let mut qual_numbers: BTreeSet<u32> = BTreeSet::new();
    let mut qual_evidence: BTreeSet<String> = BTreeSet::new();
    for q in &core.qualification {
        if q.number == 0 || q.number > 7 {
            out.push(issue(
                t,
                &f.id,
                path,
                "qualification test number must be 1..7",
            ));
        } else if !qual_numbers.insert(q.number) {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("duplicate qualification test number {}", q.number),
            ));
        }
        let ev = q.evidence.trim();
        if q.name.trim().is_empty() || q.pass_condition.trim().is_empty() || ev.is_empty() {
            out.push(issue(
                t,
                &f.id,
                path,
                "qualification test needs name, pass_condition, and evidence",
            ));
        } else if !qual_evidence.insert(ev.to_string()) {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("qualification test {} repeats identical evidence", q.number),
            ));
        }
    }
    let mut veto_names: BTreeSet<&str> = BTreeSet::new();
    for v in &core.veto_checks {
        veto_names.insert(v.name.as_str());
        if v.result == "triggered" && v.layer == "core" {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("core veto '{}' triggered on core layer", v.name),
            ));
        }
        if v.result.is_empty() || v.name.trim().is_empty() {
            out.push(issue(t, &f.id, path, "veto_check needs name and result"));
        }
    }
    for expected in ["stipulation", "replaceability", "contingency", "apparatus"] {
        if !veto_names.contains(expected) {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("core missing veto check '{expected}'"),
            ));
        }
    }
    let forbidden: BTreeSet<&str> = core.forbidden.iter().map(|s| s.as_str()).collect();
    for c in &f.instantiations {
        for g in &c.guides {
            check_guide_l3(f, g, path, &forbidden, out);
        }
    }
    for k in &f.knowledge {
        if k.quote.len() < 40 {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("knowledge '{}' quote shorter than 40 characters", k.id),
            ));
        }
        if k.locator.trim().is_empty() {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("knowledge '{}' has no locator", k.id),
            ));
        }
        if !k.url.is_empty() && k.retrieved_at.trim().is_empty() {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("knowledge '{}' has url but no retrieved_at", k.id),
            ));
        }
    }
}

fn check_guide_l3(
    f: &Framework,
    g: &Guide,
    path: &str,
    forbidden: &BTreeSet<&str>,
    out: &mut Vec<Issue>,
) {
    let t = GateTier::L3;
    if g.convention_class.trim().is_empty() {
        out.push(issue(
            t,
            &f.id,
            path,
            format!("guide '{}' has no convention_class", g.id),
        ));
    }
    if !forbidden.contains(g.cites_core_constraint.as_str()) {
        out.push(issue(
            t,
            &f.id,
            path,
            format!(
                "guide '{}' cites core constraint '{}' not in Core.forbidden",
                g.id, g.cites_core_constraint
            ),
        ));
    }
    if g.statement.trim().is_empty()
        || g.violation.trim().is_empty()
        || g.consequence.trim().is_empty()
    {
        out.push(issue(
            t,
            &f.id,
            path,
            format!(
                "guide '{}' needs statement, violation, and consequence",
                g.id
            ),
        ));
    }
    match &g.verify {
        Some(v) => {
            if v.form == VerifyForm::Unspecified {
                out.push(issue(
                    t,
                    &f.id,
                    path,
                    format!("guide '{}' verify form unspecified", g.id),
                ));
            }
            if v.criterion.trim().is_empty() || v.pass_condition.trim().is_empty() {
                out.push(issue(
                    t,
                    &f.id,
                    path,
                    format!("guide '{}' verify needs criterion and pass_condition", g.id),
                ));
            }
            if v.limit.trim().is_empty() {
                out.push(issue(
                    t,
                    &f.id,
                    path,
                    format!("guide '{}' verify declares no limit", g.id),
                ));
            }
        }
        None => out.push(issue(
            t,
            &f.id,
            path,
            format!("guide '{}' has no verify", g.id),
        )),
    }
    if g.out_of_scope.is_empty() {
        out.push(issue(
            t,
            &f.id,
            path,
            format!("guide '{}' declares no out_of_scope", g.id),
        ));
    }
    if g.citations.is_empty() {
        out.push(issue(
            t,
            &f.id,
            path,
            format!("guide '{}' has no citations", g.id),
        ));
    }
}

fn check_l4(f: &Framework, path: &str, out: &mut Vec<Issue>) {
    let t = GateTier::L4;
    if f.status != FrameworkStatus::Active {
        return;
    }
    let signals: Vec<&RouteSignal> = f.all_signals().into_iter().map(|(_, _, s)| s).collect();
    if signals.is_empty() {
        out.push(issue(
            t,
            &f.id,
            path,
            "active framework declares no route signals",
        ));
    }
    for s in &signals {
        if let Some(defect) = signal_defect(s) {
            out.push(issue(
                t,
                &f.id,
                path,
                format!("invalid route signal: {defect}"),
            ));
        }
    }
    // Every guide must be reachable through a route signal from its instantiation or framework.
    let fw_signals = !f.signals.is_empty();
    for c in &f.instantiations {
        for g in &c.guides {
            let reachable = fw_signals || !c.signals.is_empty() || !g.signals.is_empty();
            if !reachable {
                out.push(issue(
                    t,
                    &f.id,
                    path,
                    format!("guide '{}' has no route signal path", g.id),
                ));
            }
        }
    }
}

/// Validate a route signal carries the fields required by its detection kind.
pub fn signal_defect(s: &RouteSignal) -> Option<&'static str> {
    match s.detection {
        DetectionKind::Literal => {
            if s.token.trim().is_empty() {
                Some("LITERAL needs token")
            } else {
                None
            }
        }
        DetectionKind::Pattern => {
            if s.pattern.trim().is_empty() || !super::router::is_known_pattern(&s.pattern) {
                Some("PATTERN needs a known pattern name")
            } else {
                None
            }
        }
        DetectionKind::Cardinal => {
            if s.min_count == 0 || (s.token.is_empty() && s.pattern.is_empty()) {
                Some("CARDINAL needs min_count > 0 with a token or pattern")
            } else {
                None
            }
        }
        DetectionKind::Bite => {
            if s.bite_keyword.trim().is_empty() {
                Some("BITE needs bite_keyword")
            } else {
                None
            }
        }
        DetectionKind::Unspecified => Some("detection kind unspecified"),
    }
}
