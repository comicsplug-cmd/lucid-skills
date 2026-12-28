//! Two-stage substrate binder.
//!
//! Stage 1 scans a compiled [`SubstrateIndex`] — tokens and patterns only, never
//! guide bodies — against candidate output. Stage 2 loads and evaluates only the
//! frameworks stage 1 flagged. Scan cost therefore stays flat with framework
//! count: the index is one flat, deterministically ordered row set.
//!
//! Binding is on substrate presence, not task intent. If an artifact contains
//! the substrate, the framework engages; there is no framing that opts out.

use super::generated::{
    BindLevel, BindMatch, BindReport, Component, DetectionKind, Framework, IndexEntry,
    SubstrateIndex, VerifyForm,
};
use crate::error::{Error, Result};
use std::collections::BTreeMap;

/// Build the stage-1 index from a framework's declared triggers. Rows are sorted
/// by `(framework, component, guide, substrate, token)` so two builds of the same
/// corpus produce byte-identical packs.
pub fn build_index(framework: &Framework) -> SubstrateIndex {
    let mut entries: Vec<IndexEntry> = Vec::new();
    for (component_id, guide_id, trigger) in framework.all_triggers() {
        entries.push(IndexEntry {
            framework_id: framework.id.clone(),
            component_id,
            substrate: trigger.substrate.clone(),
            detection: trigger.detection,
            token: trigger.token.clone(),
            pattern: trigger.pattern.clone(),
            min_count: trigger.min_count.max(1),
            guide_id,
        });
    }
    entries.sort_by(|a, b| {
        (
            &a.framework_id,
            &a.component_id,
            &a.guide_id,
            &a.substrate,
            &a.token,
            &a.pattern,
        )
            .cmp(&(
                &b.framework_id,
                &b.component_id,
                &b.guide_id,
                &b.substrate,
                &b.token,
                &b.pattern,
            ))
    });
    SubstrateIndex {
        entry_count: entries.len() as u32,
        framework_count: 1,
        content_sha256: String::new(),
        entries,
    }
}

/// Merge per-framework indexes into one corpus index, in deterministic order.
pub fn merge_index(indexes: &[SubstrateIndex]) -> SubstrateIndex {
    let mut entries: Vec<IndexEntry> = Vec::new();
    let mut frameworks: Vec<String> = Vec::new();
    for idx in indexes {
        for e in &idx.entries {
            if !frameworks.iter().any(|f| f == &e.framework_id) {
                frameworks.push(e.framework_id.clone());
            }
            entries.push(e.clone());
        }
    }
    entries.sort_by(|a, b| {
        (
            &a.framework_id,
            &a.component_id,
            &a.guide_id,
            &a.substrate,
            &a.token,
            &a.pattern,
        )
            .cmp(&(
                &b.framework_id,
                &b.component_id,
                &b.guide_id,
                &b.substrate,
                &b.token,
                &b.pattern,
            ))
    });
    frameworks.sort();
    SubstrateIndex {
        entry_count: entries.len() as u32,
        framework_count: frameworks.len() as u32,
        content_sha256: String::new(),
        entries,
    }
}

/// A token or pattern that matched candidate output, with the count observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub substrate: String,
    pub matched_on: String,
    pub count: usize,
}

/// Stage 1: scan `text` against the index. Returns one [`Match`] per index row
/// that engaged. No guide body is loaded at this stage.
pub fn scan(text: &str, index: &SubstrateIndex) -> Vec<Match> {
    let lowered = text.to_ascii_lowercase();
    let mut out = Vec::new();
    for entry in &index.entries {
        let count = match entry.detection {
            DetectionKind::Literal => count_literal(&lowered, &entry.token),
            DetectionKind::Pattern => count_pattern(text, &entry.pattern),
            // Cardinal detection counts whichever of token or pattern is set;
            // a row with neither is a gate defect and matches nothing here.
            DetectionKind::Cardinal => {
                let by_token = count_literal(&lowered, &entry.token);
                let by_pattern = count_pattern(text, &entry.pattern);
                by_token.max(by_pattern)
            }
            DetectionKind::Unspecified => 0,
        };
        if count >= entry.min_count as usize && count > 0 {
            out.push(Match {
                substrate: entry.substrate.clone(),
                matched_on: if entry.token.is_empty() {
                    entry.pattern.clone()
                } else {
                    entry.token.clone()
                },
                count,
            });
        }
    }
    out
}

