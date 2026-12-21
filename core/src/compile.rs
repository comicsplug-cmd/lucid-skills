use crate::error::{Error, Result};
use crate::gate::{validate, validate_corpus};
use crate::model::Skill;
use crate::store::{find_banned_files, load_all, load_domain};
use crate::wire::encode_skill;
use std::path::Path;

/// Validate a skill and return its canonical binary payload.
pub fn compile_skill(skill: &Skill) -> Result<Vec<u8>> {
    let issues = validate(skill);
    if !issues.is_empty() {
        let text = issues
            .iter()
            .map(|i| format!("{}: {}", i.path, i.message))
            .collect::<Vec<_>>()
            .join("\n");
        return Err(Error::Model(text));
    }
    Ok(encode_skill(skill))
}

pub fn compile_domain_dir(dir: &Path) -> Result<(String, Vec<u8>)> {
    let skill = load_domain(dir)?;
    let bytes = compile_skill(&skill)?;
    Ok((skill.domain, bytes))
}

/// Load, gate, and compile every domain under `Domains/`.
pub fn compile_all(domains_root: &Path) -> Result<Vec<(String, Vec<u8>)>> {
    let banned = find_banned_files(domains_root)?;
    if !banned.is_empty() {
        let list = banned
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(Error::Model(format!("JSON files are banned: {list}")));
    }
    let skills = load_all(domains_root)?;
    let corpus_issues = validate_corpus(&skills);
    if !corpus_issues.is_empty() {
        let text = corpus_issues
            .iter()
            .map(|i| format!("{}: {}", i.path, i.message))
            .collect::<Vec<_>>()
            .join("\n");
        return Err(Error::Model(text));
    }
    let mut out = Vec::new();
    for skill in skills {
        let bytes = compile_skill(&skill)?;
        out.push((skill.domain.clone(), bytes));
    }
    Ok(out)
}
