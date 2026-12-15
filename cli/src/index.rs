//! In-memory BM25 index over the embedded guide metadata (DELIVERY.md §3).

use lucid_core::pack::{GuideDoc, RoutingMeta};
use std::collections::HashMap;

pub const K1: f64 = 1.2;
pub const B: f64 = 0.75;

const STOPWORDS: &[&str] = &[
    "a",
    "an",
    "the",
    "and",
    "or",
    "but",
    "if",
    "then",
    "else",
    "for",
    "of",
    "to",
    "in",
    "on",
    "at",
    "by",
    "with",
    "from",
    "as",
    "is",
    "are",
    "was",
    "were",
    "be",
    "been",
    "being",
    "it",
    "its",
    "this",
    "that",
    "these",
    "those",
    "i",
    "you",
    "we",
    "they",
    "he",
    "she",
    "my",
    "your",
    "our",
    "their",
    "do",
    "does",
    "did",
    "how",
    "what",
    "when",
    "where",
    "which",
    "who",
    "whom",
    "why",
    "not",
    "no",
    "so",
    "than",
    "too",
    "very",
    "can",
    "could",
    "should",
    "would",
    "will",
    "shall",
    "may",
    "might",
    "must",
    "have",
    "has",
    "had",
    "about",
    "into",
    "over",
    "after",
    "before",
    "between",
    "up",
    "down",
    "out",
    "off",
    "again",
    "also",
    "just",
    "there",
    "here",
    "all",
    "any",
    "both",
    "each",
    "few",
    "more",
    "most",
    "other",
    "some",
    "such",
    "only",
    "own",
    "same",
    "am",
    "me",
    "us",
    "them",
    "his",
    "her",
    "him",
    "vs",
    "versus",
    "via",
    "per",
    "make",
    "makes",
    "made",
    "making",
    "get",
    "gets",
    "got",
    "getting",
    "want",
    "wants",
    "wanted",
    "need",
    "needs",
    "needed",
    "let",
    "lets",
    "really",
    "actually",
    "please",
    "simply",
    "easy",
    "easily",
    "way",
    "ways",
    "thing",
    "things",
    "something",
    "anything",
    "someone",
    "lot",
    "much",
    "many",
    "one",
    "two",
    "first",
    "second",
    "next",
    "new",
    "old",
    "good",
    "better",
    "best",
    "right",
    "wrong",
    "without",
    "within",
    "during",
    "while",
    "still",
    "even",
    "ever",
    "never",
];

/// Light plural strip: `guides -> guide`, `queries -> query`, keeps `status`, `analysis`.
pub fn stem(t: &str) -> String {
    let n = t.len();
    if n > 4 && t.ends_with("ies") {
        return format!("{}y", &t[..n - 3]);
    }
    if n > 3
        && t.ends_with('s')
        && !t.ends_with("ss")
        && !t.ends_with("us")
        && !t.ends_with("is")
        && !t.ends_with("as")
    {
        return t[..n - 1].to_string();
    }
    t.to_string()
}

/// Lowercase, alphanumeric tokens, stopwords dropped, light plural strip.
pub fn tokenize(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                cur.push(lc);
            }
        } else if !cur.is_empty() {
            let t = std::mem::take(&mut cur);
            if !STOPWORDS.contains(&t.as_str()) {
                out.push(stem(&t));
            }
        }
    }
    if !cur.is_empty() && !STOPWORDS.contains(&cur.as_str()) {
        out.push(stem(&cur));
    }
    out
}

struct Doc {
    guide: usize,
    tf: HashMap<String, f64>,
    dl: f64,
}

pub struct Index<'a> {
    meta: &'a RoutingMeta,
    docs: Vec<Doc>,
    df: HashMap<String, usize>,
    avgdl: f64,
    synonyms: HashMap<String, Vec<String>>,
}

