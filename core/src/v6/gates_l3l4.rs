//! v6 L3 (provenance and content substance) and L4 (behavioral and routing
//! evals) gates — SYSTEM.md section 6. Mandatory for `active` domains; explicit
//! `--tier L3` / `--tier L4` also evaluates `draft` domains to show readiness.

use super::checks::{contains_banned_word, is_banned_boilerplate};
use super::gate::{GateIssue, GateTier};
use super::generated::{ArtifactKind, Domain, DomainStatus, SourceKind, TaskEvalReport};
use super::search::{search_grouped, stem, SearchOptions};
use super::store::{load_routing_suite, sorted_files};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Minimum Top-5 positive guide hit rate required by L4.1 (documented threshold).
pub const L4_MIN_TOP5_HIT_RATE: f64 = 0.80;
/// Maximum allowed Jaccard similarity between law/why/how/break-condition (L3.4).
const L3_MAX_FIELD_SIMILARITY: f64 = 0.65;

fn jaccard(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let inter = a.intersection(b).count() as f64;
    let union = a.union(b).count() as f64;
    if union == 0.0 {
        0.0
    } else {
        inter / union
    }
}

fn tokset(s: &str) -> BTreeSet<String> {
    s.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| stem(&w.to_ascii_lowercase()))
        .collect()
}

pub fn valid_iso_date(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        return false;
    }
    let year: u32 = s[0..4].parse().unwrap_or(0);
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    if year == 0 || !(1..=12).contains(&month) {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        _ => 28,
    };
    (1..=max_day).contains(&day)
}

