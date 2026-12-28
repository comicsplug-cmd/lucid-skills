//! Canonical v7 folder loader for the authoring repository.
//!
//! Disk manifests (`FRAMEWORK.textproto`, `COMPONENT.textproto`) never embed
//! child collections or the knowledge store; this loader populates those
//! compiled fields from folders in deterministic sorted order.
//!
//! Layout:
//! ```text
//! Frameworks/<framework-id>/
//! ├── FRAMEWORK.textproto
//! ├── Knowledge/<source-id>.textproto
//! └── <component-id>/
//!     ├── COMPONENT.textproto
//!     └── Guides/<guide-id>.textproto
//! ```

use super::gates::{GateIssue, GateTier};
use super::generated::{Component, Framework, FrameworkStatus, Guide, Knowledge};
use crate::error::{Error, Result};
use crate::textproto::Record;
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn folder_name(dir: &Path) -> String {
    dir.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

pub fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| io(path, e))
}

pub fn sorted_dirs(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let path = entry.map_err(|e| io(dir, e))?.path();
        if path.is_dir() {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

pub fn sorted_files(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let path = entry.map_err(|e| io(dir, e))?.path();
        if path.is_file() {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

/// Every directory directly under `root` that holds a `FRAMEWORK.textproto`.
pub fn framework_dirs(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for dir in sorted_dirs(root)? {
        if dir.join("FRAMEWORK.textproto").is_file() {
            out.push(dir);
        }
    }
    Ok(out)
}

/// File types banned anywhere under a framework folder. JSON is banned for all
/// skill data; only `.textproto` manifests and knowledge records may ship.
pub const BANNED_EXTENSIONS: [&str; 5] = ["json", "jsonl", "py", "c", "cpp"];

/// Recursively find banned files under `root`.
pub fn find_banned_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    walk_banned(root, &mut out)?;
    out.sort();
    Ok(out)
}

fn walk_banned(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let path = entry.map_err(|e| io(dir, e))?.path();
        if path.is_dir() {
            walk_banned(&path, out)?;
            continue;
        }
        let banned = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| BANNED_EXTENSIONS.contains(&e))
            .unwrap_or(false);
        if banned {
            out.push(path);
        }
    }
    Ok(())
}

/// Load one framework from its folder, populating knowledge and components.
pub fn load_framework(dir: &Path) -> Result<Framework> {
    let manifest_path = dir.join("FRAMEWORK.textproto");
    if !manifest_path.is_file() {
        return Err(Error::Io(format!(
            "{}: missing FRAMEWORK.textproto",
            dir.display()
        )));
    }
    let text = read_text(&manifest_path)?;
    let mut framework = Framework::from_textproto(&text)?;

    let declared = folder_name(dir);
    if framework.id != declared {
        return Err(Error::Model(format!(
            "{}: manifest id '{}' does not equal folder name '{declared}'",
            manifest_path.display(),
            framework.id
        )));
    }

    framework.knowledge = load_knowledge(&dir.join("Knowledge"))?;

    let mut components = Vec::new();
    for comp_dir in sorted_dirs(&dir.join(""))? {
        let name = folder_name(&comp_dir);
        // Skip non-component folders and the framework folder's own children
        // that hold knowledge or evals.
        if name == "Knowledge" || name == "Evals" || name == "Assets" {
            continue;
        }
        let comp_manifest = comp_dir.join("COMPONENT.textproto");
        if !comp_manifest.is_file() {
            continue;
        }
        let comp_text = read_text(&comp_manifest)?;
        let mut component = Component::from_textproto(&comp_text)?;
        if component.id != name {
            return Err(Error::Model(format!(
                "{}: component id '{}' does not equal folder name '{name}'",
                comp_manifest.display(),
                component.id
            )));
        }
        component.guides = load_guides(&comp_dir.join("Guides"))?;
        components.push(component);
    }
    framework.components = components;
    Ok(framework)
}

/// Load every `.textproto` record in a knowledge folder, keyed by file stem.
pub fn load_knowledge(dir: &Path) -> Result<Vec<Knowledge>> {
    let mut out = Vec::new();
    for path in sorted_files(dir)? {
        if path.extension().and_then(|e| e.to_str()) != Some("textproto") {
            continue;
        }
        let text = read_text(&path)?;
        let record = Knowledge::from_textproto(&text)?;
        let stem = file_stem(&path);
        if record.id != stem {
            return Err(Error::Model(format!(
                "{}: knowledge id '{}' does not equal file stem '{stem}'",
                path.display(),
                record.id
            )));
        }
        out.push(record);
    }
    Ok(out)
}

fn load_guides(dir: &Path) -> Result<Vec<Guide>> {
    let mut out = Vec::new();
    for path in sorted_files(dir)? {
        if path.extension().and_then(|e| e.to_str()) != Some("textproto") {
            continue;
        }
        let text = read_text(&path)?;
        let guide = Guide::from_textproto(&text)?;
        let stem = file_stem(&path);
        if guide.id != stem {
            return Err(Error::Model(format!(
                "{}: guide id '{}' does not equal file stem '{stem}'",
                path.display(),
                guide.id
            )));
        }
        out.push(guide);
    }
    Ok(out)
}

/// Load every framework under `root`.
pub fn load_all(root: &Path) -> Result<Vec<Framework>> {
    let mut out = Vec::new();
    for dir in framework_dirs(root)? {
        out.push(load_framework(&dir)?);
    }
    Ok(out)
}

/// Load one framework by id.
pub fn load_framework_by_id(root: &Path, id: &str) -> Result<Framework> {
    let dir = root.join(id);
    if !dir.is_dir() {
        return Err(Error::Model(format!(
            "no framework folder '{}'",
            dir.display()
        )));
    }
    load_framework(&dir)
}

/// L1 checks: schema parse, id/folder agreement, layout, banned files, and
/// required manifest scalars. Runs on draft and active frameworks alike.
pub fn check_l1(framework: &Framework, dir: &Path) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    let path = format!("Frameworks/{}", folder_name(dir));

    if framework.id.trim().is_empty() {
        issues.push(GateIssue::new(
            GateTier::L1,
            &path,
            "framework declares no id",
        ));
    }
    if !valid_ident(&framework.id) {
        issues.push(GateIssue::new(
            GateTier::L1,
            &path,
            format!(
                "framework id '{}' is not kebab-case lowercase with single hyphens",
                framework.id
            ),
        ));
    }
    if framework.title.trim().is_empty() {
        issues.push(GateIssue::new(
            GateTier::L1,
            &path,
            "framework title is empty",
        ));
    }
    if framework.summary.trim().is_empty() {
        issues.push(GateIssue::new(
            GateTier::L1,
            &path,
            "framework summary is empty",
        ));
    }
    if framework.substrate.trim().is_empty() {
        issues.push(GateIssue::new(
            GateTier::L1,
            &path,
            "framework names no substrate it governs",
        ));
    }
    if !framework.field.is_known() {
        issues.push(GateIssue::new(
            GateTier::L1,
            &path,
            format!(
                "field '{}' is not a known classifier",
                framework.field.as_str_name()
            ),
        ));
    }
    if framework.schema_version != super::SCHEMA_VERSION {
        issues.push(GateIssue::new(
            GateTier::L1,
            &path,
            format!(
                "schema_version '{}' must be '{}'",
                framework.schema_version,
                super::SCHEMA_VERSION
            ),
        ));
    }
    if framework.precedence.trim().is_empty() {
        issues.push(GateIssue::new(
            GateTier::L1,
            &path,
            "framework precedence is empty",
        ));
    }
    if framework.components.is_empty() {
        issues.push(GateIssue::new(
            GateTier::L1,
            &path,
            "framework declares no components",
        ));
    }
    issues
}