/// Count case-insensitive whole-word occurrences of `token` in `lowered`.
/// Word boundaries stop `in` from matching inside `integer` and `ratio` from
/// matching inside `ratios`, which would engage frameworks spuriously.
fn count_literal(lowered: &str, token: &str) -> usize {
    if token.is_empty() {
        return 0;
    }
    let mut count = 0usize;
    let mut start = 0usize;
    while let Some(rel) = lowered[start..].find(token) {
        let at = start + rel;
        let end = at + token.len();
        let before_ok = at == 0 || !is_word_char(lowered.as_bytes()[at - 1]);
        let after_ok = end >= lowered.len() || !is_word_char(lowered.as_bytes()[end]);
        if before_ok && after_ok {
            count += 1;
        }
        start = at + token.len().max(1);
    }
    count
}

fn is_word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Count occurrences of a documented structural pattern.
///
/// Patterns are named, not raw regex: the binder recognises a fixed set of
/// structural shapes so a hex colour, an interval ratio, or an adjacency graph
/// engages its framework even when the prose never names it. Unknown pattern
/// names match nothing, which fails closed.
pub const PATTERN_HEX_COLOR: &str = "hex-color";
pub const PATTERN_OKLCH: &str = "oklch";
pub const PATTERN_RGB: &str = "rgb";
pub const PATTERN_INTERVAL_RATIO: &str = "interval-ratio";
pub const PATTERN_ADJACENCY: &str = "adjacency";
pub const PATTERN_PERCENTAGE: &str = "percentage";

pub fn count_pattern(text: &str, pattern: &str) -> usize {
    match pattern {
        PATTERN_HEX_COLOR => count_hex_colors(text),
        PATTERN_OKLCH => count_wrapped(text, "oklch"),
        PATTERN_RGB => count_wrapped(text, "rgb") + count_wrapped(text, "rgba"),
        PATTERN_INTERVAL_RATIO => count_interval_ratios(text),
        PATTERN_ADJACENCY => count_adjacency(text),
        PATTERN_PERCENTAGE => count_percentages(text),
        _ => 0,
    }
}

fn count_wrapped(text: &str, func: &str) -> usize {
    let lowered = text.to_ascii_lowercase();
    let mut count = 0usize;
    let mut start = 0usize;
    while let Some(rel) = lowered[start..].find(func) {
        let at = start + rel;
        if lowered[at..].starts_with(&format!("{func}(")) {
            count += 1;
        }
        start = at + func.len();
    }
    count
}

/// Count `#rrggbb` and `#rgb` literals.
fn count_hex_colors(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'#' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_hexdigit() {
            // `n` counts hex digits after the '#'.
            let mut n = 0usize;
            while i + 1 + n < bytes.len() && bytes[i + 1 + n].is_ascii_hexdigit() {
                n += 1;
            }
            // 3 or 6 hex digits is a colour literal; longer runs are not.
            if n == 3 || n == 6 {
                count += 1;
            }
            i += 1 + n;
            continue;
        }
        i += 1;
    }
    count
}

/// Count interval ratios written as `a:b` with small integers (3:2, 4:3, 16:9).
fn count_interval_ratios(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let mut j = i;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b':' {
                let mut k = j + 1;
                while k < bytes.len() && bytes[k].is_ascii_digit() {
                    k += 1;
                }
                if k > j + 1 {
                    let left = &text[i..j];
                    let right = &text[j + 1..k];
                    // Musical intervals are small ratios: both sides single digit
                    // (3:2, 4:3, 1:2) or a two-digit left with a single-digit
                    // right (16:9). Time-of-day values carry a two-digit hour and
                    // a two-digit minute, so 12:30 is rejected. A trailing zero on
                    // the right is a minute marker, not a ratio term, so 22:0 does
                    // not count either.
                    let right_is_minute = right.len() == 1 && right.starts_with('0');
                    if left.len() <= 1 && right.len() <= 1 && !right_is_minute {
                        count += 1;
                        i = k;
                        continue;
                    }
                    if left.len() == 2 && right.len() == 1 && !right_is_minute {
                        count += 1;
                        i = k;
                        continue;
                    }
                }
                i = k;
                continue;
            }
            i = j;
            continue;
        }
        i += 1;
    }
    count
}

/// Count adjacency notation: `A -> B`, `A -> B -> C`, or `A -- B`.
fn count_adjacency(text: &str) -> usize {
    let mut count = 0usize;
    let mut search = text;
    while let Some(pos) = search.find("->") {
        count += 1;
        search = &search[pos + 2..];
    }
    let mut search = text;
    while let Some(pos) = search.find("--") {
        count += 1;
        search = &search[pos + 2..];
    }
    count
}

