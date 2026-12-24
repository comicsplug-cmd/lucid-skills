//! Binary-pack guide search over compiled v6 `Domain` models: BM25 with field
//! weights, stemming, phrase and alias boosts, dedup by guide ID, diversity cap
//! per component, and domain-grouped multi-pack results (SYSTEM.md sections 5 and 7).

use super::generated::{Domain, DomainStatus};
use std::collections::{BTreeMap, BTreeSet};

fn normalize_spelling(w: &str) -> &str {
    match w {
        "colour" => "color",
        "colours" => "colors",
        "coloured" => "colored",
        "colouring" => "coloring",
        "watercolour" => "watercolor",
        "watercolours" => "watercolors",
        "behaviour" => "behavior",
        "behaviours" => "behaviors",
        "behavioural" => "behavioral",
        "fibre" => "fiber",
        "fibres" => "fibers",
        "centre" => "center",
        "centres" => "centers",
        "analyse" => "analyze",
        "analysed" => "analyzed",
        "analysing" => "analyzing",
        "grey" => "gray",
        "mould" => "mold",
        "favour" => "favor",
        "labour" => "labor",
        "neighbourhood" => "neighborhood",
        "organisation" => "organization",
        "catalogue" => "catalog",
        "dialogue" => "dialog",
        "programme" => "program",
        other => other,
    }
}

fn strip_doubled_tail(base: &str) -> &str {
    let bytes = base.as_bytes();
    if bytes.len() >= 3 {
        let last = bytes[bytes.len() - 1];
        let prev = bytes[bytes.len() - 2];
        if last == prev && !matches!(last, b'l' | b's' | b'z') {
            return &base[..base.len() - 1];
        }
    }
    base
}

pub fn stem(word: &str) -> String {
    let mut w = normalize_spelling(word).to_string();
    if w.len() <= 3 {
        return w;
    }
    if w.len() > 5
        && w.ends_with("ly")
        && !w.ends_with("ally")
        && !w.ends_with("only")
        && !w.ends_with("iply")
    {
        w.truncate(w.len() - 2);
    }
    if w.len() > 4 && w.ends_with("ies") {
        w.truncate(w.len() - 3);
        w.push('y');
    } else if w.len() > 5
        && (w.ends_with("ches")
            || w.ends_with("shes")
            || w.ends_with("sses")
            || w.ends_with("xes")
            || w.ends_with("zes"))
    {
        w.truncate(w.len() - 2);
    } else if w.ends_with('s')
        && !w.ends_with("ss")
        && !w.ends_with("us")
        && !w.ends_with("is")
        && !w.ends_with("as")
    {
        w.pop();
    }
    if w.len() > 5 && w.ends_with("ing") {
        w = strip_doubled_tail(&w[..w.len() - 3]).to_string();
    } else if w.len() > 4 && w.ends_with("ed") {
        w = strip_doubled_tail(&w[..w.len() - 2]).to_string();
    }
    if w.len() > 3
        && w.ends_with('e')
        && !w.ends_with("ee")
        && !w.ends_with("ie")
        && !w.ends_with("ye")
    {
        w.pop();
    }
    w
}

fn is_stopword(w: &str) -> bool {
    matches!(
        w,
        "the"
            | "and"
            | "for"
            | "with"
            | "that"
            | "this"
            | "from"
            | "into"
            | "when"
            | "what"
            | "how"
            | "not"
            | "are"
            | "but"
            | "can"
            | "all"
            | "use"
            | "make"
            | "does"
            | "must"
            | "you"
            | "your"
            | "its"
            | "our"
            | "out"
            | "has"
            | "have"
            | "was"
            | "were"
            | "will"
            | "my"
            | "is"
            | "in"
            | "on"
            | "at"
            | "to"
            | "of"
            | "by"
            | "as"
            | "an"
            | "be"
            | "or"
            | "if"
            | "no"
            | "so"
            | "do"
            | "up"
            | "it"
            | "we"
            | "they"
            | "them"
            | "their"
            | "there"
            | "then"
            | "than"
            | "about"
            | "been"
            | "being"
            | "did"
            | "had"
            | "just"
            | "more"
            | "most"
            | "only"
            | "very"
            | "also"
            | "over"
            | "where"
            | "which"
            | "while"
            | "would"
            | "could"
            | "should"
            | "some"
            | "any"
            | "each"
            | "such"
            | "own"
            | "same"
            | "both"
            | "before"
            | "after"
            | "until"
            | "using"
            | "used"
            | "need"
            | "needs"
    )
}