fn strip_html_words_and_blocks(raw: &str) -> (usize, usize) {
    let mut text = String::with_capacity(raw.len());
    let mut in_tag = false;
    let mut block_markers = 0usize;
    for ch in raw.chars() {
        match ch {
            '<' => {
                in_tag = true;
                text.push(' ');
            }
            '>' => in_tag = false,
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    let lower = raw.to_ascii_lowercase();
    for tag in ["<p", "<li", "<tr", "<section", "<article", "<pre"] {
        block_markers += lower.matches(tag).count();
    }
    let words = text
        .split_whitespace()
        .filter(|w| w.chars().any(|c| c.is_ascii_alphanumeric()))
        .count();
    (words, block_markers)
}

fn is_self_negating_break(condition: &str) -> bool {
    let lower = condition.to_ascii_lowercase();
    [
        "never break",
        "must not break",
        "do not break this",
        "never allow breaking",
        "forbidden to break",
    ]
    .iter()
    .any(|p| lower.contains(p))
}

fn artifact_substance_issue(
    kind: ArtifactKind,
    label: &str,
    language: &str,
    body: &str,
) -> Option<String> {
    let trimmed = body.trim();
    if label.trim().is_empty() {
        return Some("artifact label is empty".into());
    }
    if trimmed.is_empty() {
        return Some("artifact body is empty".into());
    }
    if trimmed == label.trim() {
        return Some("artifact body merely repeats its label (tautology)".into());
    }
    let lines: Vec<&str> = trimmed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if lines.len() == 1 {
        let line = lines[0];
        let word_count = line.split_whitespace().count();
        if line.contains("is_empty()")
            || line.contains("assert!(")
            || line.contains("assert_eq!(")
            || (line.len() < 20 && (line.contains("!=") || line.contains("==")))
            || word_count <= 3
        {
            return Some(
                "single-line tautological predicate passed off as an artifact example".into(),
            );
        }
    }
    let lower = trimmed.to_ascii_lowercase();
    for marker in [
        "todo!()",
        "unimplemented!()",
        "// placeholder",
        "// stub",
        "pass # stub",
    ] {
        if lower.contains(marker) {
            return Some(format!("artifact contains placeholder marker '{marker}'"));
        }
    }

    match kind {
        ArtifactKind::Code => {
            if language.trim().is_empty() {
                return Some("CODE artifact is missing its language tag".into());
            }
            if trimmed.len() < 20 {
                return Some("CODE artifact is too short to contain real logic".into());
            }
            let logic_tokens = [
                "fn ", "def ", "function", "if ", "for ", "while ", "return", "let ", "const ",
                "match ", "switch ", "class ", "impl ", "->", "=>",
            ];
            if !logic_tokens.iter().any(|t| trimmed.contains(t)) {
                return Some(
                    "CODE artifact contains no control flow, function, or binding logic".into(),
                );
            }
        }
        ArtifactKind::Specimen | ArtifactKind::WorkedExample => {
            let words = trimmed.split_whitespace().count();
            let has_before_after = lower.contains("before") && lower.contains("after");
            let has_transform = trimmed.contains("->") || trimmed.contains('→');
            let has_annotation =
                trimmed.contains("//") || trimmed.contains("/*") || trimmed.contains("note:");
            if words < 12 || !(has_before_after || has_transform || has_annotation) {
                return Some(
                    "specimen/worked-example lacks concrete before/after or annotated content"
                        .into(),
                );
            }
        }
        _ => {}
    }
    None
}

/// L3 checks on one domain. When `force` is false, only `active` domains are gated.
pub fn check_l3_model(d: &Domain, domain_dir: Option<&Path>, force: bool) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    if !force && d.status != DomainStatus::Active {
        return issues;
    }
    let dpath = format!("Domains/{}", d.id);
    let mut src_map = BTreeMap::new();
    for s in d.standards.iter().chain(&d.practitioner_notes) {
        src_map.insert(s.id.as_str(), s);
        if s.id.starts_with("example-") {
            issues.push(GateIssue::new(
                GateTier::L3,
                &dpath,
                format!(
                    "source id '{}' uses banned 'example-' prefix in an active domain",
                    s.id
                ),
            ));
        }
        if s.kind == SourceKind::Synthesis {
            if !s.title.to_ascii_lowercase().contains("synthesis") || s.quote.trim().is_empty() {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    format!("{dpath}/source {}", s.id),
                    "SYNTHESIS source must state it is a domain synthesis in title and hold non-empty synthesis statement in quote",
                ));
            }
        } else if s.kind.is_external() {
            if s.quote.trim().chars().count() < 40 {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    format!("{dpath}/source {}", s.id),
                    format!(
                        "external source quote must be verbatim and >= 40 characters (has {})",
                        s.quote.trim().chars().count()
                    ),
                ));
            }
            if s.locator.trim().is_empty() {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    format!("{dpath}/source {}", s.id),
                    "source locator is empty",
                ));
            }
            if !s.url.trim().is_empty() && !valid_iso_date(s.retrieved_at.trim()) {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    format!("{dpath}/source {}", s.id),
                    format!(
                        "URL source needs valid ISO retrieved_at YYYY-MM-DD (got '{}')",
                        s.retrieved_at
                    ),
                ));
            }
        }

        // L3.2 local HTML/asset files must be substantive, not title-only stubs.
        if !s.path.trim().is_empty() {
            if let Some(dir) = domain_dir {
                let fp = dir.join(&s.path);
                if let Ok(bytes) = fs::read(&fp) {
                    let is_html = s.path.to_ascii_lowercase().ends_with(".html");
                    let is_asset = s.path.replace('\\', "/").starts_with("Assets/");
                    if is_html || is_asset {
                        let text = String::from_utf8_lossy(&bytes);
                        let (words, blocks) = strip_html_words_and_blocks(&text);
                        let substantive = bytes.len() >= 1024 || (words >= 50 && blocks >= 2);
                        if !substantive {
                            issues.push(GateIssue::new(
                                GateTier::L3,
                                format!("{dpath}/{} (L3.2)", s.path),
                                format!(
                                    "local HTML/asset source is a stub ({} bytes, {words} words, {blocks} content blocks; need >= 1024 bytes or >= 50 words across >= 2 blocks)",
                                    bytes.len()
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }

    // L3.7 domain-level boilerplate check.
    if is_banned_boilerplate(&d.workflow) || is_banned_boilerplate(&d.precedence) {
        issues.push(GateIssue::new(
            GateTier::L3,
            format!("{dpath}/DOMAIN.textproto"),
            "domain workflow/precedence contains global anti-default preamble boilerplate",
        ));
    }

    // Track relevance strings per source_id across principles (L3.3).
    let mut relevance_by_source: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();

    for c in &d.components {
        for p in &c.principles {
            let ppath = format!("{dpath}/{}/Principles/{}", c.id, p.id);
            // L3.4 required scalars and pairwise paraphrase similarity.
            for (field, val) in [
                ("law", &p.law),
                ("why", &p.why),
                ("how", &p.how),
                ("scope", &p.scope),
            ] {
                if val.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &ppath,
                        format!("{field} must be non-empty"),
                    ));
                }
            }
            if p.break_allowed != p.deliberate_break.is_some() {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    &ppath,
                    "break_allowed == false iff deliberate_break is absent (mismatch)",
                ));
            }
            let mut compare_fields = vec![
                ("law", p.law.as_str()),
                ("why", p.why.as_str()),
                ("how", p.how.as_str()),
            ];
            if let Some(br) = &p.deliberate_break {
                for (fname, val) in [
                    ("condition", &br.condition),
                    ("justification", &br.justification),
                    ("cost_or_risk", &br.cost_or_risk),
                ] {
                    if val.trim().is_empty() {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &ppath,
                            format!("deliberate_break.{fname} must be non-empty"),
                        ));
                    }
                }
                compare_fields.push(("deliberate_break.condition", br.condition.as_str()));
                if is_self_negating_break(&br.condition) {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &ppath,
                        "deliberate_break condition is self-negating",
                    ));
                }
            }
            for i in 0..compare_fields.len() {
                for j in (i + 1)..compare_fields.len() {
                    let sim = jaccard(&tokset(compare_fields[i].1), &tokset(compare_fields[j].1));
                    if sim >= L3_MAX_FIELD_SIMILARITY {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &ppath,
                            format!(
                                "{} and {} paraphrase too closely (Jaccard {sim:.2} >= {L3_MAX_FIELD_SIMILARITY})",
                                compare_fields[i].0, compare_fields[j].0
                            ),
                        ));
                    }
                }
            }

            // L3.1 external evidence per principle or reviewed synthesis justification.
            let has_external = p.evidence.iter().any(|ev| {
                src_map
                    .get(ev.source_id.as_str())
                    .map(|s| s.kind.is_external())
                    .unwrap_or(false)
            });
            let has_reviewed_synthesis = p.evidence.iter().any(|ev| {
                src_map
                    .get(ev.source_id.as_str())
                    .map(|s| {
                        s.kind == SourceKind::Synthesis
                            && !ev.relevance.trim().is_empty()
                            && s.quote.trim().chars().count() >= 40
                    })
                    .unwrap_or(false)
            });
            if !has_external && !has_reviewed_synthesis {
                issues.push(GateIssue::new(
                    GateTier::L3,
                    &ppath,
                    "principle has no external source in evidence and no explicit reviewed synthesis justification",
                ));
            }

            // L3.3 relevance non-empty and distinct across sibling principles citing same source.
            for ev in &p.evidence {
                if ev.relevance.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &ppath,
                        format!("evidence relevance for '{}' is empty", ev.source_id),
                    ));
                } else {
                    let entries = relevance_by_source.entry(ev.source_id.clone()).or_default();
                    for (other_pid, other_rel) in entries.iter() {
                        if other_pid != &p.id && other_rel.trim() == ev.relevance.trim() {
                            issues.push(GateIssue::new(
                                GateTier::L3,
                                &ppath,
                                format!(
                                    "evidence relevance for source '{}' is identical to sibling principle '{}' (must state principle-specific mechanism)",
                                    ev.source_id, other_pid
                                ),
                            ));
                        }
                    }
                    entries.push((p.id.clone(), ev.relevance.trim().to_string()));
                }
            }

            // L3.5 and L3.6 and L3.7 on every guide.
            for g in &p.guides {
                let gpath = format!("{ppath}/Guides/{}.textproto", g.id);
                if g.when.trim().is_empty() || g.when_not.trim().is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        "guide when and when_not must be non-empty",
                    ));
                }
                if g.steps.is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        "guide steps must be non-empty",
                    ));
                }
                for s in &g.steps {
                    if s.instruction.trim().is_empty() || s.expected.trim().is_empty() {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &gpath,
                            "every step needs non-empty instruction and expected result",
                        ));
                    }
                    if let Some(word) = contains_banned_word(&s.instruction) {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &gpath,
                            format!(
                                "step instruction contains ASD-STE100 banned filler word '{word}'"
                            ),
                        ));
                    }
                }
                if g.artifacts.is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        "guide.artifacts must never be empty for an active domain guide",
                    ));
                }
                for a in &g.artifacts {
                    if a.kind == ArtifactKind::Unspecified {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &gpath,
                            "artifact kind must be specified",
                        ));
                    }
                    if let Some(msg) =
                        artifact_substance_issue(a.kind, &a.label, &a.language, &a.body)
                    {
                        issues.push(GateIssue::new(GateTier::L3, &gpath, msg));
                    }
                }
                if g.pitfalls.is_empty() || g.pitfalls.iter().any(|p| p.trim().is_empty()) {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        "guide pitfalls must be present and non-empty",
                    ));
                }
                if g.verify.is_empty() {
                    issues.push(GateIssue::new(
                        GateTier::L3,
                        &gpath,
                        "guide verify checks must be non-empty",
                    ));
                }
                for v in &g.verify {
                    if v.pass_condition.trim().is_empty() || v.limit.trim().is_empty() {
                        issues.push(GateIssue::new(
                            GateTier::L3,
                            &gpath,
                            "every verify Check needs non-empty pass_condition and limit",
                        ));
                    }
                }
            }
        }
    }

    issues
}

