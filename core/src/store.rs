//! JSONL store records (FORMAT.md §2) and loaders.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Meta {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub preamble: String,
    #[serde(default)]
    pub updated: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Component {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub laws: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Law {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub component: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub law: String,
    #[serde(default)]
    pub why: String,
    #[serde(default, rename = "do")]
    pub do_: String,
    #[serde(default, rename = "break")]
    pub break_: String,
    #[serde(default)]
    pub guides: Vec<String>,
    #[serde(default)]
    pub src: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Guide {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub component: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub principles: Vec<String>,
    #[serde(default)]
    pub when: Vec<String>,
    #[serde(default, rename = "do")]
    pub do_: Vec<String>,
    #[serde(default)]
    pub code: Vec<Vec<String>>,
    #[serde(default)]
    pub pitfalls: Vec<String>,
    #[serde(default)]
    pub verify: Vec<String>,
    #[serde(default)]
    pub sources: Vec<String>,
    #[serde(default)]
    pub updated: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Source {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub quotes: Vec<Vec<String>>,
    #[serde(default)]
    pub level: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct DomainStore {
    pub meta: Meta,
    pub components: Vec<Component>,
    pub laws: Vec<Law>,
    pub guides: Vec<Guide>,
    pub sources: Vec<Source>,
}

/// Parse one JSON object per line; blank lines are skipped.
pub fn parse_jsonl<T: serde::de::DeserializeOwned>(text: &str) -> Result<Vec<T>, String> {
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let row = serde_json::from_str::<T>(line).map_err(|e| format!("line {}: {}", i + 1, e))?;
        rows.push(row);
    }
    Ok(rows)
}

pub fn load_jsonl<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Vec<T>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
    parse_jsonl(&text).map_err(|e| format!("{}: {}", path.display(), e))
}

/// Load one domain directory. Err carries the list of missing/unparseable files.
pub fn load_domain(dir: &Path) -> Result<DomainStore, Vec<String>> {
    let names = [
        "meta.json",
        "components.jsonl",
        "laws.jsonl",
        "guides.jsonl",
        "sources.jsonl",
    ];
    let mut errs = Vec::new();
    for n in names {
        if !dir.join(n).is_file() {
            errs.push(format!("missing {}", n));
        }
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let read = |n: &str| -> Result<String, String> {
        std::fs::read_to_string(dir.join(n)).map_err(|e| format!("cannot read {}: {}", n, e))
    };
    let meta_text = match read("meta.json") {
        Ok(t) => t,
        Err(e) => return Err(vec![e]),
    };
    let meta: Meta = match serde_json::from_str(&meta_text) {
        Ok(m) => m,
        Err(e) => return Err(vec![format!("meta.json does not parse: {}", e)]),
    };
    let components = match load_jsonl::<Component>(&dir.join("components.jsonl")) {
        Ok(v) => v,
        Err(e) => return Err(vec![format!("components.jsonl does not parse: {}", e)]),
    };
    let laws = match load_jsonl::<Law>(&dir.join("laws.jsonl")) {
        Ok(v) => v,
        Err(e) => return Err(vec![format!("laws.jsonl does not parse: {}", e)]),
    };
    let guides = match load_jsonl::<Guide>(&dir.join("guides.jsonl")) {
        Ok(v) => v,
        Err(e) => return Err(vec![format!("guides.jsonl does not parse: {}", e)]),
    };
    let sources = match load_jsonl::<Source>(&dir.join("sources.jsonl")) {
        Ok(v) => v,
        Err(e) => return Err(vec![format!("sources.jsonl does not parse: {}", e)]),
    };
    Ok(DomainStore {
        meta,
        components,
        laws,
        guides,
        sources,
    })
}

/// Domain directory names under `root` that look like domains (have meta.json), sorted.
pub fn list_domains(root: &Path) -> Result<Vec<String>, String> {
    let rd =
        std::fs::read_dir(root).map_err(|e| format!("cannot read {}: {}", root.display(), e))?;
    let mut names = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() && p.join("meta.json").is_file() {
            if let Some(n) = p.file_name().and_then(|s| s.to_str()) {
                names.push(n.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}