/// Count percentage literals such as `45%`.
fn count_percentages(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 0usize;
    for i in 0..bytes.len() {
        if bytes[i] == b'%' && i > 0 && bytes[i - 1].is_ascii_digit() {
            count += 1;
        }
    }
    count
}

/// A guide confirmed as engaged, with the matches that confirmed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Engagement {
    pub component_id: String,
    pub guide_id: String,
    pub substrate: String,
    pub matched_on: String,
    /// Obligations the guide binds once engaged.
    pub obligations: Vec<String>,
}

/// Stage 2: confirm engagement by checking that the substrate a match names is
/// actually declared by a guide in the framework, and collect the obligations
/// that guide binds. Only frameworks with at least one stage-1 match are loaded.
pub fn confirm(framework: &Framework, matches: &[Match]) -> Vec<Engagement> {
    if matches.is_empty() {
        return Vec::new();
    }
    let substrates: std::collections::BTreeSet<&str> =
        matches.iter().map(|m| m.substrate.as_str()).collect();
    let matched: BTreeMap<&str, &str> = matches
        .iter()
        .map(|m| (m.substrate.as_str(), m.matched_on.as_str()))
        .collect();

    // A guide engages once, not once per matching trigger. Several triggers on one
    // guide may match the same input; emitting one engagement per trigger would
    // report the same obligations two or three times and inflate loaded_guides.
    let mut out = Vec::new();
    for component in &framework.components {
        for guide in &component.guides {
            let mut engaged_trigger: Option<(&str, &str)> = None;
            for trigger in &guide.triggers {
                if !substrates.contains(trigger.substrate.as_str()) {
                    continue;
                }
                let matched_on = matched
                    .get(trigger.substrate.as_str())
                    .copied()
                    .unwrap_or_default();
                engaged_trigger = Some((trigger.substrate.as_str(), matched_on));
                break;
            }
            if let Some((substrate, matched_on)) = engaged_trigger {
                out.push(Engagement {
                    component_id: component.id.clone(),
                    guide_id: guide.id.clone(),
                    substrate: substrate.to_string(),
                    matched_on: matched_on.to_string(),
                    obligations: guide.obligations.iter().map(|o| o.id.clone()).collect(),
                });
            }
        }
    }
    out.sort_by(|a, b| (&a.guide_id, &a.substrate).cmp(&(&b.guide_id, &b.substrate)));
    out
}

/// Framework ids adjacent to an engaged framework. Reported as advisory hints;
/// never loaded automatically, so cross-framework awareness costs no credits.
pub fn adjacent_frameworks(framework: &Framework, engaged: &[Engagement]) -> Vec<String> {
    if engaged.is_empty() {
        return Vec::new();
    }
    let engaged_substrates: std::collections::BTreeSet<&str> =
        engaged.iter().map(|e| e.substrate.as_str()).collect();
    let mut out: Vec<String> = Vec::new();
    for adj in &framework.adjacencies {
        if !engaged_substrates.contains(adj.shared_substrate.as_str()) {
            continue;
        }
        if !out.contains(&adj.framework_id) {
            out.push(adj.framework_id.clone());
        }
    }
    out.sort();
    out
}

/// Run the full bind pipeline over one framework. Returns the report the CLI
/// prints, plus the guide bodies that stage 2 actually had to load.
pub fn bind(framework: &Framework, text: &str, index: &SubstrateIndex) -> BindReport {
    let matches = scan(text, index);
    // Stage 1 flagged this framework; candidates are the framework ids whose
    // substrate rows matched. A single-framework scan yields at most one.
    let candidates: Vec<String> = if matches.is_empty() {
        Vec::new()
    } else {
        vec![framework.id.clone()]
    };
    if matches.is_empty() {
        return BindReport {
            level: BindLevel::None,
            matches: Vec::new(),
            candidate_frameworks: Vec::new(),
            adjacent_frameworks: Vec::new(),
            scanned_tokens: index.entry_count,
            loaded_guides: 0,
        };
    }
    let engaged = confirm(framework, &matches);
    let matches_out: Vec<BindMatch> = engaged
        .iter()
        .flat_map(|e| {
            if e.obligations.is_empty() {
                vec![BindMatch {
                    framework_id: framework.id.clone(),
                    component_id: e.component_id.clone(),
                    guide_id: e.guide_id.clone(),
                    substrate: e.substrate.clone(),
                    obligation_id: String::new(),
                    matched_on: e.matched_on.clone(),
                }]
            } else {
                e.obligations
                    .iter()
                    .map(|oid| BindMatch {
                        framework_id: framework.id.clone(),
                        component_id: e.component_id.clone(),
                        guide_id: e.guide_id.clone(),
                        substrate: e.substrate.clone(),
                        obligation_id: oid.clone(),
                        matched_on: e.matched_on.clone(),
                    })
                    .collect::<Vec<_>>()
            }
        })
        .collect();
    let distinct_guides = {
        let mut v: std::collections::BTreeSet<&str> =
            engaged.iter().map(|e| e.guide_id.as_str()).collect();
        v.remove("");
        v.len() as u32
    };
    BindReport {
        level: if engaged.is_empty() {
            BindLevel::Candidate
        } else {
            BindLevel::Engaged
        },
        matches: matches_out,
        candidate_frameworks: candidates,
        adjacent_frameworks: adjacent_frameworks(framework, &engaged),
        scanned_tokens: index.entry_count,
        loaded_guides: distinct_guides,
    }
}