/// L3.8 cross-domain byte-identical guide body check at repository level.
pub fn check_l3_cross_domain(domains: &[Domain], include_draft: bool) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    let mut seen: BTreeMap<String, (String, String)> = BTreeMap::new();
    for d in domains {
        if !include_draft && d.status != DomainStatus::Active {
            continue;
        }
        for c in &d.components {
            for p in &c.principles {
                for g in &p.guides {
                    let mut fp = String::new();
                    for s in &g.steps {
                        fp.push_str(&s.instruction);
                        fp.push('\u{1e}');
                    }
                    fp.push('\u{1f}');
                    for a in &g.artifacts {
                        fp.push_str(&format!("{:?}:{}", a.kind, a.body));
                        fp.push('\u{1e}');
                    }
                    if fp.trim().is_empty() {
                        continue;
                    }
                    if let Some((other_d, other_g)) = seen.get(&fp) {
                        if other_d != &d.id {
                            issues.push(GateIssue::new(
                                GateTier::L3,
                                format!("Domains/{}/guide {}", d.id, g.id),
                                format!(
                                    "guide body (steps + artifacts) is byte-identical to {other_d}/{other_g} across two different domains"
                                ),
                            ));
                        }
                    } else {
                        seen.insert(fp, (d.id.clone(), g.id.clone()));
                    }
                }
            }
        }
    }
    issues
}

