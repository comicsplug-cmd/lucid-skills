//! Compact router: index only, harness-invoked, stateless, budget 3.
//!
//! The router skill holds ONLY a [`RouteIndex`] — one entry per framework with
//! its one-line core statement, bite keywords, instantiation ids, and route
//! signals. No framework body is loaded at route time. Routing fires on
//! substrate presence or named failure signatures, never on task framing.
//!
//! `route` returns a machine-readable [`RouteReport`] with at most
//! [`ROUTE_BUDGET`](super::ROUTE_BUDGET) matches, ranked deterministically.
//! `load` returns only the core + scope + selected convention; `check` returns a
//! binary constraint-bite verdict.

use super::generated::{
    CheckReport, ContingentInstantiation, Core, DetectionKind, Framework, FrameworkStatus, Guide,
    LoadPayload, RouteIndex, RouteIndexEntry, RouteMatch, RouteReport, RouteSignal,
};
use super::{
    CHECKREPORT_MAGIC, LOADPAYLOAD_MAGIC, ROUTEINDEX_MAGIC, ROUTEREPORT_MAGIC, ROUTE_BUDGET,
    SCHEMA_HASH,
};
use crate::error::Result;
use crate::sha256::sha256_hex;
use std::collections::BTreeMap;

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

/// Build the compact router index from active frameworks. Index only: no core
/// body, no instantiations beyond ids, no guides, no knowledge.
pub fn build_index(frameworks: &[Framework]) -> RouteIndex {
    let mut entries: Vec<RouteIndexEntry> = Vec::new();
    for f in frameworks {
        if f.status != FrameworkStatus::Active {
            continue;
        }
        let mut signals = Vec::new();
        let mut bite_keywords = std::collections::BTreeSet::new();
        for (_, _, s) in f.all_signals() {
            if !s.bite_keyword.is_empty() {
                bite_keywords.insert(s.bite_keyword.clone());
            }
            if !signals.iter().any(|x: &RouteSignal| x == s) {
                signals.push(s.clone());
            }
        }
        signals.sort_by(|a, b| {
            (
                a.detection.as_str_name(),
                &a.substrate,
                &a.token,
                &a.pattern,
                &a.bite_keyword,
            )
                .cmp(&(
                    b.detection.as_str_name(),
                    &b.substrate,
                    &b.token,
                    &b.pattern,
                    &b.bite_keyword,
                ))
        });
        let first_line = f
            .core
            .as_ref()
            .map(|c| {
                c.conditional_statement
                    .lines()
                    .next()
                    .unwrap_or("")
                    .to_string()
            })
            .unwrap_or_default();
        entries.push(RouteIndexEntry {
            framework_id: f.id.clone(),
            substrate: f.substrate,
            core_statement: first_line,
            bite_keywords: bite_keywords.into_iter().collect(),
            instantiation_ids: f.instantiations.iter().map(|c| c.id.clone()).collect(),
            signals,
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

/// Route `artifact` against the compact index. Returns at most `budget` ranked
/// framework ids and the signal that engaged each. No framework bodies loaded.
pub fn route(artifact: &str, index: &RouteIndex) -> Result<RouteReport> {
    verify_index(index)?;
    let lowered = artifact.to_ascii_lowercase();
    let mut scores: BTreeMap<String, (u32, String, String, DetectionKind)> = BTreeMap::new();

    for entry in &index.entries {
        let mut best: Option<(u32, String, String, DetectionKind)> = None;
        for signal in &entry.signals {
            let (count, matched_on, detection) = match_signal(&lowered, artifact, signal);
            if count == 0 {
                continue;
            }
            let min = signal.min_count.max(1) as usize;
            if count < min {
                continue;
            }
            let candidate = (
                count as u32,
                matched_on,
                signal.substrate.clone(),
                detection,
            );
            let better = match &best {
                None => true,
                Some(cur) => candidate.0 > cur.0,
            };
            if better {
                best = Some(candidate);
            }
        }
        if let Some(b) = best {
            scores.insert(entry.framework_id.clone(), b);
        }
    }

    // Rank by descending match count, then framework id for determinism.
    let mut ranked: Vec<(String, (u32, String, String, DetectionKind))> =
        scores.into_iter().collect();
    ranked.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then_with(|| a.0.cmp(&b.0)));

    let budget = if index.budget == 0 {
        ROUTE_BUDGET
    } else {
        index.budget
    };
    let truncated = ranked.len() > budget as usize;
    ranked.truncate(budget as usize);
    let matches: Vec<RouteMatch> = ranked
        .into_iter()
        .enumerate()
        .map(
            |(i, (framework_id, (_, matched_on, substrate, detection)))| RouteMatch {
                framework_id,
                rank: (i + 1) as u32,
                matched_on,
                substrate,
                detection,
            },
        )
        .collect();

    Ok(RouteReport {
        magic: ROUTEREPORT_MAGIC.to_string(),
        scanned_entries: index.entry_count,
        budget,
        match_count: matches.len() as u32,
        truncated,
        matches,
    })
}

/// Return `(count, matched_on, detection)` for one signal.
fn match_signal(lowered: &str, artifact: &str, s: &RouteSignal) -> (usize, String, DetectionKind) {
    let count = match s.detection {
        DetectionKind::Literal => count_literal(lowered, &s.token),
        DetectionKind::Pattern => count_pattern(artifact, &s.pattern),
        DetectionKind::Cardinal => {
            count_literal(lowered, &s.token).max(count_pattern(artifact, &s.pattern))
        }
        DetectionKind::Bite => {
            let key = s.bite_keyword.to_ascii_lowercase();
            if key.is_empty() {
                0
            } else {
                count_literal(lowered, &key)
            }
        }
        DetectionKind::Unspecified => 0,
    };
    let matched_on = if !s.bite_keyword.is_empty() && s.detection == DetectionKind::Bite {
        s.bite_keyword.clone()
    } else if s.token.is_empty() {
        s.pattern.clone()
    } else {
        s.token.clone()
    };
    (count, matched_on, s.detection)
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

fn count_pattern(text: &str, pattern: &str) -> usize {
    match pattern {
        PATTERN_HEX_COLOR => count_hex_colors(text),
        PATTERN_OKLCH => count_wrapped(text, "oklch"),
        PATTERN_RGB => count_wrapped(text, "rgb") + count_wrapped(text, "rgba"),
        PATTERN_INTERVAL_RATIO => count_interval_ratios(text),
        PATTERN_ADJACENCY => count_adjacency(text, "->") + count_adjacency(text, "--"),
        PATTERN_PERCENTAGE => count_percentages(text),
        PATTERN_CURRENCY => count_currency(text),
        PATTERN_DURATION => count_wrapped_unit(text, "ms") + count_wrapped_unit(text, "s"),
        PATTERN_CSS_LENGTH => count_wrapped_unit(text, "px") + count_wrapped_unit(text, "rem"),
        PATTERN_IMPORT => count_wrapped(text, "import") + count_adjacency(text, "->"),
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

fn count_hex_colors(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'#' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_hexdigit() {
            let mut n = 0usize;
            while i + 1 + n < bytes.len() && bytes[i + 1 + n].is_ascii_hexdigit() {
                n += 1;
            }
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
                    let right_is_minute = right.len() == 1 && right.starts_with('0');
                    if !right_is_minute
                        && ((left.len() <= 1 && right.len() <= 1)
                            || (left.len() == 2 && right.len() == 1))
                    {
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

fn count_adjacency(text: &str, marker: &str) -> usize {
    let mut count = 0usize;
    let mut search = text;
    while let Some(pos) = search.find(marker) {
        count += 1;
        search = &search[pos + marker.len()..];
    }
    count
}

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

fn count_currency(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 0usize;
    for i in 0..bytes.len() {
        if (bytes[i] == b'$' || bytes[i] == b'\xc2' || bytes[i] == b'\xe2')
            && i + 1 < bytes.len()
            && bytes[i + 1].is_ascii_digit()
        {
            count += 1;
        }
        if bytes[i].is_ascii_digit() && i + 3 < bytes.len() {
            let win = &text[i..i + 4];
            if win.ends_with(" USD") || win.ends_with(" EUR") || win.ends_with(" CNY") {
                count += 1;
            }
        }
    }
    count
}

fn count_wrapped_unit(text: &str, unit: &str) -> usize {
    let bytes = text.as_bytes();
    let ub = unit.as_bytes();
    let mut count = 0usize;
    for i in 0..bytes.len() {
        if i > 0
            && bytes[i - 1].is_ascii_digit()
            && i + ub.len() <= bytes.len()
            && &bytes[i..i + ub.len()] == ub
        {
            let after_ok = i + ub.len() == bytes.len() || !is_word_char(bytes[i + ub.len()]);
            if after_ok {
                count += 1;
            }
        }
    }
    count
}

/// Load only the core + scope marker + selected instantiations/conventions.
pub fn load(
    framework: &Framework,
    instantiation: Option<&str>,
    guide: Option<&str>,
) -> LoadPayload {
    let mut core: Core = framework.core.clone().unwrap_or_default();
    // Qualification and veto records are build-time gate evidence, not runtime
    // payload. Strip them so load returns only the actionable core.
    core.qualification.clear();
    core.veto_checks.clear();
    let scope_marker = framework
        .instantiations
        .iter()
        .find(|c| instantiation == Some(c.id.as_str()))
        .map(|c| c.scope_marker.clone())
        .unwrap_or_else(|| core.scope_marker.clone());

    let insts: Vec<ContingentInstantiation> = framework
        .instantiations
        .iter()
        .filter(|c| instantiation.map(|id| c.id == id).unwrap_or(true))
        .map(|c| ContingentInstantiation {
            guides: Vec::new(),
            ..c.clone()
        })
        .collect();

    let guides: Vec<Guide> = framework
        .instantiations
        .iter()
        .filter(|c| instantiation.map(|id| c.id == id).unwrap_or(true))
        .flat_map(|c| &c.guides)
        .filter(|g| guide.map(|gid| g.id == gid).unwrap_or(true))
        .cloned()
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
            let hits = count_literal(&artifact.to_ascii_lowercase(), token);
            (
                hits == 0,
                format!("forbidden token '{token}' occurrences={hits}"),
            )
        }
        other if other.starts_with(VERIFIER_REQUIRE_TOKEN_PREFIX) => {
            let token = &other[VERIFIER_REQUIRE_TOKEN_PREFIX.len()..];
            let hits = count_literal(&artifact.to_ascii_lowercase(), token);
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