/// Verify that an index row's detection is usable. A `LITERAL` row with no token
/// or a `PATTERN` row with no pattern can never match and would silently drop a
/// framework from binding, so the gate rejects it.
pub fn trigger_defect(trigger: &super::generated::SubstrateTrigger) -> Option<String> {
    if trigger.substrate.trim().is_empty() {
        return Some("substrate trigger names no substrate".into());
    }
    match trigger.detection {
        DetectionKind::Unspecified => Some("substrate trigger declares no detection kind".into()),
        DetectionKind::Literal if trigger.token.trim().is_empty() => {
            Some("literal trigger declares no token".into())
        }
        DetectionKind::Pattern if trigger.pattern.trim().is_empty() => {
            Some("pattern trigger declares no pattern".into())
        }
        DetectionKind::Pattern if !is_known_pattern(&trigger.pattern) => Some(format!(
            "pattern '{}' is not a recognised structural pattern",
            trigger.pattern
        )),
        DetectionKind::Cardinal
            if trigger.token.trim().is_empty() && trigger.pattern.trim().is_empty() =>
        {
            Some("cardinal trigger declares nothing to count".into())
        }
        _ => None,
    }
}

pub fn is_known_pattern(pattern: &str) -> bool {
    matches!(
        pattern,
        PATTERN_HEX_COLOR
            | PATTERN_OKLCH
            | PATTERN_RGB
            | PATTERN_INTERVAL_RATIO
            | PATTERN_ADJACENCY
            | PATTERN_PERCENTAGE
    )
}

/// Every verification form the schema allows, for gate reporting.
pub const VERIFY_FORMS: [VerifyForm; 3] = [
    VerifyForm::Numeric,
    VerifyForm::Structural,
    VerifyForm::Categorical,
];

/// Convenience for callers that only have a framework and want its index.
pub fn index_for(framework: &Framework) -> Result<SubstrateIndex> {
    if framework.id.trim().is_empty() {
        return Err(Error::Model("framework declares no id".into()));
    }
    let mut idx = build_index(framework);
    if idx.entries.is_empty() {
        return Err(Error::Model(format!(
            "framework '{}' declares no substrate triggers",
            framework.id
        )));
    }
    let mut payload = Vec::new();
    for e in &idx.entries {
        payload.extend_from_slice(&e.encode_to_vec());
    }
    idx.content_sha256 = crate::sha256::sha256_hex(&payload);
    Ok(idx)
}

/// Count guides that carry at least one obligation. Used by the gate to report
/// corpus coverage without loading bodies into the binder hot path.
pub fn obligation_coverage(framework: &Framework) -> (usize, usize) {
    let mut total = 0usize;
    let mut covered = 0usize;
    for c in &framework.components {
        for g in &c.guides {
            total += 1;
            if !g.obligations.is_empty() {
                covered += 1;
            }
        }
    }
    (covered, total)
}

/// Components referenced by `depends_on` that do not exist in the framework.
pub fn dangling_component_refs(framework: &Framework) -> Vec<String> {
    let mut out = Vec::new();
    for c in &framework.components {
        for dep in &c.depends_on {
            if framework.component(dep).is_none() {
                out.push(format!(
                    "{}/{} depends on missing component '{dep}'",
                    c.id, framework.id
                ));
            }
        }
    }
    out
}

/// Helper for gates: the first component a framework should enter at.
pub fn entry_component(framework: &Framework) -> Option<&Component> {
    framework.components.first()
}
