//! Capability-only router: harness-invoked, stateless.
//!
//! The router skill holds ONLY a [`RouteIndex`] — one entry per framework with
//! its id and one-line capability. No signals, instantiations, guides, or
//! knowledge live in the router. The router skill selects relevant framework
//! ids from that index and hands them to the CLI; `load` returns the complete
//! unfiltered framework payload that the CLI delivers to the model. `check`
//! returns a binary constraint-bite verdict.

use super::generated::{
    CheckReport, ContingentInstantiation, Core, Framework, FrameworkStatus, Guide, LoadPayload,
    RouteIndex, RouteIndexEntry, RouteMatch, RouteReport,
};
use super::{
    CHECKREPORT_MAGIC, LOADPAYLOAD_MAGIC, ROUTEINDEX_MAGIC, ROUTEREPORT_MAGIC, ROUTE_BUDGET,
    SCHEMA_HASH,
};
use crate::error::Result;
use crate::sha256::sha256_hex;
use std::collections::BTreeSet;

/// Documented structural patterns. Unknown names match nothing (fail closed).
pub const PATTERN_HEX_COLOR: &str = "hex-color";
pub const PATTERN_OKLCH: &str = "oklch";
pub const PATTERN_RGB: &str = "rgb";
pub const PATTERN_INTERVAL_RATIO: &str = "interval-ratio";
pub const PATTERN_ADJACENCY: &str = "adjacency";
pub const PATTERN_PERCENTAGE: &str = "percentage";
pub const PATTERN_CURRENCY: &str = "currency";
pub const PATTERN_DURATION: &str = "duration";
pub const PATTERN_CSS_LENGTH: &str = "css-length";
pub const PATTERN_IMPORT: &str = "import";

pub fn is_known_pattern(pattern: &str) -> bool {
    matches!(
        pattern,
        PATTERN_HEX_COLOR
            | PATTERN_OKLCH
            | PATTERN_RGB
            | PATTERN_INTERVAL_RATIO
            | PATTERN_ADJACENCY
            | PATTERN_PERCENTAGE
            | PATTERN_CURRENCY
            | PATTERN_DURATION
            | PATTERN_CSS_LENGTH
            | PATTERN_IMPORT
    )
}

/// One-line capability of a framework: what it governs.
/// Uses the authored `capability` field; falls back to the first sentence of
/// the summary when absent so legacy packs still load.
pub fn capability(framework: &Framework) -> String {
    if !framework.capability.trim().is_empty() {
        return framework.capability.trim().to_string();
    }
    let text = if framework.summary.trim().is_empty() {
        framework
            .core
            .as_ref()
            .map(|c| c.conditional_statement.as_str())
            .unwrap_or("")
    } else {
        framework.summary.as_str()
    };
    text.lines().next().unwrap_or("").trim().to_string()
}

/// Build the capability-only router index from active frameworks.
/// No framework bodies, signals, instantiations, guides, or knowledge.
pub fn build_index(frameworks: &[Framework]) -> RouteIndex {
    let mut entries: Vec<RouteIndexEntry> = Vec::new();
    for f in frameworks {
        if f.status != FrameworkStatus::Active {
            continue;
        }
        entries.push(RouteIndexEntry {
            framework_id: f.id.clone(),
            capability: capability(f),
        });
    }
    entries.sort_by(|a, b| a.framework_id.cmp(&b.framework_id));
    let canonical = encode_index_body(&entries);
    RouteIndex {
        magic: ROUTEINDEX_MAGIC.to_string(),
        schema_hash: SCHEMA_HASH.to_string(),
        content_sha256: sha256_hex(&canonical),
        entry_count: entries.len() as u32,
        budget: ROUTE_BUDGET,
        entries,
    }
}

fn encode_index_body(entries: &[RouteIndexEntry]) -> Vec<u8> {
    let mut out = Vec::new();
    for e in entries {
        out.extend_from_slice(&e.encode_to_vec());
        out.push(0x1e); // record separator
    }
    out
}

