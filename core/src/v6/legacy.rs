//! Transitional adapter projecting the v6 store into the legacy v5 `model::Skill`
//! shape so pre-L3 runtime commands (`route`, `show`, `list`, `install`) keep
//! working on the migrated v6 `Domains/` tree. L3 replaces these with binary-only
//! pack runtime commands.

use super::generated::{ArtifactKind, Domain, DomainStatus, Source as V6Source};
use super::store;
use crate::error::Result;
use crate::model::{CodeBlock, Guide, Skill, Source};
use std::collections::BTreeSet;
use std::path::Path;

fn map_source(s: &V6Source) -> Source {
    Source {
        id: s.id.clone(),
        title: s.title.clone(),
        url: s.url.clone(),
        locator: s.locator.clone(),
        quote: s.quote.clone(),
        path: s.path.clone(),
    }
}

pub fn to_legacy_skill(d: &Domain) -> Skill {
    let mut languages = BTreeSet::new();
    let mut components = Vec::new();
    for c in &d.components {
        let mut principles = Vec::new();
        for p in &c.principles {
            let mut std_refs = Vec::new();
            let mut note_refs = Vec::new();
            for ev in &p.evidence {
                if d.standards.iter().any(|s| s.id == ev.source_id) {
                    std_refs.push(ev.source_id.clone());
                } else {
                    note_refs.push(ev.source_id.clone());
                }
            }
            let mut guides = Vec::new();
            for g in &p.guides {
                for a in &g.artifacts {
                    if !a.language.trim().is_empty() {
                        languages.insert(a.language.clone());
                    }
                }
                let code: Vec<CodeBlock> = g
                    .artifacts
                    .iter()
                    .filter(|a| a.kind == ArtifactKind::Code || !a.language.trim().is_empty())
                    .map(|a| CodeBlock {
                        language: a.language.clone(),
                        body: a.body.clone(),
                    })
                    .collect();
                guides.push(Guide {
                    id: g.id.clone(),
                    title: g.title.clone(),
                    when: g.when.clone(),
                    steps: g.steps.iter().map(|s| s.instruction.clone()).collect(),
                    code,
                    pitfalls: g.pitfalls.clone(),
                    verify: g.verify.iter().map(|v| v.pass_condition.clone()).collect(),
                    sources: g.sources.clone(),
                });
            }
            principles.push(crate::model::Principle {
                id: p.id.clone(),
                name: p.name.clone(),
                law: p.law.clone(),
                why: p.why.clone(),
                how: p.how.clone(),
                deliberate_break: p
                    .deliberate_break
                    .as_ref()
                    .map(|b| b.condition.clone())
                    .unwrap_or_default(),
                guides,
                standards: std_refs,
                practitioner_notes: note_refs,
            });
        }
        components.push(crate::model::Component {
            id: c.id.clone(),
            summary: c.summary.clone(),
            principles,
        });
    }

    Skill {
        domain: d.id.clone(),
        description: d.description.clone(),
        preamble: d.workflow.clone(),
        components,
        code_languages: languages.into_iter().collect(),
        standards: d.standards.iter().map(map_source).collect(),
        practitioner_notes: d.practitioner_notes.iter().map(map_source).collect(),
    }
}

/// Load legacy-projected skills from v6 domain directories. Excludes draft
/// domains unless `include_draft` is set (SYSTEM.md section 1.2 rule 4).
pub fn load_legacy_skills(domains_root: &Path, include_draft: bool) -> Result<Vec<Skill>> {
    let mut out = Vec::new();
    for d in store::load_all(domains_root)? {
        if !include_draft && d.status == DomainStatus::Draft {
            continue;
        }
        out.push(to_legacy_skill(&d));
    }
    Ok(out)
}

pub fn load_legacy_domain(dir: &Path) -> Result<Skill> {
    let d = store::load_domain(dir)?;
    Ok(to_legacy_skill(&d))
}
