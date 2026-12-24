//! Deterministic pure-Rust `lucid check <kind> <path>` checks (SYSTEM.md section 7).
//! Every check reports keepWhen/dropWhen guidance and a declared coverage limit.

use super::decode_pack;
use crate::error::{Error, Result};
use std::fs;
use std::path::Path;

pub const ASD_STE100_BANNED_WORDS: [&str; 10] = [
    "seamless",
    "seamlessly",
    "robust",
    "best-in-class",
    "leverage",
    "leveraged",
    "leveraging",
    "synergy",
    "cutting-edge",
    "world-class",
];

pub fn contains_banned_word(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    for word in ASD_STE100_BANNED_WORDS {
        for segment in lower.split(|c: char| !c.is_ascii_alphanumeric() && c != '-') {
            if segment == word {
                return Some(word);
            }
        }
    }
    None
}

pub fn is_banned_boilerplate(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("name the default answer") && lower.contains("name its opposite")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckFinding {
    pub line: usize,
    pub rule: String,
    pub detail: String,
    pub keep_when: String,
    pub drop_when: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckReport {
    pub kind: String,
    pub path: String,
    pub keep_when: String,
    pub drop_when: String,
    pub coverage_limit: String,
    pub findings: Vec<CheckFinding>,
}

impl CheckReport {
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("check {} {}\n", self.kind, self.path));
        out.push_str(&format!("keepWhen: {}\n", self.keep_when));
        out.push_str(&format!("dropWhen: {}\n", self.drop_when));
        out.push_str(&format!("coverageLimit: {}\n", self.coverage_limit));
        if self.findings.is_empty() {
            out.push_str("result: PASS (0 findings within declared coverage)\n");
        } else {
            out.push_str(&format!(
                "result: FAIL ({} finding(s))\n",
                self.findings.len()
            ));
            for f in &self.findings {
                out.push_str(&format!(
                    "  line {} [{}]: {}\n    keepWhen: {} | dropWhen: {}\n",
                    f.line, f.rule, f.detail, f.keep_when, f.drop_when
                ));
            }
        }
        out
    }
}

pub fn run_check(kind: &str, path: &Path) -> Result<CheckReport> {
    let kind_norm = kind.to_ascii_lowercase();
    match kind_norm.as_str() {
        "prose" | "prose-banned-marks" | "text" => {
            let text = fs::read_to_string(path)
                .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
            let mut findings = Vec::new();
            for (idx, line) in text.lines().enumerate() {
                let lineno = idx + 1;
                if let Some(word) = contains_banned_word(line) {
                    findings.push(CheckFinding {
                        line: lineno,
                        rule: "asd-ste100-filler-word".into(),
                        detail: format!("banned filler/marketing word '{word}'"),
                        keep_when: "Keep only inside verbatim source quotes or code blocks.".into(),
                        drop_when: "Drop from authored instructions and prose; state the concrete action and criterion.".into(),
                    });
                }
                if is_banned_boilerplate(line) {
                    findings.push(CheckFinding {
                        line: lineno,
                        rule: "anti-default-boilerplate".into(),
                        detail: "generic 'name the default, name its opposite' boilerplate".into(),
                        keep_when:
                            "Keep only when authored as a specific domain principle with evidence."
                                .into(),
                        drop_when:
                            "Drop as a generic workflow/preamble boilerplate prefix across domains."
                                .into(),
                    });
                }
                let trimmed = line.trim();
                if trimmed.starts_with("instruction:") {
                    let words = trimmed.split_whitespace().count().saturating_sub(1);
                    if words > 25 {
                        findings.push(CheckFinding {
                            line: lineno,
                            rule: "step-length-over-25-words".into(),
                            detail: format!("instruction has {words} words (target <= 25)"),
                            keep_when: "Keep only if one atomic decision genuinely needs the qualifier (prefer splitting).".into(),
                            drop_when: "Split into two imperative steps or remove redundant qualifiers.".into(),
                        });
                    }
                }
            }
            Ok(CheckReport {
                kind: "prose".into(),
                path: path.display().to_string(),
                keep_when: "Keep clean lines; exempt verbatim source quotes and code bodies.".into(),
                drop_when: "Fix flagged instruction lines before promoting a domain to active.".into(),
                coverage_limit: "Checks banned ASD-STE100 filler/marketing words, anti-default preamble boilerplate, and instruction: line word count only. Does not prove causal accuracy, quote truth, or completeness.".into(),
                findings,
            })
        }
        "pack" | "skillpack" => {
            let bytes =
                fs::read(path).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
            let mut findings = Vec::new();
            match decode_pack(&bytes) {
                Ok(d) => {
                    if d.components.is_empty() {
                        findings.push(CheckFinding {
                            line: 0,
                            rule: "pack-empty".into(),
                            detail: format!("pack '{}' has zero components", d.id),
                            keep_when: "Keep only intentionally empty scaffold packs (draft)."
                                .into(),
                            drop_when: "Compile a domain with at least one component.".into(),
                        });
                    }
                }
                Err(e) => findings.push(CheckFinding {
                    line: 0,
                    rule: "pack-integrity".into(),
                    detail: format!("skill.pb failed envelope/schema/SHA-256 verification: {e}"),
                    keep_when: "Keep only if rebuilt by the matching compiler version.".into(),
                    drop_when: "Reject pack and recompile from gated source.".into(),
                }),
            }
            Ok(CheckReport {
                kind: "pack".into(),
                path: path.display().to_string(),
                keep_when: "Keep packs with valid magic, schema_hash, and content_sha256.".into(),
                drop_when: "Drop tampered or schema-incompatible packs.".into(),
                coverage_limit: "Checks binary envelope integrity and schema hash compatibility only; does not run L3/L4 content gates on decoded content.".into(),
                findings,
            })
        }
        other => Err(Error::Model(format!(
            "unknown check kind '{other}' (supported: prose, pack)"
        ))),
    }
}