/// Verify a router index envelope fails closed on magic, schema, or digest.
pub fn verify_index(index: &RouteIndex) -> Result<()> {
    if index.magic != ROUTEINDEX_MAGIC {
        return Err(crate::Error::Model(format!(
            "router index magic mismatch: expected '{ROUTEINDEX_MAGIC}', got '{}'",
            index.magic
        )));
    }
    if index.schema_hash != SCHEMA_HASH {
        return Err(crate::Error::Model(
            "router index schema_hash mismatch".into(),
        ));
    }
    let actual = sha256_hex(&encode_index_body(&index.entries));
    if actual != index.content_sha256 {
        return Err(crate::Error::Model(format!(
            "router index content_sha256 mismatch: expected {}, computed {actual}",
            index.content_sha256
        )));
    }
    Ok(())
}

/// Validate the router's selected framework ids against the capability index
/// and return the handoff [`RouteReport`]. Fails closed on any unknown id.
pub fn route(selected: &[String], index: &RouteIndex) -> Result<RouteReport> {
    verify_index(index)?;
    let known: std::collections::BTreeMap<&str, &str> = index
        .entries
        .iter()
        .map(|e| (e.framework_id.as_str(), e.capability.as_str()))
        .collect();
    let mut seen = BTreeSet::new();
    let mut matches = Vec::new();
    for id in selected {
        if !seen.insert(id.as_str()) {
            continue;
        }
        let capability = known.get(id.as_str()).ok_or_else(|| {
            crate::Error::Model(format!("router selected unknown framework '{id}'"))
        })?;
        matches.push(RouteMatch {
            framework_id: id.clone(),
            rank: (matches.len() + 1) as u32,
            capability: (*capability).to_string(),
        });
    }
    let mut truncated = false;
    if index.budget > 0 && matches.len() > index.budget as usize {
        matches.truncate(index.budget as usize);
        truncated = true;
    }
    Ok(RouteReport {
        magic: ROUTEREPORT_MAGIC.to_string(),
        scanned_entries: index.entry_count,
        budget: index.budget,
        match_count: matches.len() as u32,
        truncated,
        matches,
    })
}

/// Complete unfiltered framework payload for CLI delivery to the model:
/// core + scope + all instantiations + all guides.
pub fn load(framework: &Framework) -> LoadPayload {
    let mut core: Core = framework.core.clone().unwrap_or_default();
    // Qualification and veto records are build-time gate evidence, not runtime
    // payload. Strip them so load returns only the actionable core.
    core.qualification.clear();
    core.veto_checks.clear();
    // scope_marker is carried once at LoadPayload level; avoid duplicating it in core.
    core.scope_marker.clear();
    let scope_marker = framework
        .core
        .as_ref()
        .map(|c| c.scope_marker.clone())
        .unwrap_or_default();

    // Routing signals, guide citations (to undelivered knowledge), and per-guide
    // signals are build-time/gate metadata, not model-facing payload. Strip them.
    let insts: Vec<ContingentInstantiation> = framework
        .instantiations
        .iter()
        .map(|c| {
            let mut c = c.clone();
            c.signals.clear();
            c.guides.clear();
            c
        })
        .collect();

    let guides: Vec<Guide> = framework
        .instantiations
        .iter()
        .flat_map(|c| &c.guides)
        .map(|g| {
            let mut g = g.clone();
            g.signals.clear();
            g.citations.clear();
            g
        })
        .collect();

    LoadPayload {
        magic: LOADPAYLOAD_MAGIC.to_string(),
        framework_id: framework.id.clone(),
        core: Some(core),
        scope_marker,
        instantiations: insts,
        guides,
    }
}

