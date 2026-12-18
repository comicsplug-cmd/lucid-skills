use lucid_core::Skill;
use std::collections::BTreeMap;

fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .map(|w| w.to_ascii_lowercase())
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
                        add_terms(&mut terms, step, 0.25);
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
    let query_tokens = tokens(query);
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
        for q in &query_tokens {
            if let Some(tf) = doc.terms.get(q) {
                let d = *df.get(q.as_str()).unwrap_or(&0.0);
                let idf = (1.0 + (n - d + 0.5) / (d + 0.5)).ln();
                score += idf * (1.0 + tf.ln());
            }
        }
        if score > 0.0 {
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
