use lucid_core::Skill;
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

fn stem(word: &str) -> String {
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
        let base = strip_doubled_tail(&w[..w.len() - 3]).to_string();
        w = base;
    } else if w.len() > 4 && w.ends_with("ed") {
        let base = strip_doubled_tail(&w[..w.len() - 2]).to_string();
        w = base;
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

fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .map(|w| w.to_ascii_lowercase())
        .filter(|w| w.len() >= 2 && !is_stopword(w))
        .map(|w| stem(&w))
        .filter(|w| w.len() >= 2 && !is_stopword(w))
        .collect()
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

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub domain: String,
    pub component: String,
    pub principle_id: String,
    pub principle: String,
    pub guide: Option<String>,
    pub score: f64,
}

struct Doc {
    domain: String,
    component: String,
    principle_id: String,
    principle: String,
    guide: Option<String>,
    terms: BTreeMap<String, f64>,
}

fn add_terms(map: &mut BTreeMap<String, f64>, text: &str, weight: f64) {
    for t in tokens(text) {
        *map.entry(t).or_insert(0.0) += weight;
    }
}

fn docs(skills: &[Skill]) -> Vec<Doc> {
    let mut out = Vec::new();
    for skill in skills {
        for component in &skill.components {
            for principle in &component.principles {
                let mut base = BTreeMap::new();
                add_terms(&mut base, &skill.domain, 3.0);
                add_terms(&mut base, &skill.description, 1.5);
                add_terms(&mut base, &component.id, 2.0);
                add_terms(&mut base, &component.summary, 1.5);
                add_terms(&mut base, &principle.name, 3.0);
                add_terms(&mut base, &principle.law, 2.0);
                add_terms(&mut base, &principle.why, 0.5);
                add_terms(&mut base, &principle.how, 0.5);
                if principle.guides.is_empty() {
                    out.push(Doc {
                        domain: skill.domain.clone(),
                        component: component.id.clone(),
                        principle_id: principle.id.clone(),
                        principle: principle.name.clone(),
                        guide: None,
                        terms: base.clone(),
                    });
                }
                for guide in &principle.guides {
                    let mut terms = base.clone();
                    add_terms(&mut terms, &guide.title, 2.0);
                    add_terms(&mut terms, &guide.when, 1.5);
                    for step in &guide.steps {
                        add_terms(&mut terms, step, 0.5);
                    }
                    out.push(Doc {
                        domain: skill.domain.clone(),
                        component: component.id.clone(),
                        principle_id: principle.id.clone(),
                        principle: principle.name.clone(),
                        guide: Some(guide.id.clone()),
                        terms,
                    });
                }
            }
        }
    }
    out
}

/// Rank principle/guide units for a query. Results with score > 0 come first.
pub fn route(skills: &[Skill], query: &str) -> Vec<Hit> {
    let mut seen = BTreeSet::new();
    let query_tokens: Vec<String> = tokens(query)
        .into_iter()
        .filter(|t| seen.insert(t.clone()))
        .collect();
    let q_count = query_tokens.len().max(1) as f64;
    let all = docs(skills);
    let n = all.len().max(1) as f64;
    let mut df: BTreeMap<&str, f64> = BTreeMap::new();
    for doc in &all {
        for term in doc.terms.keys() {
            *df.entry(term.as_str()).or_insert(0.0) += 1.0;
        }
    }
    let mut hits = Vec::new();
    for doc in &all {
        let mut score = 0.0;
        let mut matched = 0usize;
        for q in &query_tokens {
            if let Some(tf) = doc.terms.get(q) {
                matched += 1;
                let d = *df.get(q.as_str()).unwrap_or(&0.0);
                let idf = (1.0 + (n - d + 0.5) / (d + 0.5)).ln();
                // (1 + tf).ln() stays positive for low-weight fields like steps.
                score += idf * (1.0 + tf).ln();
            }
        }
        if score > 0.0 {
            score *= matched as f64 / q_count;
            hits.push(Hit {
                domain: doc.domain.clone(),
                component: doc.component.clone(),
                principle_id: doc.principle_id.clone(),
                principle: doc.principle.clone(),
                guide: doc.guide.clone(),
                score,
            });
        }
    }
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.domain.cmp(&b.domain))
            .then_with(|| a.component.cmp(&b.component))
            .then_with(|| a.principle.cmp(&b.principle))
            .then_with(|| a.principle_id.cmp(&b.principle_id))
            .then_with(|| a.guide.cmp(&b.guide))
    });
    hits
}

pub fn best_domain(hits: &[Hit]) -> Option<&str> {
    hits.first().map(|h| h.domain.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lucid_core::{Component, Guide, Principle};

    fn make_skill(domain: &str, name: &str, law: &str, step: &str) -> Skill {
        Skill {
            domain: domain.into(),
            description: format!("{domain} craft"),
            preamble: "preamble".into(),
            code_languages: Vec::new(),
            standards: Vec::new(),
            practitioner_notes: Vec::new(),
            components: vec![Component {
                id: "core".into(),
                summary: "summary".into(),
                principles: vec![Principle {
                    id: "p1".into(),
                    name: name.into(),
                    law: law.into(),
                    why: "why".into(),
                    how: "how".into(),
                    deliberate_break: "break".into(),
                    guides: vec![Guide {
                        id: "g1".into(),
                        title: name.into(),
                        when: "when needed".into(),
                        steps: vec![step.into()],
                        code: Vec::new(),
                        pitfalls: vec!["pitfall".into()],
                        verify: vec!["verify".into()],
                        sources: vec!["s1".into()],
                    }],
                    standards: Vec::new(),
                    practitioner_notes: Vec::new(),
                }],
            }],
        }
    }

    #[test]
    fn stem_normalizes_inflections_and_spelling() {
        assert_eq!(stem("watercolor"), stem("watercolors"));
        assert_eq!(stem("watercolour"), stem("watercolors"));
        assert_eq!(stem("fade"), stem("fades"));
        assert_eq!(stem("faded"), stem("fading"));
        assert_eq!(stem("crack"), stem("cracks"));
        assert_eq!(stem("crack"), stem("cracking"));
        assert_eq!(stem("delete"), stem("deleting"));
        assert_eq!(stem("stop"), stem("stopping"));
        assert_eq!(stem("colour"), stem("color"));
        assert_eq!(stem("dns"), "dns");
        assert_eq!(stem("tls"), "tls");
        assert_eq!(stem("css"), "css");
        assert_eq!(stem("class"), "class");
        assert_eq!(stem("status"), "status");
    }

    #[test]
    fn step_only_match_has_positive_score() {
        let skills = vec![make_skill(
            "art-conservation",
            "Light Budget",
            "Limit light exposure.",
            "Classify watercolors as high sensitivity.",
        )];
        let hits = route(&skills, "my watercolor is fading");
        assert_eq!(best_domain(&hits), Some("art-conservation"));
        assert!(hits[0].score > 0.0, "expected positive score: {hits:?}");
    }

    #[test]
    fn multi_term_match_outranks_single_repeated_term() {
        let skills = vec![
            make_skill(
                "graphics",
                "Near Plane Near Clip",
                "Near values near the camera clip near planes.",
                "Adjust the near plane distance.",
            ),
            make_skill(
                "art-conservation",
                "Light Budget",
                "Light fades pigments near windows.",
                "Protect watercolors from sunlight.",
            ),
        ];
        let hits = route(&skills, "my watercolor is fading in sunlight near a window");
        assert_eq!(best_domain(&hits), Some("art-conservation"));
    }
}