/// Deterministic, built-in safe-Rust verifiers. A guide's `Verify.command`
/// selects one; unknown ids fail closed.
pub const VERIFIER_WCAG_CONTRAST: &str = "wcag-contrast-ratio";
pub const VERIFIER_HEX_GAMUT: &str = "hex-color-gamut";
pub const VERIFIER_BALANCED_DELIMITERS: &str = "balanced-delimiters";
pub const VERIFIER_ACYCLIC_ARROWS: &str = "acyclic-arrows";
/// `forbid-token:<token>` — fails if the whole-word token appears in the artifact.
pub const VERIFIER_FORBID_TOKEN_PREFIX: &str = "forbid-token:";
/// `require-token:<token>` — fails if the whole-word token is absent.
pub const VERIFIER_REQUIRE_TOKEN_PREFIX: &str = "require-token:";

/// Binary verdict on a convention's falsifiable criterion against `artifact`.
/// Pure safe Rust, deterministic; never guesses beyond declared `Verify`.
pub fn check(framework: &Framework, guide_id: &str, artifact: &str) -> Result<CheckReport> {
    let guide = framework
        .find_guide(guide_id)
        .ok_or_else(|| crate::Error::Model(format!("unknown guide '{guide_id}'")))?;
    let verify = guide
        .verify
        .as_ref()
        .ok_or_else(|| crate::Error::Model(format!("guide '{guide_id}' declares no verify")))?;
    let (pass, detail) = evaluate(
        verify.command.as_str(),
        verify.form,
        &verify.criterion,
        artifact,
    );
    Ok(CheckReport {
        magic: CHECKREPORT_MAGIC.to_string(),
        framework_id: framework.id.clone(),
        pass,
        verdict: if pass { "PASS" } else { "FAIL" }.to_string(),
        criterion: verify.criterion.clone(),
        detail,
    })
}

fn evaluate(
    command: &str,
    _form: super::VerifyForm,
    criterion: &str,
    artifact: &str,
) -> (bool, String) {
    match command {
        VERIFIER_WCAG_CONTRAST => {
            let colors = extract_hex_colors(artifact);
            if colors.len() < 2 {
                return (
                    false,
                    "fewer than two hex colours in artifact; cannot measure a pair".to_string(),
                );
            }
            let threshold = parse_threshold(criterion).unwrap_or(4.5);
            let fg = relative_luminance(&colors[0]);
            let bg = relative_luminance(&colors[1]);
            let hi = fg.max(bg);
            let lo = fg.min(bg);
            let ratio = (hi + 0.05) / (lo + 0.05);
            let pass = ratio >= threshold; // unrounded comparison
            (
                pass,
                format!(
                    "ratio={ratio:.6} threshold={threshold} pair={} on {}",
                    colors[0], colors[1]
                ),
            )
        }
        VERIFIER_HEX_GAMUT => {
            let colors = extract_hex_colors(artifact);
            let pass = !colors.is_empty();
            (pass, format!("valid hex colours={}", colors.len()))
        }
        VERIFIER_BALANCED_DELIMITERS => {
            let mut stack: Vec<u8> = Vec::new();
            let mut pass = true;
            for b in artifact.bytes() {
                match b {
                    b'(' | b'[' | b'{' => stack.push(b),
                    b')' => pass &= stack.pop() == Some(b'('),
                    b']' => pass &= stack.pop() == Some(b'['),
                    b'}' => pass &= stack.pop() == Some(b'{'),
                    _ => {}
                }
            }
            pass &= stack.is_empty();
            (
                pass,
                format!("balanced delimiters={}", if pass { "yes" } else { "no" }),
            )
        }
        VERIFIER_ACYCLIC_ARROWS => {
            let (acyclic, edges) = arrow_graph_is_acyclic(artifact);
            (
                acyclic,
                format!(
                    "arrow edges={edges} acyclic={}",
                    if acyclic { "yes" } else { "no" }
                ),
            )
        }
        other if other.starts_with(VERIFIER_FORBID_TOKEN_PREFIX) => {
            let token = &other[VERIFIER_FORBID_TOKEN_PREFIX.len()..];
            let hits = count_literal(&artifact.to_ascii_lowercase(), &token.to_ascii_lowercase());
            (
                hits == 0,
                format!("forbidden token '{token}' occurrences={hits}"),
            )
        }
        other if other.starts_with(VERIFIER_REQUIRE_TOKEN_PREFIX) => {
            let token = &other[VERIFIER_REQUIRE_TOKEN_PREFIX.len()..];
            let hits = count_literal(&artifact.to_ascii_lowercase(), &token.to_ascii_lowercase());
            (
                hits > 0,
                format!("required token '{token}' occurrences={hits}"),
            )
        }
        "" => (
            false,
            "verify declares no deterministic command".to_string(),
        ),
        other => (false, format!("unknown deterministic verifier '{other}'")),
    }
}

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

