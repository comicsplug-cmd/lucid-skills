//! Pack delivery for L3: standalone domain installer and fetching updater
//! (SYSTEM.md sections 5.3-5.7 and 7).
//!
//! Never writes or depends on `~/.local/share/lucid/Domains`. Update fetches upstream
//! truth into a temporary git checkout (without executing fetched scripts or building
//! fetched code), verifies schema hash compatibility, gates and compiles packs with
//! this running binary's own compiler, and atomically swaps files with rollback.

use super::compile::compile_domain_dir;
use super::gate::{check_corpus_tiers, GateTier};
use super::generated::{Domain, DomainStatus};
use super::render::{
    ownership_marker, render_domain_skill_md, router_skill_md, updater_skill_md, ROUTER_SKILL_NAME,
    UPDATER_SKILL_NAME,
};
use super::store::{load_all, load_domain};
use super::{decode_pack, is_known_theme};
use crate::error::{Error, Result};
use crate::sha256::sha256_hex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const DEFAULT_UPDATE_REPO: &str = "https://codeberg.org/comicsplug-cmd/lucid-skills.git";

static TXN_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str, base: Option<&Path>) -> Result<Self> {
        let n = TXN_COUNTER.fetch_add(1, Ordering::Relaxed);
        let parent = base
            .map(Path::to_path_buf)
            .unwrap_or_else(std::env::temp_dir);
        let dir = parent.join(format!(".lucid-{tag}-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
        Ok(Self(dir))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_synced_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::Model(format!("path '{}' has no parent", path.display())))?;
    fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
    let tmp_name = format!(
        ".{}.tmp-{}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("out"),
        std::process::id()
    );
    let tmp = parent.join(tmp_name);
    {
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp)
            .map_err(|e| io(&tmp, e))?;
        f.write_all(bytes).map_err(|e| io(&tmp, e))?;
        f.sync_all().map_err(|e| io(&tmp, e))?;
    }
    if path.exists() {
        fs::remove_file(path).map_err(|e| io(path, e))?;
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io(path, e)
    })
}