fn eval_search(d: &Domain, query: &str, top: usize) -> Vec<String> {
    // Standalone domain eval: ONLY this single domain pack is loaded.
    let packs = [d.clone()];
    let opts = SearchOptions {
        domain: None,
        theme: None,
        include_draft: true, // evaluating this specific pack explicitly
        top,
        max_per_component: 2,
    };
    search_grouped(&packs, query, &opts)
        .into_iter()
        .flat_map(|g| g.hits.into_iter().map(|h| h.guide_id))
        .collect()
}

/// L4 checks on one domain: golden routing suite (L4.1) and recorded with/without
/// task evaluation report (L4.3).
pub fn check_l4_domain(domain_dir: &Path, d: &Domain, force: bool) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    if !force && d.status != DomainStatus::Active {
        return issues;
    }
    let dpath = format!("Domains/{}", d.id);
    let eval_dir = domain_dir.join("Evals");

    // L4.1 golden routing suite (.textproto only, never JSON).
    for f in sorted_files(&eval_dir).unwrap_or_default() {
        if f.extension().and_then(|e| e.to_str()) == Some("json") {
            issues.push(GateIssue::new(
                GateTier::L4,
                f.display().to_string(),
                "JSON eval files are banned; use .textproto",
            ));
        }
    }
    let routing_path = eval_dir.join("routing.textproto");
    if !routing_path.is_file() {
        issues.push(GateIssue::new(
            GateTier::L4,
            &dpath,
            "active domain is missing Evals/routing.textproto golden routing suite",
        ));
    } else {
        match load_routing_suite(&routing_path) {
            Ok(suite) => {
                if suite.domain != d.id {
                    issues.push(GateIssue::new(
                        GateTier::L4,
                        routing_path.display().to_string(),
                        format!(
                            "RoutingSuite.domain '{}' does not equal '{}'",
                            suite.domain, d.id
                        ),
                    ));
                }
                let positives: Vec<_> = suite
                    .cases
                    .iter()
                    .filter(|c| !c.hard_negative && !c.expect_guides.is_empty())
                    .collect();
                let negatives: Vec<_> = suite.cases.iter().filter(|c| c.hard_negative).collect();
                if positives.len() < 12 {
                    issues.push(GateIssue::new(
                        GateTier::L4,
                        &dpath,
                        format!(
                            "golden routing needs at least 12 positive cases (has {})",
                            positives.len()
                        ),
                    ));
                }
                if negatives.len() < 6 {
                    issues.push(GateIssue::new(
                        GateTier::L4,
                        &dpath,
                        format!(
                            "golden routing needs at least 6 hard-negative cases (has {})",
                            negatives.len()
                        ),
                    ));
                }

                let mut top5_hits = 0usize;
                for case in &suite.cases {
                    if case.query.trim().is_empty() {
                        issues.push(GateIssue::new(
                            GateTier::L4,
                            &dpath,
                            "routing case has empty query",
                        ));
                    }
                    for gid in case.expect_guides.iter().chain(&case.forbid_guides) {
                        if d.find_guide(gid).is_none() {
                            issues.push(GateIssue::new(
                                GateTier::L4,
                                &dpath,
                                format!("routing case references unknown guide id '{gid}' in domain '{}'", d.id),
                            ));
                        }
                    }
                    if !case.expect_guides.is_empty() && !case.hard_negative {
                        let top_guides = eval_search(d, &case.query, 5);
                        if case
                            .expect_guides
                            .iter()
                            .any(|exp| top_guides.iter().any(|g| g == exp))
                        {
                            top5_hits += 1;
                        }
                    }
                    if case.hard_negative && !case.forbid_guides.is_empty() {
                        let top_guides = eval_search(d, &case.query, 5);
                        let forbidden_in_top = top_guides
                            .iter()
                            .filter(|g| case.forbid_guides.iter().any(|f| f == *g))
                            .count();
                        let rank1_forbidden = top_guides
                            .first()
                            .map(|first| case.forbid_guides.iter().any(|f| f == first))
                            .unwrap_or(false);
                        if rank1_forbidden || forbidden_in_top > 2 {
                            issues.push(GateIssue::new(
                                GateTier::L4,
                                &dpath,
                                format!(
                                    "hard-negative query '{}' dominated by forbidden guides ({forbidden_in_top} of {} top slots, rank1_forbidden={rank1_forbidden})",
                                    case.query,
                                    top_guides.len().min(5)
                                ),
                            ));
                        }
                    }
                }
                if !positives.is_empty() {
                    let rate = top5_hits as f64 / positives.len() as f64;
                    if rate + 1e-9 < L4_MIN_TOP5_HIT_RATE {
                        issues.push(GateIssue::new(
                            GateTier::L4,
                            &dpath,
                            format!(
                                "standalone Top-5 guide hit rate {rate:.2} ({top5_hits}/{}) below required {L4_MIN_TOP5_HIT_RATE:.2}",
                                positives.len()
                            ),
                        ));
                    }
                }
            }
            Err(e) => issues.push(GateIssue::new(
                GateTier::L4,
                routing_path.display().to_string(),
                format!("invalid Evals/routing.textproto: {e}"),
            )),
        }
    }

    // L4.3 recorded with/without-skill task evaluation report in Evals/*.textproto.
    let mut found_report = false;
    let mut report_err = None;
    for f in sorted_files(&eval_dir).unwrap_or_default() {
        if f.file_name().and_then(|n| n.to_str()) == Some("routing.textproto") {
            continue;
        }
        if f.extension().and_then(|e| e.to_str()) != Some("textproto") {
            continue;
        }
        let text = fs::read_to_string(&f).unwrap_or_default();
        if text.contains("task_id") || text.contains("model_label") {
            match TaskEvalReport::from_textproto(&text) {
                Ok(rep) => {
                    if rep.domain != d.id {
                        report_err = Some(format!(
                            "TaskEvalReport.domain '{}' != '{}'",
                            rep.domain, d.id
                        ));
                        continue;
                    }
                    let mut by_task: BTreeMap<&str, BTreeSet<bool>> = BTreeMap::new();
                    for sc in &rep.scores {
                        if sc.criteria_total == 0 || sc.criteria_passed > sc.criteria_total {
                            report_err = Some(format!(
                                "task '{}' has invalid criteria_passed/total",
                                sc.task_id
                            ));
                        }
                        by_task
                            .entry(sc.task_id.as_str())
                            .or_default()
                            .insert(sc.used_guides);
                    }
                    let paired_tasks = by_task
                        .values()
                        .filter(|set| set.contains(&true) && set.contains(&false))
                        .count();
                    if paired_tasks == 0 {
                        report_err = Some("TaskEvalReport must record both blind (used_guides false) and guided (used_guides true) runs for tasks".into());
                    } else if rep.model_label.trim().is_empty() {
                        report_err = Some("TaskEvalReport.model_label must be non-empty".into());
                    } else {
                        found_report = true;
                    }
                }
                Err(e) => report_err = Some(format!("invalid TaskEvalReport: {e}")),
            }
        }
    }
    if !found_report {
        issues.push(GateIssue::new(
            GateTier::L4,
            format!("{dpath}/Evals"),
            format!(
                "missing valid recorded with/without-skill TaskEvalReport in Evals/ (.textproto): {}",
                report_err.unwrap_or_else(|| "no task-eval report found".into())
            ),
        ));
    }

    issues
}