/// Kebab-case identifier: ASCII lowercase letters or digits separated by single
/// hyphens. No underscores, no leading, trailing, or doubled hyphens.
pub fn valid_ident(id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    let bytes = id.as_bytes();
    if bytes[0] == b'-' || bytes[bytes.len() - 1] == b'-' {
        return false;
    }
    let mut prev_hyphen = false;
    for b in bytes {
        if *b == b'-' {
            if prev_hyphen {
                return false;
            }
            prev_hyphen = true;
            continue;
        }
        prev_hyphen = false;
        if !b.is_ascii_lowercase() && !b.is_ascii_digit() {
            return false;
        }
    }
    true
}

/// L2 checks: reference integrity across components, guides, and knowledge.
pub fn check_l2(framework: &Framework, dir: &Path) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    let path = format!("Frameworks/{}", folder_name(dir));

    let mut comp_ids: Vec<&str> = Vec::new();
    for c in &framework.components {
        if !valid_ident(&c.id) {
            issues.push(GateIssue::new(
                GateTier::L2,
                format!("{path}/{}", c.id),
                format!("component id '{}' is not kebab-case", c.id),
            ));
        }
        if comp_ids.contains(&c.id.as_str()) {
            issues.push(GateIssue::new(
                GateTier::L2,
                &path,
                format!("duplicate component id '{}'", c.id),
            ));
        }
        comp_ids.push(&c.id);
        if c.title.trim().is_empty() {
            issues.push(GateIssue::new(
                GateTier::L2,
                format!("{path}/{}", c.id),
                "component title is empty",
            ));
        }
        if c.boundary.trim().is_empty() {
            issues.push(GateIssue::new(
                GateTier::L2,
                format!("{path}/{}", c.id),
                "component boundary is empty",
            ));
        }
        if c.guides.is_empty() {
            issues.push(GateIssue::new(
                GateTier::L2,
                format!("{path}/{}", c.id),
                "component holds no guides",
            ));
        }
        for dep in &c.depends_on {
            if !comp_ids.contains(&dep.as_str())
                && !framework.components.iter().any(|x| x.id == *dep)
            {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    format!("{path}/{}", c.id),
                    format!("depends_on references missing component '{dep}'"),
                ));
            }
        }
    }

    // Component prerequisite cycles.
    if let Some(cycle) = detect_cycle(framework) {
        issues.push(GateIssue::new(
            GateTier::L2,
            &path,
            format!("component depends_on cycle: {cycle}"),
        ));
    }

    // Guide ids unique across the framework; component_id must agree with owner.
    let mut guide_ids: Vec<&str> = Vec::new();
    for c in &framework.components {
        for g in &c.guides {
            if !valid_ident(&g.id) {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    format!("{path}/{}/{}/Guides/{}", c.id, g.id, g.id),
                    format!("guide id '{}' is not kebab-case", g.id),
                ));
            }
            if guide_ids.contains(&g.id.as_str()) {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    &path,
                    format!("duplicate guide id '{}' across framework", g.id),
                ));
            }
            guide_ids.push(&g.id);
            if g.component_id != c.id {
                issues.push(GateIssue::new(
                    GateTier::L2,
                    format!("{path}/{}/Guides/{}", c.id, g.id),
                    format!(
                        "guide component_id '{}' does not equal owning component '{}'",
                        g.component_id, c.id
                    ),
                ));
            }
            for see in &g.see_also {
                if !framework
                    .components
                    .iter()
                    .any(|cc| cc.guides.iter().any(|gg| &gg.id == see))
                {
                    issues.push(GateIssue::new(
                        GateTier::L2,
                        format!("{path}/{}/Guides/{}", c.id, g.id),
                        format!("see_also references missing guide '{see}'"),
                    ));
                }
            }
        }
    }

    // Knowledge ids unique; every citation resolves.
    let mut know_ids: Vec<&str> = Vec::new();
    for k in &framework.knowledge {
        if !valid_ident(&k.id) {
            issues.push(GateIssue::new(
                GateTier::L2,
                format!("{path}/Knowledge/{}", k.id),
                format!("knowledge id '{}' is not kebab-case", k.id),
            ));
        }
        if know_ids.contains(&k.id.as_str()) {
            issues.push(GateIssue::new(
                GateTier::L2,
                &path,
                format!("duplicate knowledge id '{}'", k.id),
            ));
        }
        know_ids.push(&k.id);
    }
    for c in &framework.components {
        for g in &c.guides {
            for cite in &g.citations {
                if !framework.knowledge.iter().any(|k| k.id == cite.source_id) {
                    issues.push(GateIssue::new(
                        GateTier::L2,
                        format!("{path}/{}/Guides/{}", c.id, g.id),
                        format!(
                            "guide cites knowledge '{}' which is absent from the framework store",
                            cite.source_id
                        ),
                    ));
                }
            }
            for o in &g.obligations {
                for cite in &o.citations {
                    if !framework.knowledge.iter().any(|k| k.id == cite.source_id) {
                        issues.push(GateIssue::new(
                            GateTier::L2,
                            format!("{path}/{}/Guides/{}", c.id, g.id),
                            format!(
                                "obligation '{}' cites knowledge '{}' which is absent",
                                o.id, cite.source_id
                            ),
                        ));
                    }
                }
            }
        }
    }

    // Adjacency and related ids must name real frameworks in the corpus.
    issues
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum VisitState {
    White,
    Grey,
    Black,
}