pub fn raw_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .map(|w| w.to_ascii_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

pub fn tokens(text: &str) -> Vec<String> {
    raw_words(text)
        .into_iter()
        .filter(|w| w.len() >= 2 && !is_stopword(w))
        .map(|w| stem(&w))
        .filter(|w| w.len() >= 2 && !is_stopword(w))
        .collect()
}

fn token_set(text: &str) -> BTreeSet<String> {
    tokens(text).into_iter().collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchOptions {
    pub domain: Option<String>,
    pub theme: Option<String>,
    pub include_draft: bool,
    pub top: usize,
    /// Max hits per component within a domain group; 0 disables the cap.
    pub max_per_component: usize,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            domain: None,
            theme: None,
            include_draft: false,
            top: 8,
            max_per_component: 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub domain: String,
    pub component: String,
    pub principle_id: String,
    pub guide_id: String,
    pub title: String,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DomainGroup {
    pub domain: String,
    pub theme: String,
    pub hits: Vec<SearchHit>,
}

struct Doc {
    domain: String,
    theme: String,
    component: String,
    principle_id: String,
    guide_id: String,
    title: String,
    searchable_text: String,
    terms: BTreeMap<String, f64>,
}

fn add_terms(map: &mut BTreeMap<String, f64>, text: &str, weight: f64) {
    for t in tokens(text) {
        *map.entry(t).or_insert(0.0) += weight;
    }
}

fn domain_matches_exclusion(d: &Domain, query_lower: &str) -> bool {
    d.exclusions.iter().any(|ex| {
        let topic = ex.topic.trim().to_ascii_lowercase();
        topic.len() >= 4 && query_lower.contains(&topic)
    })
}

/// Rank guides across one or more already-decoded binary packs. Callers must only
/// pass packs read from `skill.pb`; this function never touches source files.
pub fn search_grouped(packs: &[Domain], query: &str, opts: &SearchOptions) -> Vec<DomainGroup> {
    let query_trimmed = query.trim();
    if query_trimmed.is_empty() {
        return Vec::new();
    }
    let query_tokens = tokens(query_trimmed);
    if query_tokens.is_empty() {
        return Vec::new();
    }
    let query_lower = query_trimmed.to_ascii_lowercase();
    let query_set: BTreeSet<String> = query_tokens.iter().cloned().collect();

    // Dedup packs by domain id (same pack passed twice never duplicates guides).
    let mut seen_domains = BTreeSet::new();
    let mut docs = Vec::new();
    let mut doc_freq: BTreeMap<String, usize> = BTreeMap::new();

    for d in packs {
        if !seen_domains.insert(d.id.as_str()) {
            continue;
        }
        if let Some(filter) = &opts.domain {
            if &d.id != filter {
                continue;
            }
        }
        if let Some(theme) = &opts.theme {
            if &d.theme != theme {
                continue;
            }
        }
        if !opts.include_draft && d.status != DomainStatus::Active {
            continue;
        }
        for c in &d.components {
            for p in &c.principles {
                for g in &p.guides {
                    let mut terms = BTreeMap::new();
                    add_terms(&mut terms, &d.id, 2.0);
                    add_terms(&mut terms, &d.title, 1.5);
                    add_terms(&mut terms, &d.description, 1.0);
                    add_terms(&mut terms, &c.id, 2.0);
                    add_terms(&mut terms, &c.summary, 1.0);
                    add_terms(&mut terms, &p.name, 3.0);
                    add_terms(&mut terms, &p.law, 2.0);
                    add_terms(&mut terms, &p.how, 0.5);
                    add_terms(&mut terms, &g.id, 2.0);
                    add_terms(&mut terms, &g.title, 2.5);
                    add_terms(&mut terms, &g.when, 1.5);
                    for s in &g.steps {
                        add_terms(&mut terms, &s.instruction, 0.4);
                    }
                    let searchable_text =
                        format!("{} {} {} {} {}", d.id, c.id, p.name, g.title, g.when)
                            .to_ascii_lowercase();
                    for t in terms.keys() {
                        *doc_freq.entry(t.clone()).or_insert(0) += 1;
                    }
                    docs.push(Doc {
                        domain: d.id.clone(),
                        theme: d.theme.clone(),
                        component: c.id.clone(),
                        principle_id: p.id.clone(),
                        guide_id: g.id.clone(),
                        title: g.title.clone(),
                        searchable_text,
                        terms,
                    });
                }
            }
        }
    }

    if docs.is_empty() {
        return Vec::new();
    }

    let n = docs.len() as f64;
    let avgdl = docs
        .iter()
        .map(|d| d.terms.values().sum::<f64>())
        .sum::<f64>()
        / n;
    let avgdl = if avgdl > 0.0 { avgdl } else { 1.0 };
    let k1 = 1.2;
    let b = 0.75;

    // Precompute alias-match per domain for fast lookup.
    let mut domain_alias_boost: BTreeMap<String, f64> = BTreeMap::new();
    let mut domain_exclusion_penalty: BTreeMap<String, f64> = BTreeMap::new();
    for d in packs {
        let alias_hit = d.aliases.iter().any(|a| {
            let al = a.trim().to_ascii_lowercase();
            !al.is_empty() && (query_lower.contains(&al) || token_set(a).is_subset(&query_set))
        }) || query_lower
            .split_whitespace()
            .any(|w| w == d.id.to_ascii_lowercase());
        domain_alias_boost.insert(d.id.clone(), if alias_hit { 1.5 } else { 1.0 });
        domain_exclusion_penalty.insert(
            d.id.clone(),
            if domain_matches_exclusion(d, &query_lower) {
                0.5
            } else {
                1.0
            },
        );
    }

    let mut scored: Vec<SearchHit> = Vec::new();
    for doc in &docs {
        let dl: f64 = doc.terms.values().sum();
        let mut score = 0.0;
        for qt in &query_tokens {
            if let Some(&tf) = doc.terms.get(qt) {
                if tf <= 0.0 {
                    continue;
                }
                let df = doc_freq.get(qt).copied().unwrap_or(0) as f64;
                let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
                score += idf * (tf * (k1 + 1.0)) / (tf + k1 * (1.0 - b + b * dl / avgdl));
            }
        }
        if score <= 0.0 {
            continue;
        }
        // Phrase boost: multi-word query phrase present verbatim in title/when/principle.
        if query_trimmed.split_whitespace().count() >= 2
            && doc.searchable_text.contains(&query_lower)
        {
            score *= 1.6;
        }
        score *= domain_alias_boost.get(&doc.domain).copied().unwrap_or(1.0);
        score *= domain_exclusion_penalty
            .get(&doc.domain)
            .copied()
            .unwrap_or(1.0);
        scored.push(SearchHit {
            domain: doc.domain.clone(),
            component: doc.component.clone(),
            principle_id: doc.principle_id.clone(),
            guide_id: doc.guide_id.clone(),
            title: doc.title.clone(),
            score,
        });
    }

    // Deterministic ordering: score desc, then domain/guide id asc.
    scored.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.domain.cmp(&b.domain))
            .then_with(|| a.guide_id.cmp(&b.guide_id))
    });

    // Group by domain preserving rank, applying per-component diversity cap and `top`.
    let mut group_order: Vec<String> = Vec::new();
    let mut groups: BTreeMap<String, DomainGroup> = BTreeMap::new();
    for hit in scored {
        if !groups.contains_key(&hit.domain) {
            group_order.push(hit.domain.clone());
            groups.insert(
                hit.domain.clone(),
                DomainGroup {
                    domain: hit.domain.clone(),
                    theme: docs
                        .iter()
                        .find(|d| d.domain == hit.domain)
                        .map(|d| d.theme.clone())
                        .unwrap_or_default(),
                    hits: Vec::new(),
                },
            );
        }
        let group = groups.get_mut(&hit.domain).unwrap();
        let top_n = if opts.top == 0 { usize::MAX } else { opts.top };
        if group.hits.len() >= top_n {
            continue;
        }
        if opts.max_per_component > 0 {
            let same_comp = group
                .hits
                .iter()
                .filter(|h| h.component == hit.component)
                .count();
            if same_comp >= opts.max_per_component {
                continue;
            }
        }
        group.hits.push(hit);
    }

    // Order groups by their best hit's score desc, then domain id asc.
    group_order.sort_by(|a, b| {
        let sa = groups[a].hits.first().map(|h| h.score).unwrap_or(0.0);
        let sb = groups[b].hits.first().map(|h| h.score).unwrap_or(0.0);
        sb.partial_cmp(&sa)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.cmp(b))
    });
    group_order
        .into_iter()
        .filter_map(|k| groups.remove(&k))
        .filter(|g| !g.hits.is_empty())
        .collect()
}
