use lucid_core::error::{Error, Result};
use lucid_core::model::Skill;
use lucid_core::wire::encode_skill;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const ROUTER_SKILL: &str = "lucid";
pub const UPDATER_SKILL: &str = "lucid-updater";

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn render_domain_skill(skill: &Skill) -> String {
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("name: {}\n", skill.domain));
    out.push_str("description: |\n");
    for line in skill.description.lines() {
        out.push_str(&format!("  {line}\n"));
    }
    out.push_str("lucid: domain\n");
    out.push_str("---\n\n");
    out.push_str(&format!("# {}\n\n", skill.domain));
    out.push_str(&skill.preamble);
    out.push_str("\n\n## Components\n");
    for c in &skill.components {
        out.push_str(&format!("- `{}` — {}\n", c.id, c.summary));
        for p in &c.principles {
            out.push_str(&format!("  - **{}** — {}\n", p.name, p.law));
        }
    }
    out
}

fn router_skill() -> String {
    [
        "---",
        "name: lucid",
        "description: |",
        "  Route a task to the installed Lucid domain skills. Use this skill to select the",
        "  domain skills for the task instead of letting the harness pick from many skills.",
        "lucid: router",
        "---",
        "",
        "# Lucid Router",
        "",
        "1. Run `lucid index` to see each domain skill and its capability.",
        "2. Run `lucid find \"<task>\"` to get the best domain, component, principle, and guide.",
        "3. Run `lucid show <domain>/<component>/<principle>` to read the principle, guide, pitfalls, verify, sources, and any code.",
        "4. Load only the domain skill that the user names or that `lucid find` selects.",
        "Do not read `skill.pb` directly. The CLI reads the binary payload for you.",
        "The router does not contain domain knowledge.",
        "",
    ]
    .join("\n")
}

fn updater_skill() -> String {
    [
        "---",
        "name: lucid-updater",
        "description: |",
        "  Update all installed Lucid skills at one time.",
        "lucid: updater",
        "---",
        "",
        "# Lucid Updater",
        "",
        "This is the only updater. It updates all installed Lucid skills at one time.",
        "Do not create an updater for each domain.",
        "Run `lucid update` to replace every installed domain skill with the current version.",
        "",
    ]
    .join("\n")
}

/// Install each domain as an independent skill plus one router and one bulk updater.
pub fn install(skills: &[Skill], skills_root: &Path, dry_run: bool) -> Result<Vec<PathBuf>> {
    let mut written = Vec::new();
    let mut jobs: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    for skill in skills {
        let dir = skills_root.join(&skill.domain);
        jobs.push((
            dir.join("SKILL.md"),
            render_domain_skill(skill).into_bytes(),
        ));
        jobs.push((dir.join("skill.pb"), encode_skill(skill)));
    }
    jobs.push((
        skills_root.join(ROUTER_SKILL).join("SKILL.md"),
        router_skill().into_bytes(),
    ));
    jobs.push((
        skills_root.join(UPDATER_SKILL).join("SKILL.md"),
        updater_skill().into_bytes(),
    ));

    for (path, bytes) in jobs {
        written.push(path.clone());
        if dry_run {
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
        }
        fs::write(&path, bytes).map_err(|e| io(&path, e))?;
    }
    Ok(written)
}

#[derive(Debug, Clone, Default)]
pub struct UpdateReport {
    pub written: Vec<PathBuf>,
    pub removed: Vec<PathBuf>,
}

fn is_owned_lucid_skill(dir: &Path) -> bool {
    let skill_md = dir.join("SKILL.md");
    match fs::read_to_string(&skill_md) {
        Ok(text) => text.lines().any(|line| {
            matches!(
                line.trim(),
                "lucid: domain" | "lucid: router" | "lucid: updater"
            )
        }),
        Err(_) => false,
    }
}

/// Update all installed Lucid skills at one time. Remove stale owned skills.
/// Foreign skills are never touched.
pub fn update(skills: &[Skill], skills_root: &Path, dry_run: bool) -> Result<UpdateReport> {
    let written = install(skills, skills_root, dry_run)?;
    let mut keep: BTreeSet<String> = skills.iter().map(|s| s.domain.clone()).collect();
    keep.insert(ROUTER_SKILL.to_string());
    keep.insert(UPDATER_SKILL.to_string());

    let mut removed = Vec::new();
    if skills_root.is_dir() {
        let mut dirs = Vec::new();
        for entry in fs::read_dir(skills_root).map_err(|e| io(skills_root, e))? {
            let entry = entry.map_err(|e| io(skills_root, e))?;
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            }
        }
        dirs.sort();
        for dir in dirs {
            let name = dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            if keep.contains(&name) || !is_owned_lucid_skill(&dir) {
                continue;
            }
            if !dry_run {
                fs::remove_dir_all(&dir).map_err(|e| io(&dir, e))?;
            }
            removed.push(dir);
        }
    }
    Ok(UpdateReport { written, removed })
}