/// Check whether `A -> B` edges in `artifact` form a directed acyclic graph.
fn arrow_graph_is_acyclic(artifact: &str) -> (bool, usize) {
    let mut adjacency: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    let mut search = artifact;
    let mut edges = 0usize;
    while let Some(pos) = search.find("->") {
        let left = search[..pos].trim();
        let rest = search[pos + 2..].trim_start();
        let right_len = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .unwrap_or(rest.len());
        let right = rest[..right_len].trim();
        let l = left
            .rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        if !l.is_empty() && !right.is_empty() {
            adjacency
                .entry(l.to_string())
                .or_default()
                .push(right.to_string());
            edges += 1;
        }
        search = rest;
    }
    // Kahn's algorithm over the declared nodes.
    let mut nodes: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for (k, vs) in &adjacency {
        nodes.insert(k.clone());
        for v in vs {
            nodes.insert(v.clone());
        }
    }
    let mut indeg: std::collections::BTreeMap<String, usize> =
        nodes.iter().map(|n| (n.clone(), 0usize)).collect();
    for vs in adjacency.values() {
        for v in vs {
            *indeg.entry(v.clone()).or_insert(0) += 1;
        }
    }
    let mut queue: std::vec::Vec<String> = indeg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(n, _)| n.clone())
        .collect();
    let mut visited = 0usize;
    while let Some(n) = queue.pop() {
        visited += 1;
        if let Some(vs) = adjacency.get(&n) {
            for v in vs {
                let d = indeg.entry(v.clone()).or_insert(0);
                if *d > 0 {
                    *d -= 1;
                    if *d == 0 {
                        queue.push(v.clone());
                    }
                }
            }
        }
    }
    (visited == nodes.len(), edges)
}

/// Parse `>= <number>` from a criterion string, e.g. "contrast ratio >= 4.5:1".
fn parse_threshold(criterion: &str) -> Option<f64> {
    let idx = criterion.find(">=")?;
    let rest = criterion[idx + 2..].trim_start();
    let mut end = 0;
    for (i, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' {
            end = i + 1;
        } else {
            break;
        }
    }
    if end == 0 {
        None
    } else {
        rest[..end].parse::<f64>().ok()
    }
}

fn extract_hex_colors(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'#' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_hexdigit() {
            let mut n = 0usize;
            while i + 1 + n < bytes.len() && bytes[i + 1 + n].is_ascii_hexdigit() {
                n += 1;
            }
            if n == 3 || n == 6 {
                out.push(text[i..i + 1 + n].to_ascii_lowercase());
            }
            i += 1 + n;
            continue;
        }
        i += 1;
    }
    out
}

/// WCAG 2.2 relative luminance for `#rgb` or `#rrggbb`.
fn relative_luminance(hex: &str) -> f64 {
    let digits = hex.trim_start_matches('#');
    let (r, g, b) = if digits.len() == 3 {
        let r = u8::from_str_radix(&digits[0..1], 16).unwrap_or(0);
        let g = u8::from_str_radix(&digits[1..2], 16).unwrap_or(0);
        let b = u8::from_str_radix(&digits[2..3], 16).unwrap_or(0);
        (r * 17, g * 17, b * 17)
    } else if digits.len() == 6 {
        (
            u8::from_str_radix(&digits[0..2], 16).unwrap_or(0),
            u8::from_str_radix(&digits[2..4], 16).unwrap_or(0),
            u8::from_str_radix(&digits[4..6], 16).unwrap_or(0),
        )
    } else {
        (0, 0, 0)
    };
    let lin = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}