impl<'a> Index<'a> {
    pub fn build(meta: &'a RoutingMeta) -> Self {
        let mut docs = Vec::with_capacity(meta.guides.len());
        let mut df: HashMap<String, usize> = HashMap::new();
        let mut total_dl = 0.0f64;
        for (gi, g) in meta.guides.iter().enumerate() {
            let mut tf: HashMap<String, f64> = HashMap::new();
            {
                let mut add = |text: &str, w: f64| {
                    for t in tokenize(text) {
                        *tf.entry(t).or_insert(0.0) += w;
                    }
                };
                // Field weights (DELIVERY.md §3.2): when x3, title x2, description x2,
                // principle names x1.5, domain description x1.
                for w in &g.when {
                    add(w, 3.0);
                }
                add(&g.title, 2.0);
                add(&g.description, 2.0);
                for p in &g.principles {
                    add(p, 1.5);
                }
                if let Some(d) = meta.domains.iter().find(|d| d.name == g.domain) {
                    add(&d.description, 1.0);
                }
            }
            let dl: f64 = tf.values().sum();
            for t in tf.keys() {
                *df.entry(t.clone()).or_insert(0) += 1;
            }
            total_dl += dl;
            docs.push(Doc { guide: gi, tf, dl });
        }
        let n = docs.len();
        let avgdl = if n > 0 { total_dl / n as f64 } else { 1.0 };
        let mut synonyms: HashMap<String, Vec<String>> = HashMap::new();
        for s in &meta.synonyms {
            let toks: Vec<String> = s.to.iter().flat_map(|t| tokenize(t)).collect();
            for f in &s.from {
                for ft in tokenize(f) {
                    synonyms.entry(ft).or_default().extend(toks.iter().cloned());
                }
            }
        }
        Index {
            meta,
            docs,
            df,
            avgdl: if avgdl <= 0.0 { 1.0 } else { avgdl },
            synonyms,
        }
    }

    pub fn len(&self) -> usize {
        self.docs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.docs.is_empty()
    }

    pub fn guide(&self, i: usize) -> &GuideDoc {
        &self.meta.guides[self.docs[i].guide]
    }

    /// Query term weights: raw term counts plus synonym expansions at 0.7 per source hit.
    pub fn query_weights(&self, q: &str) -> HashMap<String, f64> {
        let mut w: HashMap<String, f64> = HashMap::new();
        for t in tokenize(q) {
            *w.entry(t).or_insert(0.0) += 1.0;
        }
        let base: Vec<(String, f64)> = w.iter().map(|(k, v)| (k.clone(), *v)).collect();
        for (t, wt) in base {
            if let Some(cands) = self.synonyms.get(&t) {
                for c in cands {
                    *w.entry(c.clone()).or_insert(0.0) += 0.7 * wt;
                }
            }
        }
        w
    }

    /// BM25 score per guide, in `meta.guides` order.
    pub fn score_guides(&self, q: &str) -> Vec<f64> {
        let n = self.docs.len() as f64;
        let weights = self.query_weights(q);
        let mut scores = vec![0.0f64; self.docs.len()];
        if self.docs.is_empty() {
            return scores;
        }
        for (term, wq) in &weights {
            let df = match self.df.get(term) {
                Some(v) => *v as f64,
                None => continue,
            };
            let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
            for (i, doc) in self.docs.iter().enumerate() {
                if let Some(tf) = doc.tf.get(term) {
                    let denom = *tf + K1 * (1.0 - B + B * doc.dl / self.avgdl);
                    scores[i] += wq * idf * (tf * (K1 + 1.0)) / denom;
                }
            }
        }
        scores
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizer_strips_stopwords_and_plurals() {
        assert_eq!(
            tokenize("Make the settings form less of a wall"),
            vec!["setting", "form", "less", "wall"]
        );
        assert_eq!(
            tokenize("guides/queries/status"),
            vec!["guide", "query", "status"]
        );
        assert_eq!(
            tokenize("stdout, stderr; exit-code!"),
            vec!["stdout", "stderr", "exit", "code"]
        );
    }
}