/// Detect a cycle in component `depends_on`. Returns a readable path or `None`.
fn detect_cycle(framework: &Framework) -> Option<String> {
    let mut state = vec![VisitState::White; framework.components.len()];
    let idx: std::collections::BTreeMap<&str, usize> = framework
        .components
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.as_str(), i))
        .collect();

    fn visit(
        i: usize,
        fw: &Framework,
        idx: &std::collections::BTreeMap<&str, usize>,
        state: &mut Vec<VisitState>,
        path: &mut Vec<String>,
    ) -> Option<String> {
        state[i] = VisitState::Grey;
        path.push(fw.components[i].id.clone());
        for dep in &fw.components[i].depends_on {
            if let Some(&j) = idx.get(dep.as_str()) {
                match state[j] {
                    VisitState::Grey => {
                        path.push(fw.components[j].id.clone());
                        return Some(path.join(" -> "));
                    }
                    VisitState::White => {
                        if let Some(c) = visit(j, fw, idx, state, path) {
                            return Some(c);
                        }
                    }
                    VisitState::Black => {}
                }
            }
        }
        path.pop();
        state[i] = VisitState::Black;
        None
    }

    for i in 0..framework.components.len() {
        if state[i] == VisitState::White {
            let mut path = Vec::new();
            if let Some(c) = visit(i, framework, &idx, &mut state, &mut path) {
                return Some(c);
            }
        }
    }
    None
}

