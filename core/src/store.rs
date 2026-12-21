use crate::error::{Error, Result};
use crate::model::{Component, Guide, Principle, Skill, Source};
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| io(path, e))
}

fn sorted_dirs(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let entry = entry.map_err(|e| io(dir, e))?;
        let path = entry.path();
        if path.is_dir() {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

fn sorted_files(dir: &Path, ext: &str) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let entry = entry.map_err(|e| io(dir, e))?;
        let path = entry.path();
        if path.is_file() {
            let ok = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e == ext)
                .unwrap_or(false);
            if ok {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

fn parse_file<T>(path: &Path, parse: impl Fn(&str) -> Result<T>) -> Result<T> {
    let text = read_text(path)?;
    parse(&text).map_err(|e| Error::Model(format!("{}: {e}", path.display())))
}

fn folder_name(dir: &Path) -> String {
    dir.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

fn check_folder(dir: &Path, id: &str) -> Result<()> {
    let name = folder_name(dir);
    if name != id {
        return Err(Error::Model(format!(
            "{}: folder name '{name}' does not match id '{id}'",
            dir.display()
        )));
    }
    Ok(())
}

pub fn load_source_file(path: &Path) -> Result<Source> {
    let source = parse_file(path, Source::from_textproto)?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if stem != source.id {
        return Err(Error::Model(format!(
            "{}: file name '{stem}' does not match source id '{}'",
            path.display(),
            source.id
        )));
    }
    Ok(source)
}

pub fn load_guide_file(path: &Path) -> Result<Guide> {
    let guide = parse_file(path, Guide::from_textproto)?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if stem != guide.id {
        return Err(Error::Model(format!(
            "{}: file name '{stem}' does not match guide id '{}'",
            path.display(),
            guide.id
        )));
    }
    Ok(guide)
}

pub fn load_principle_dir(dir: &Path) -> Result<Principle> {
    let mut principle = parse_file(&dir.join("PRINCIPLE.textproto"), Principle::from_textproto)?;
    check_folder(dir, &principle.id)?;

    for path in sorted_files(&dir.join("Guides"), "textproto")? {
        principle.guides.push(load_guide_file(&path)?);
    }
    Ok(principle)
}

pub fn load_component_dir(dir: &Path) -> Result<Component> {
    let mut component = parse_file(&dir.join("COMPONENT.textproto"), Component::from_textproto)?;
    check_folder(dir, &component.id)?;
    for principle_dir in sorted_dirs(&dir.join("Principles"))? {
        component
            .principles
            .push(load_principle_dir(&principle_dir)?);
    }
    Ok(component)
}

pub fn load_domain(dir: &Path) -> Result<Skill> {
    let mut skill = parse_file(&dir.join("SKILL.textproto"), Skill::from_textproto)?;
    check_folder(dir, &skill.domain)?;
    for component_dir in sorted_dirs(dir)? {
        if component_dir
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| {
                n == "Guides" || n == "Principles" || n == "Standards" || n == "Practitioner-Notes"
            })
            .unwrap_or(false)
        {
            continue;
        }
        if component_dir.join("COMPONENT.textproto").is_file() {
            skill.components.push(load_component_dir(&component_dir)?);
        }
    }
    for path in sorted_files(&dir.join("Standards"), "textproto")? {
        skill.standards.push(load_source_file(&path)?);
    }
    for path in sorted_files(&dir.join("Practitioner-Notes"), "textproto")? {
        skill.practitioner_notes.push(load_source_file(&path)?);
    }
    for source in skill
        .standards
        .iter()
        .chain(skill.practitioner_notes.iter())
    {
        if !source.path.trim().is_empty() && !dir.join(&source.path).is_file() {
            return Err(Error::Model(format!(
                "{}: source '{}' path '{}' does not exist",
                dir.display(),
                source.id,
                source.path
            )));
        }
    }
    Ok(skill)
}

pub fn load_all(domains_root: &Path) -> Result<Vec<Skill>> {
    let mut out = Vec::new();
    for dir in sorted_dirs(domains_root)? {
        if dir.join("SKILL.textproto").is_file() {
            out.push(load_domain(&dir)?);
        }
    }
    Ok(out)
}

/// Find files under `root` that violate the storage rule (JSON is banned).
pub fn find_banned_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir).map_err(|e| io(&dir, e))? {
            let entry = entry.map_err(|e| io(&dir, e))?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if name.ends_with(".json") || name.ends_with(".jsonl") {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}