fn copy_file_or_dir(src: &Path, dst: &Path) -> Result<()> {
    if src.is_dir() {
        fs::create_dir_all(dst).map_err(|e| io(dst, e))?;
        for entry in fs::read_dir(src).map_err(|e| io(src, e))? {
            let entry = entry.map_err(|e| io(src, e))?;
            copy_file_or_dir(&entry.path(), &dst.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
        }
        fs::copy(src, dst).map_err(|e| io(src, e))?;
        Ok(())
    }
}

fn is_foreign_dir(dir: &Path) -> bool {
    if !dir.exists() {
        return false;
    }
    let skill_md = dir.join("SKILL.md");
    if skill_md.is_file() {
        return match fs::read_to_string(&skill_md) {
            Ok(text) => ownership_marker(&text).is_none(),
            Err(_) => true,
        };
    }
    // Existing non-empty directory without a SKILL.md is not ours to overwrite.
    fs::read_dir(dir)
        .map(|mut it| it.next().is_some())
        .unwrap_or(true)
}

/// Atomic file/dir transaction. Backups are kept until every write and removal
/// succeeds; on any error all modified files and removed directories are restored.
pub fn run_transaction(jobs: Vec<(PathBuf, Vec<u8>)>, removals: Vec<PathBuf>) -> Result<()> {
    if jobs.is_empty() && removals.is_empty() {
        return Ok(());
    }
    // Place backup on the same filesystem as the first target (temp dir also fine
    // for copies; moved removals are restored via copy back if cross-device).
    let backup = TempDir::new("txn-backup", None)?;

    for (idx, (path, _)) in jobs.iter().enumerate() {
        if path.exists() {
            copy_file_or_dir(path, &backup.0.join(format!("job-{idx}")))?;
        }
    }
    for (idx, dir) in removals.iter().enumerate() {
        if dir.exists() {
            copy_file_or_dir(dir, &backup.0.join(format!("rem-{idx}")))?;
        }
    }

    let apply_result: Result<()> = (|| {
        for (path, bytes) in &jobs {
            write_synced_atomic(path, bytes)?;
        }
        for dir in &removals {
            if dir.exists() {
                fs::remove_dir_all(dir).map_err(|e| io(dir, e))?;
            }
        }
        Ok(())
    })();

    if let Err(e) = apply_result {
        let mut restore_err: Option<Error> = None;
        for (idx, (path, _)) in jobs.iter().enumerate().rev() {
            let b = backup.0.join(format!("job-{idx}"));
            if b.exists() {
                let _ = fs::remove_file(path);
                if let Err(re) = copy_file_or_dir(&b, path) {
                    restore_err = Some(re);
                }
            } else {
                let _ = fs::remove_file(path);
            }
        }
        for (idx, dir) in removals.iter().enumerate().rev() {
            let b = backup.0.join(format!("rem-{idx}"));
            if b.exists() {
                let _ = fs::remove_dir_all(dir);
                if let Err(re) = copy_file_or_dir(&b, dir) {
                    restore_err = Some(re);
                }
            }
        }
        return match restore_err {
            Some(re) => Err(Error::Io(format!(
                "transaction failed ({e}) AND rollback error: {re}"
            ))),
            None => Err(e),
        };
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct InstallOptions {
    pub source_root: PathBuf,
    pub domains: Vec<String>,
    pub theme: Option<String>,
    pub all: bool,
    pub include_draft: bool,
    pub router: bool,
    pub updater: bool,
    pub dry_run: bool,
    pub source_commit: String,
}

impl Default for InstallOptions {
    fn default() -> Self {
        Self {
            source_root: PathBuf::from("Domains"),
            domains: Vec::new(),
            theme: None,
            all: false,
            include_draft: false,
            router: false,
            updater: true,
            dry_run: false,
            source_commit: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeliveryReport {
    pub written: Vec<PathBuf>,
    pub domain_ids: Vec<String>,
    pub removed: Vec<PathBuf>,
    pub skipped_foreign: Vec<PathBuf>,
    pub dry_run: bool,
}

fn select_source_domains(opts: &InstallOptions) -> Result<Vec<PathBuf>> {
    if !opts.source_root.is_dir() {
        return Err(Error::Model(format!(
            "source tree '{}' does not exist",
            opts.source_root.display()
        )));
    }
    let has_selector = !opts.domains.is_empty() || opts.theme.is_some() || opts.all;
    if !has_selector {
        if opts.router {
            return Ok(Vec::new()); // explicit gateway-only install (spec 5.3)
        }
        return Err(Error::Model(
            "install requires an explicit selector: --domains a,b, --theme TAG, --all, or --router (never installs all skills silently)"
                .into(),
        ));
    }
    if let Some(t) = &opts.theme {
        if !is_known_theme(t) {
            return Err(Error::Model(format!("unknown theme tag '{t}'")));
        }
    }

    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut seen_ids = BTreeSet::new();
    if !opts.domains.is_empty() {
        for id in &opts.domains {
            let id = id.trim();
            if id.is_empty() {
                continue;
            }
            let dir = opts.source_root.join(id);
            if !dir.join("DOMAIN.textproto").is_file() {
                return Err(Error::Model(format!(
                    "requested domain '{id}' not found in {}",
                    opts.source_root.display()
                )));
            }
            let d = load_domain(&dir)?;
            if d.status == DomainStatus::Draft && !opts.include_draft {
                return Err(Error::Model(format!(
                    "domain '{id}' is draft; pass --include-draft to install draft domains explicitly"
                )));
            }
            if seen_ids.insert(d.id) {
                dirs.push(dir);
            }
        }
    }

    if opts.theme.is_some() || opts.all {
        for d in load_all(&opts.source_root)? {
            let eligible = if opts.all {
                d.status == DomainStatus::Active || opts.include_draft
            } else {
                opts.theme.as_deref() == Some(d.theme.as_str())
                    && (d.status == DomainStatus::Active || opts.include_draft)
            };
            if eligible && seen_ids.insert(d.id.clone()) {
                dirs.push(opts.source_root.join(&d.id));
            }
        }
    }
    dirs.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    Ok(dirs)
}

pub fn install(opts: &InstallOptions, skills_roots: &[PathBuf]) -> Result<DeliveryReport> {
    let selected_dirs = select_source_domains(opts)?;
    // Compile-gate ALL selected domains before writing any root (fail closed).
    let mut packs: Vec<(Domain, Vec<u8>)> = Vec::new();
    for dir in &selected_dirs {
        let (_id, bytes) = compile_domain_dir(dir, &opts.source_commit)?;
        let decoded = decode_pack(&bytes)?;
        packs.push((decoded, bytes));
    }

    let mut report = DeliveryReport {
        dry_run: opts.dry_run,
        ..DeliveryReport::default()
    };

    for root in skills_roots {
        // Refuse to overwrite foreign skill directories.
        for (d, _) in &packs {
            let target_dir = root.join(&d.id);
            if is_foreign_dir(&target_dir) {
                report.skipped_foreign.push(target_dir.clone());
                return Err(Error::Model(format!(
                    "refusing to overwrite foreign skill '{}' (no Lucid ownership marker)",
                    target_dir.display()
                )));
            }
        }
        let mut jobs: Vec<(PathBuf, Vec<u8>)> = Vec::new();
        for (d, bytes) in &packs {
            let dir = root.join(&d.id);
            let pack_path = dir.join("skill.pb");
            let skill_md = render_domain_skill_md(d, &pack_path.to_string_lossy());
            jobs.push((pack_path, bytes.clone()));
            jobs.push((dir.join("SKILL.md"), skill_md.into_bytes()));
            report.domain_ids.push(d.id.clone());
        }
        if opts.router {
            jobs.push((
                root.join(ROUTER_SKILL_NAME).join("SKILL.md"),
                router_skill_md().into_bytes(),
            ));
        }
        if opts.updater {
            jobs.push((
                root.join(UPDATER_SKILL_NAME).join("SKILL.md"),
                updater_skill_md().into_bytes(),
            ));
        }
        for (p, _) in &jobs {
            report.written.push(p.clone());
        }
        if !opts.dry_run {
            fs::create_dir_all(root).map_err(|e| io(root, e))?;
            run_transaction(jobs, Vec::new())?;
        }
    }
    report.domain_ids.sort();
    report.domain_ids.dedup();
    Ok(report)
}

/// Read installed `skill.pb` packs ONLY (never `.textproto` source trees).
/// Supports both `<root>/<domain>/skill.pb` folders and flat `<root>/*.skill.pb` files.
pub fn load_installed_packs(roots: &[PathBuf], include_draft: bool) -> Result<Vec<Domain>> {
    let mut by_id: BTreeMap<String, Domain> = BTreeMap::new();
    for root in roots {
        if !root.is_dir() {
            continue;
        }
        let mut entries: Vec<PathBuf> = Vec::new();
        for e in fs::read_dir(root).map_err(|e| io(root, e))? {
            let p = e.map_err(|e| io(root, e))?.path();
            let name = p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            if name.starts_with('.') {
                continue;
            }
            if p.is_dir() {
                let pb = p.join("skill.pb");
                if pb.is_file() {
                    entries.push(pb);
                }
            } else if name.ends_with(".skill.pb") || name.ends_with(".pb") {
                entries.push(p);
            }
        }
        entries.sort();
        for pb in entries {
            let bytes = fs::read(&pb).map_err(|e| io(&pb, e))?;
            let d = decode_pack(&bytes).map_err(|e| {
                Error::Model(format!(
                    "corrupt or incompatible pack {}: {e}",
                    pb.display()
                ))
            })?;
            if !include_draft && d.status == DomainStatus::Draft {
                continue;
            }
            by_id.entry(d.id.clone()).or_insert(d);
        }
    }
    Ok(by_id.into_values().collect())
}

pub fn default_harness_skill_roots() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut roots = Vec::new();
    for name in [
        "workbuddy-ai",
        "workbuddy",
        "claude",
        "codex",
        "cursor",
        "gemini",
        "agents",
    ] {
        let base = home.join(format!(".{name}"));
        if base.is_dir() {
            roots.push(base.join("skills"));
        }
    }
    if roots.is_empty() {
        roots.push(home.join(".lucid").join("skills"));
    }
    roots
}

#[derive(Debug, Clone)]
pub struct UpdateOptions {
    pub repo_url: String,
    pub git_ref: String,
    pub dry_run: bool,
}

impl Default for UpdateOptions {
    fn default() -> Self {
        Self {
            repo_url: DEFAULT_UPDATE_REPO.to_string(),
            git_ref: "main".to_string(),
            dry_run: false,
        }
    }
}

fn run_git(args: &[&str], cwd: Option<&Path>) -> Result<String> {
    // Point core.hooksPath at an empty directory we create so no fetched repo hooks
    // or global template hooks can execute.
    let hooks_dir = hooks_null_dir();
    fs::create_dir_all(&hooks_dir).map_err(|e| io(&hooks_dir, e))?;
    let mut full: Vec<String> = vec![
        "-c".into(),
        format!("core.hooksPath={}", hooks_dir.display()),
        // Keep checkout bytes identical to committed blobs so SHA-256 schema and
        // asset checks do not depend on host autocrlf settings.
        "-c".into(),
        "core.autocrlf=false".into(),
        "-c".into(),
        "core.eol=lf".into(),
    ];
    full.extend(args.iter().map(|s| (*s).to_string()));
    let mut command = Command::new("git");
    command.args(&full);
    if let Some(dir) = cwd {
        command.current_dir(dir);
    }
    let out = command
        .output()
        .map_err(|e| Error::Io(format!("failed to run git: {e}")))?;
    if !out.status.success() {
        return Err(Error::Model(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn hooks_null_dir() -> PathBuf {
    std::env::temp_dir().join("lucid-empty-hooks")
}

/// Fetch upstream truth, verify schema hash, compile with this binary's own
/// compiler, and atomically update installed Lucid domains with rollback.
pub fn update(opts: &UpdateOptions, skills_roots: &[PathBuf]) -> Result<DeliveryReport> {
    let temp = TempDir::new("update-fetch", None)?;
    let repo_posix = opts.repo_url.replace('\\', "/");
    // Clone into an empty subdirectory path.
    let clone_dir = temp.0.join("src");
    let clone_str = clone_dir.to_string_lossy().to_string();

    let branch_attempt = run_git(
        &[
            "clone",
            "--quiet",
            "--depth",
            "1",
            "--single-branch",
            "--branch",
            &opts.git_ref,
            &repo_posix,
            &clone_str,
        ],
        None,
    );
    if branch_attempt.is_err() {
        if clone_dir.exists() {
            fs::remove_dir_all(&clone_dir).map_err(|e| io(&clone_dir, e))?;
        }
        run_git(&["init", "--quiet", &clone_str], None)?;
        run_git(&["remote", "add", "origin", &repo_posix], Some(&clone_dir))?;
        run_git(
            &["fetch", "--quiet", "--depth", "1", "origin", &opts.git_ref],
            Some(&clone_dir),
        )?;
        run_git(&["checkout", "--quiet", "FETCH_HEAD"], Some(&clone_dir))?;
    }

    let commit_sha = run_git(&["rev-parse", "HEAD"], Some(&clone_dir))?;

    // Schema compatibility check: running binary SCHEMA_HASH must equal sha256 of fetched lucid.proto.
    let proto_path = clone_dir.join("Schema").join("lucid.proto");
    if !proto_path.is_file() {
        return Err(Error::Model(
            "upstream ref has no Schema/lucid.proto".into(),
        ));
    }
    let proto_bytes = fs::read(&proto_path).map_err(|e| io(&proto_path, e))?;
    let upstream_schema_hash = sha256_hex(&proto_bytes);
    if upstream_schema_hash != super::SCHEMA_HASH {
        return Err(Error::Model(format!(
            "schema mismatch: upstream lucid.proto hash {upstream_schema_hash} != running binary schema hash {}. Refusing to update; rebuild lucid for this schema.",
            super::SCHEMA_HASH
        )));
    }

    let domains_root = clone_dir.join("Domains");
    // Required default gates: L1+L2 on all, L3+L4 on active (using running binary code only).
    let (count, issues) = check_corpus_tiers(
        &domains_root,
        &[GateTier::L1, GateTier::L2, GateTier::L3, GateTier::L4],
        true,
    );
    if count == 0 || !issues.is_empty() {
        let preview: Vec<String> = issues
            .iter()
            .take(10)
            .map(|i| format!("{} {}: {}", i.tier.as_str(), i.path, i.message))
            .collect();
        return Err(Error::Model(format!(
            "upstream domain gate failed ({} issue(s)); refusing to install ungated packs:\n{}",
            issues.len(),
            preview.join("\n")
        )));
    }

    let upstream_all = load_all(&domains_root)?;
    let upstream_map: BTreeMap<String, &PathBuf> = upstream_all
        .iter()
        .map(|d| (d.id.clone(), &domains_root))
        .collect();
    let mut compiled_cache: BTreeMap<String, (Domain, Vec<u8>)> = BTreeMap::new();

    let mut report = DeliveryReport {
        dry_run: opts.dry_run,
        ..DeliveryReport::default()
    };

    for root in skills_roots {
        if !root.is_dir() {
            continue;
        }
        let mut root_jobs: Vec<(PathBuf, Vec<u8>)> = Vec::new();
        let mut root_removals: Vec<PathBuf> = Vec::new();

        let mut dirs: Vec<PathBuf> = Vec::new();
        for e in fs::read_dir(root).map_err(|e| io(root, e))? {
            let p = e.map_err(|e| io(root, e))?.path();
            if p.is_dir() {
                dirs.push(p);
            }
        }
        dirs.sort();

        for dir in dirs {
            let skill_md_path = dir.join("SKILL.md");
            let text = fs::read_to_string(&skill_md_path).unwrap_or_default();
            let marker = ownership_marker(&text);
            let folder_name = dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();

            if marker == Some("lucid: domain") {
                // Installed domain: check its current status from binary pack when present.
                let installed_is_draft = fs::read(dir.join("skill.pb"))
                    .ok()
                    .and_then(|b| decode_pack(&b).ok())
                    .map(|d| d.status == DomainStatus::Draft)
                    .unwrap_or(false);

                let eligible = if installed_is_draft {
                    upstream_map.contains_key(&folder_name)
                } else {
                    upstream_all
                        .iter()
                        .any(|d| d.id == folder_name && d.status == DomainStatus::Active)
                };

                if !eligible {
                    // No longer in managed upstream set -> remove (owned marker only).
                    root_removals.push(dir.clone());
                    report.removed.push(dir);
                    continue;
                }

                if !compiled_cache.contains_key(&folder_name) {
                    // Compile with THIS binary's compiler; check required tiers for its upstream status.
                    let dir_up = domains_root.join(&folder_name);
                    // Domain was verified by corpus gate above; compile deterministically
                    // with this running binary's compiler.
                    let (_, bytes) = compile_domain_dir(&dir_up, &commit_sha)?;
                    let decoded = decode_pack(&bytes)?;
                    compiled_cache.insert(folder_name.clone(), (decoded, bytes));
                }
                let (d, bytes) = &compiled_cache[&folder_name];
                let new_pack_path = dir.join("skill.pb");
                let new_md = render_domain_skill_md(d, &new_pack_path.to_string_lossy());
                root_jobs.push((new_pack_path.clone(), bytes.clone()));
                root_jobs.push((skill_md_path.clone(), new_md.into_bytes()));
                report.written.push(new_pack_path);
                report.written.push(skill_md_path);
                report.domain_ids.push(d.id.clone());
            } else if marker == Some("lucid: router") {
                root_jobs.push((skill_md_path.clone(), router_skill_md().into_bytes()));
                report.written.push(skill_md_path);
            } else if marker == Some("lucid: updater") {
                root_jobs.push((skill_md_path.clone(), updater_skill_md().into_bytes()));
                report.written.push(skill_md_path);
            } else if is_foreign_dir(&dir) {
                report.skipped_foreign.push(dir);
            }
        }

        if !opts.dry_run {
            run_transaction(root_jobs, root_removals)?;
        }
    }
    report.domain_ids.sort();
    report.domain_ids.dedup();
    Ok(report)
}

/// Open a file and sync (helper exposed for callers/tests checking fsync behavior).
pub fn sync_file(path: &Path) -> Result<()> {
    File::open(path)
        .map_err(|e| io(path, e))?
        .sync_all()
        .map_err(|e| io(path, e))
}