/// L4.2 cross-pack routing sanity at repository level: combined cross-domain
/// queries must return per-domain grouped hits rather than hiding other domains.
pub fn check_l4_cross_pack(domains: &[Domain], include_draft: bool) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    let eligible: Vec<Domain> = domains
        .iter()
        .filter(|d| include_draft || d.status == DomainStatus::Active)
        .cloned()
        .collect();
    if eligible.len() < 2 {
        return issues;
    }
    // Sample adjacent domains in deterministic sorted order.
    let mut ordered = eligible.clone();
    ordered.sort_by(|a, b| a.id.cmp(&b.id));
    for pair in ordered.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        let Some(ga) = a
            .components
            .iter()
            .flat_map(|c| &c.principles)
            .flat_map(|p| &p.guides)
            .next()
        else {
            continue;
        };
        let Some(gb) = b
            .components
            .iter()
            .flat_map(|c| &c.principles)
            .flat_map(|p| &p.guides)
            .next()
        else {
            continue;
        };
        if ga.title.split_whitespace().count() < 2 || gb.title.split_whitespace().count() < 2 {
            continue;
        }
        let combined_query = format!("{} {}", ga.title, gb.title);
        let groups = search_grouped(
            &ordered,
            &combined_query,
            &SearchOptions {
                include_draft: true,
                top: 5,
                max_per_component: 0,
                ..SearchOptions::default()
            },
        );
        let present: BTreeSet<&str> = groups.iter().map(|g| g.domain.as_str()).collect();
        if !present.contains(a.id.as_str()) || !present.contains(b.id.as_str()) {
            // Only report if both domains individually had hits on their title query.
            let a_alone = search_grouped(
                &ordered,
                &ga.title,
                &SearchOptions {
                    include_draft: true,
                    top: 5,
                    max_per_component: 0,
                    ..SearchOptions::default()
                },
            );
            let b_alone = search_grouped(
                &ordered,
                &gb.title,
                &SearchOptions {
                    include_draft: true,
                    top: 5,
                    max_per_component: 0,
                    ..SearchOptions::default()
                },
            );
            if !a_alone.is_empty() && !b_alone.is_empty() {
                issues.push(GateIssue::new(
                    GateTier::L4,
                    format!("cross-pack {}/{}", a.id, b.id),
                    format!(
                        "cross-domain query '{}' returned groups {:?} and hid one of the matching domains",
                        combined_query,
                        groups.iter().map(|g| &g.domain).collect::<Vec<_>>()
                    ),
                ));
            }
        }
    }
    issues
}