/// Framework ids referenced by adjacency or related_frameworks that do not exist
/// in the supplied corpus. Advisory only, reported for hygiene.
pub fn dangling_framework_refs(framework: &Framework, corpus: &[Framework]) -> Vec<String> {
    let known: Vec<&str> = corpus.iter().map(|f| f.id.as_str()).collect();
    let mut out = Vec::new();
    for adj in &framework.adjacencies {
        if !known.contains(&adj.framework_id.as_str()) {
            out.push(format!(
                "adjacency names unknown framework '{}'",
                adj.framework_id
            ));
        }
    }
    for rel in &framework.related_frameworks {
        if !known.contains(&rel.as_str()) {
            out.push(format!(
                "related_frameworks names unknown framework '{rel}'"
            ));
        }
    }
    out
}

/// L1/L2 status of a framework folder on disk, including banned-file scan.
pub fn check_framework_dir(dir: &Path) -> Vec<GateIssue> {
    let mut issues = Vec::new();
    let banned = find_banned_files(dir).unwrap_or_default();
    for b in banned {
        issues.push(GateIssue::new(
            GateTier::L1,
            b.display().to_string(),
            "banned file type in framework folder",
        ));
    }
    match load_framework(dir) {
        Ok(fw) => {
            issues.extend(check_l1(&fw, dir));
            issues.extend(check_l2(&fw, dir));
        }
        Err(e) => issues.push(GateIssue::new(
            GateTier::L1,
            dir.display().to_string(),
            format!("load failed: {e}"),
        )),
    }
    issues
}

/// Status of a framework as declared in its manifest.
pub fn status_of(framework: &Framework) -> FrameworkStatus {
    framework.status
}

/// Parse a `.textproto` file into a `Record` for callers that need raw access.
pub fn parse_record(text: &str) -> Result<Record> {
    Record::parse(text)
}
