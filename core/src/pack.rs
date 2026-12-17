//! Embedded corpus blob: routing metadata (uncompressed) + compiled payloads (deflate),
//! sealed with a SHA-256 of the body so binary and corpus can never drift (DELIVERY.md §1).

use crate::compile::{compile_guide, compile_laws, compile_skill, compile_source};
use crate::domains::registry;
use crate::gate::gate_store;
use crate::store::{self, DomainStore};
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Write};
use std::path::Path;

pub const MAGIC: [u8; 8] = *b"LUCID4\0\x01";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentDoc {
    pub id: String,
    pub laws: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainDoc {
    pub name: String,
    pub description: String,
    pub components: Vec<ComponentDoc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuideDoc {
    pub id: String,
    pub domain: String,
    pub component: String,
    pub title: String,
    pub description: String,
    pub when: Vec<String>,
    pub principles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Synonym {
    pub from: Vec<String>,
    pub to: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RoutingMeta {
    pub domains: Vec<DomainDoc>,
    pub guides: Vec<GuideDoc>,
    #[serde(default)]
    pub synonyms: Vec<Synonym>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DomainPayloads {
    pub skill: String,
    pub laws: BTreeMap<String, String>,
    pub guides: BTreeMap<String, String>,
    pub sources: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Payloads {
    pub domains: BTreeMap<String, DomainPayloads>,
}

pub struct Unpacked {
    pub meta: RoutingMeta,
    pub payloads: Payloads,
    pub hash: String,
}

pub fn sha256_hex(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    let mut s = String::with_capacity(64);
    for b in digest.iter() {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

pub fn hex_decode(s: &str) -> Option<Vec<u8>> {
    let b = s.as_bytes();
    if b.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() / 2);
    let val = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    for pair in b.chunks(2) {
        out.push((val(pair[0])? << 4) | val(pair[1])?);
    }
    Some(out)
}

/// Parse `corpus/synonyms.jsonl`. Accepts `{"from": "modal|popup", "to": ["dialog"]}` or
/// `{"from": ["modal","popup"], "to": ["dialog"]}`. Missing file -> empty table.
pub fn load_synonyms(root: &Path) -> Result<Vec<Synonym>, String> {
    let path = root.join("synonyms.jsonl");
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("synonyms.jsonl: {}", e))?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(line)
            .map_err(|e| format!("synonyms.jsonl line {}: {}", i + 1, e))?;
        let from: Vec<String> = match v.get("from") {
            Some(serde_json::Value::String(s)) => s
                .split('|')
                .map(|p| p.trim().to_lowercase())
                .filter(|p| !p.is_empty())
                .collect(),
            Some(serde_json::Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str())
                .map(|p| p.trim().to_lowercase())
                .filter(|p| !p.is_empty())
                .collect(),
            _ => Vec::new(),
        };
        let to: Vec<String> = match v.get("to") {
            Some(serde_json::Value::String(s)) => s
                .split('|')
                .map(|p| p.trim().to_lowercase())
                .filter(|p| !p.is_empty())
                .collect(),
            Some(serde_json::Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str())
                .map(|p| p.trim().to_lowercase())
                .filter(|p| !p.is_empty())
                .collect(),
            _ => Vec::new(),
        };
        if !from.is_empty() && !to.is_empty() {
            out.push(Synonym { from, to });
        }
    }
    Ok(out)
}

/// Compile one loaded domain into routing docs + payloads.
pub fn compile_domain(ds: &DomainStore, meta: &mut RoutingMeta, payloads: &mut Payloads) {
    let domain = ds.meta.name.clone();
    let guide_ids: HashSet<String> = ds.guides.iter().map(|g| g.id.clone()).collect();
    let mut dp = DomainPayloads {
        skill: compile_skill(&ds.meta, &ds.components, &ds.guides),
        ..Default::default()
    };
    for c in &ds.components {
        let cl: Vec<&store::Law> = ds.laws.iter().filter(|l| l.component == c.id).collect();
        dp.laws
            .insert(c.id.clone(), compile_laws(&domain, &c.id, &cl, &guide_ids));
    }
    for g in &ds.guides {
        dp.guides.insert(g.id.clone(), compile_guide(&domain, g));
        meta.guides.push(GuideDoc {
            id: g.id.clone(),
            domain: domain.clone(),
            component: g.component.clone(),
            title: g.title.clone(),
            description: g.description.clone(),
            when: g.when.clone(),
            principles: g.principles.clone(),
        });
    }
    for s in &ds.sources {
        dp.sources.insert(s.id.clone(), compile_source(s));
    }
    meta.domains.push(DomainDoc {
        name: domain.clone(),
        description: ds.meta.description.clone(),
        components: ds
            .components
            .iter()
            .map(|c| ComponentDoc {
                id: c.id.clone(),
                laws: c.laws.clone(),
            })
            .collect(),
    });
    payloads.domains.insert(domain, dp);
}

/// Pack routing metadata + payloads into the sealed blob.
pub fn pack(meta: &RoutingMeta, payloads: &Payloads) -> Result<Vec<u8>, String> {
    let meta_json = serde_json::to_vec(meta).map_err(|e| e.to_string())?;
    let payload_json = serde_json::to_vec(payloads).map_err(|e| e.to_string())?;
    let mut enc = DeflateEncoder::new(Vec::new(), Compression::best());
    enc.write_all(&payload_json).map_err(|e| e.to_string())?;
    let packed = enc.finish().map_err(|e| e.to_string())?;
    let mut body = Vec::with_capacity(4 + meta_json.len() + packed.len());
    body.extend_from_slice(&(meta_json.len() as u32).to_le_bytes());
    body.extend_from_slice(&meta_json);
    body.extend_from_slice(&packed);
    let hash = sha256_hex(&body);
    let hash_bytes = hex_decode(&hash).ok_or("sha256 hex")?;
    let mut blob = Vec::with_capacity(8 + 32 + body.len());
    blob.extend_from_slice(&MAGIC);
    blob.extend_from_slice(&hash_bytes);
    blob.extend_from_slice(&body);
    Ok(blob)
}

/// Verify and unpack a blob. Fails closed on bad magic or hash mismatch.
pub fn unpack(blob: &[u8]) -> Result<Unpacked, String> {
    if blob.len() < 8 + 32 + 4 || blob[..8] != MAGIC {
        return Err("corpus blob: bad magic or truncated".to_string());
    }
    let hash_bytes = &blob[8..40];
    let body = &blob[40..];
    let actual = sha256_hex(body);
    let expected: String = hash_bytes.iter().map(|b| format!("{:02x}", b)).collect();
    if actual != expected {
        return Err("corpus blob: sha256 mismatch (binary/corpus drift)".to_string());
    }
    let meta_len = u32::from_le_bytes([body[0], body[1], body[2], body[3]]) as usize;
    if 4 + meta_len > body.len() {
        return Err("corpus blob: truncated metadata".to_string());
    }
    let meta: RoutingMeta = serde_json::from_slice(&body[4..4 + meta_len])
        .map_err(|e| format!("routing meta: {}", e))?;
    let mut dec = DeflateDecoder::new(&body[4 + meta_len..]);
    let mut payload_json = Vec::new();
    dec.read_to_end(&mut payload_json)
        .map_err(|e| format!("payload stream: {}", e))?;
    let payloads: Payloads =
        serde_json::from_slice(&payload_json).map_err(|e| format!("payloads: {}", e))?;
    Ok(Unpacked {
        meta,
        payloads,
        hash: actual,
    })
}

/// Load + gate + compile + pack the whole corpus under `root`. Err carries gate errors.
pub fn build_corpus(root: &Path) -> Result<Vec<u8>, Vec<String>> {
    let outcome = match gate_store(root, None) {
        Ok(o) => o,
        Err(e) => return Err(vec![e]),
    };
    if !outcome.ok {
        let mut errs = outcome.errors;
        errs.extend(outcome.warnings);
        return Err(errs);
    }
    let mut meta = RoutingMeta::default();
    let mut payloads = Payloads::default();
    // Load Rust-defined domains first
    registry::register_all(&mut meta, &mut payloads);
    // Get set of Rust-defined domain names to skip them in JSONL loading
    let rust_domains: HashSet<String> = registry::domain_names().into_iter().collect();
    let domains = match store::list_domains(root) {
        Ok(d) => d,
        Err(e) => return Err(vec![e]),
    };
    for d in &domains {
        if rust_domains.contains(d.as_str()) {
            continue; // Already loaded from Rust
        }
        let ds = store::load_domain(&root.join(d))?;
        compile_domain(&ds, &mut meta, &mut payloads);
    }
    match load_synonyms(root) {
        Ok(s) => meta.synonyms = s,
        Err(e) => return Err(vec![e]),
    }
    pack(&meta, &payloads).map_err(|e| vec![e])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blob_roundtrip_and_tamper() {
        let mut meta = RoutingMeta::default();
        meta.domains.push(DomainDoc {
            name: "x".into(),
            description: "d".into(),
            components: vec![ComponentDoc {
                id: "C".into(),
                laws: vec!["L".into()],
            }],
        });
        let mut payloads = Payloads::default();
        let dp = DomainPayloads {
            skill: "skill".into(),
            ..Default::default()
        };
        payloads.domains.insert("x".into(), dp);
        let blob = pack(&meta, &payloads).unwrap();
        let up = unpack(&blob).unwrap();
        assert_eq!(up.payloads.domains["x"].skill, "skill");
        assert_eq!(up.hash.len(), 64);
        let mut bad = blob.clone();
        let n = bad.len();
        bad[n - 1] ^= 0xff;
        assert!(unpack(&bad).is_err());
    }

    #[test]
    fn hex_roundtrip() {
        let d = sha256_hex(b"abc");
        assert_eq!(hex_decode(&d).unwrap().len(), 32);
    }
}
