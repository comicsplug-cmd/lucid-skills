//! Canonical v6 folder loader for the authoring repository (SYSTEM.md section 1.7).
//!
//! Disk manifests (`DOMAIN.textproto`, `COMPONENT.textproto`, `PRINCIPLE.textproto`)
//! never embed child collections or source stores; this loader populates those
//! compiled fields from folders in deterministic sorted order.

use super::gate::{GateIssue, GateTier};
use super::generated::{Component, Domain, Guide, Principle, RoutingSuite, Source};
use crate::error::{Error, Result};
use crate::textproto::Record;
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

pub(crate) fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| io(path, e))
}

pub(crate) fn folder_name(dir: &Path) -> String {
    dir.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

pub(crate) fn file_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

pub(crate) fn sorted_dirs(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let path = entry.map_err(|e| io(dir, e))?.path();
        if path.is_dir() {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

pub(crate) fn sorted_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let path = entry.map_err(|e| io(dir, e))?.path();
        if path.is_file() {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

pub(crate) fn is_textproto(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()) == Some("textproto")
}

fn has_field(record: &Record, name: &str) -> bool {
    record.fields.iter().any(|(k, _)| k == name)
}

fn parse_manifest<T>(
    path: &Path,
    forbidden_inline: &[&str],
    from_record: fn(&mut Record) -> Result<T>,
) -> Result<T> {
    let text = read_text(path)?;
    let mut record = Record::parse(&text)?;
    for name in forbidden_inline {
        if has_field(&record, name) {
            return Err(Error::Model(format!(
                "field '{name}' must not be embedded on disk; keep records in folders"
            )));
        }
    }
    from_record(&mut record).map_err(|e| Error::Model(format!("{}: {e}", path.display())))
}

pub fn load_source_file(path: &Path) -> Result<Source> {
    let s: Source = parse_manifest(path, &[], Source::from_record)?;
    let stem = file_stem(path);
    if stem != s.id {
        return Err(Error::Model(format!(
            "{}: file stem '{stem}' does not match source id '{}'",
            path.display(),
            s.id
        )));
    }
    Ok(s)
}

pub fn load_guide_file(path: &Path) -> Result<Guide> {
    let g: Guide = parse_manifest(path, &[], Guide::from_record)?;
    let stem = file_stem(path);
    if stem != g.id {
        return Err(Error::Model(format!(
            "{}: file stem '{stem}' does not match guide id '{}'",
            path.display(),
            g.id
        )));
    }
    Ok(g)
}

pub fn load_principle_dir(dir: &Path) -> Result<Principle> {
    let mut p: Principle = parse_manifest(
        &dir.join("PRINCIPLE.textproto"),
        &["guides"],
        Principle::from_record,
    )?;
    let name = folder_name(dir);
    if p.id != name {
        return Err(Error::Model(format!(
            "{}: folder name '{name}' does not match principle id '{}'",
            dir.display(),
            p.id
        )));
    }
    for path in sorted_files(&dir.join("Guides"))?
        .into_iter()
        .filter(|p| is_textproto(p))
    {
        p.guides.push(load_guide_file(&path)?);
    }
    Ok(p)
}

pub fn load_component_dir(dir: &Path) -> Result<Component> {
    let mut c: Component = parse_manifest(
        &dir.join("COMPONENT.textproto"),
        &["principles"],
        Component::from_record,
    )?;
    let name = folder_name(dir);
    if c.id != name {
        return Err(Error::Model(format!(
            "{}: folder name '{name}' does not match component id '{}'",
            dir.display(),
            c.id
        )));
    }
    for pdir in sorted_dirs(&dir.join("Principles"))? {
        c.principles.push(load_principle_dir(&pdir)?);
    }
    Ok(c)
}

pub fn is_component_dir_name(name: &str) -> bool {
    !matches!(
        name,
        "Standards" | "Practitioner-Notes" | "Assets" | "Evals"
    ) && !name.starts_with('.')
}

/// Load one v6 domain directory strictly. Fails on the first schema or layout error.
/// Child collections are sorted by ID so wire encoding is canonical and repeatable.
pub fn load_domain(dir: &Path) -> Result<Domain> {
    if !dir.join("DOMAIN.textproto").is_file() {
        return Err(Error::Model(format!(
            "{}: missing DOMAIN.textproto (not a v6 domain directory)",
            dir.display()
        )));
    }
    let mut d: Domain = parse_manifest(
        &dir.join("DOMAIN.textproto"),
        &["components", "standards", "practitioner_notes"],
        Domain::from_record,
    )?;
    let name = folder_name(dir);
    if d.id != name {
        return Err(Error::Model(format!(
            "{}: folder name '{name}' does not match domain id '{}'",
            dir.display(),
            d.id
        )));
    }

    for path in sorted_files(&dir.join("Standards"))?
        .into_iter()
        .filter(|p| is_textproto(p))
    {
        d.standards.push(load_source_file(&path)?);
    }
    for path in sorted_files(&dir.join("Practitioner-Notes"))?
        .into_iter()
        .filter(|p| is_textproto(p))
    {
        d.practitioner_notes.push(load_source_file(&path)?);
    }

    for entry in sorted_dirs(dir)? {
        let cname = folder_name(&entry);
        if is_component_dir_name(&cname) {
            d.components.push(load_component_dir(&entry)?);
        }
    }

    // Canonical deterministic list order.
    d.standards.sort_by(|a, b| a.id.cmp(&b.id));
    d.practitioner_notes.sort_by(|a, b| a.id.cmp(&b.id));
    d.components.sort_by(|a, b| a.id.cmp(&b.id));
    for c in &mut d.components {
        c.principles.sort_by(|a, b| a.id.cmp(&b.id));
        for p in &mut c.principles {
            p.guides.sort_by(|a, b| a.id.cmp(&b.id));
        }
    }
    Ok(d)
}

/// Discover v6 domain directories directly under `Domains/` (flat layout).
pub fn domain_dirs(domains_root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for dir in sorted_dirs(domains_root)? {
        let name = folder_name(&dir);
        if name.starts_with('.') {
            continue;
        }
        if dir.join("DOMAIN.textproto").is_file() || dir.join("SKILL.textproto").is_file() {
            out.push(dir);
        }
    }
    Ok(out)
}

/// Load all v6 domains under `Domains/`, sorted by domain ID.
pub fn load_all(domains_root: &Path) -> Result<Vec<Domain>> {
    let mut out = Vec::new();
    for dir in domain_dirs(domains_root)? {
        out.push(load_domain(&dir)?);
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

pub fn load_routing_suite(path: &Path) -> Result<RoutingSuite> {
    parse_manifest(path, &[], RoutingSuite::from_record)
}

/// Find storage-banned files anywhere under `root`: `.json`, `.jsonl`, `Default.md`.
pub fn find_banned_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir).map_err(|e| io(&dir, e))? {
            let path = entry.map_err(|e| io(&dir, e))?.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if name.ends_with(".json") || name.ends_with(".jsonl") || name == "default.md" {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

// ---------------------------------------------------------------------------
// Best-effort inspection used by the L1/L2 gates to report all issues per tier.
// ---------------------------------------------------------------------------

pub struct Inspection {
    pub domain: Domain,
    pub issues: Vec<GateIssue>,
}

struct Ctx {
    domain_dir: PathBuf,
    issues: Vec<GateIssue>,
}

impl Ctx {
    fn err(&mut self, tier: GateTier, path: impl Into<String>, msg: impl Into<String>) {
        self.issues
            .push(GateIssue::new(tier, path.into(), msg.into()));
    }

    fn display_path(&self, p: &Path) -> String {
        p.strip_prefix(&self.domain_dir)
            .map(|rel| format!("{}/{}", folder_name(&self.domain_dir), rel.display()))
            .unwrap_or_else(|_| p.display().to_string())
    }

    fn inspect_source_store(
        &mut self,
        dir: &Path,
        label: &str,
        normative_store: bool,
    ) -> Vec<Source> {
        let mut out = Vec::new();
        if !dir.exists() {
            return out;
        }
        for sub in match sorted_dirs(dir) {
            Ok(s) => s,
            Err(e) => {
                self.err(GateTier::L1, self.display_path(dir), e.to_string());
                Vec::new()
            }
        } {
            let sp = self.display_path(&sub);
            self.err(
                GateTier::L1,
                sp,
                format!("unexpected subdirectory inside {label}/; sources must be flat .textproto files"),
            );
        }
        for file in match sorted_files(dir) {
            Ok(f) => f,
            Err(e) => {
                self.err(GateTier::L1, self.display_path(dir), e.to_string());
                Vec::new()
            }
        } {
            let fp = self.display_path(&file);
            if !is_textproto(&file) {
                self.err(
                    GateTier::L1,
                    &fp,
                    format!("only .textproto source records belong in {label}/ (move artifacts to Assets/)"),
                );
                continue;
            }
            let text = match read_text(&file) {
                Ok(t) => t,
                Err(e) => {
                    self.err(GateTier::L1, &fp, e.to_string());
                    continue;
                }
            };
            let mut record = match Record::parse(&text) {
                Ok(r) => r,
                Err(e) => {
                    self.err(
                        GateTier::L1,
                        &fp,
                        format!("strict textproto parse failed: {e}"),
                    );
                    continue;
                }
            };
            match Source::from_record(&mut record) {
                Ok(s) => {
                    if s.kind.is_normative() != normative_store {
                        self.err(
                            GateTier::L1,
                            &fp,
                            format!(
                                "source kind '{}' does not belong in {label}/ (section 1.6)",
                                s.kind.as_str_name()
                            ),
                        );
                    }
                    if file_stem(&file) != s.id {
                        self.err(
                            GateTier::L1,
                            &fp,
                            format!(
                                "file stem '{}' does not equal source id '{}'",
                                file_stem(&file),
                                s.id
                            ),
                        );
                    }
                    out.push(s);
                }
                Err(e) => self.err(GateTier::L1, &fp, format!("invalid Source record: {e}")),
            }
        }
        out
    }

    fn inspect_guides(&mut self, guides_dir: &Path) -> Vec<Guide> {
        let mut out = Vec::new();
        if !guides_dir.exists() {
            self.err(
                GateTier::L1,
                self.display_path(guides_dir),
                "principle is missing Guides/ directory",
            );
            return out;
        }
        for sub in sorted_dirs(guides_dir).unwrap_or_default() {
            self.err(
                GateTier::L1,
                self.display_path(&sub),
                "unexpected directory inside Guides/",
            );
        }
        for file in sorted_files(guides_dir).unwrap_or_default() {
            let gp = self.display_path(&file);
            if !is_textproto(&file) {
                self.err(
                    GateTier::L1,
                    &gp,
                    "only .textproto guide files belong in Guides/",
                );
                continue;
            }
            let text = match read_text(&file) {
                Ok(t) => t,
                Err(e) => {
                    self.err(GateTier::L1, &gp, e.to_string());
                    continue;
                }
            };
            let mut record = match Record::parse(&text) {
                Ok(r) => r,
                Err(e) => {
                    self.err(
                        GateTier::L1,
                        &gp,
                        format!("strict textproto parse failed: {e}"),
                    );
                    continue;
                }
            };
            match Guide::from_record(&mut record) {
                Ok(g) => {
                    if file_stem(&file) != g.id {
                        self.err(
                            GateTier::L1,
                            &gp,
                            format!(
                                "file stem '{}' does not equal guide id '{}'",
                                file_stem(&file),
                                g.id
                            ),
                        );
                    }
                    out.push(g);
                }
                Err(e) => self.err(GateTier::L1, &gp, format!("invalid Guide record: {e}")),
            }
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    fn inspect_principle(&mut self, dir: &Path) -> Principle {
        let pp = dir.join("PRINCIPLE.textproto");
        let mut p = Principle {
            id: folder_name(dir),
            ..Principle::default()
        };
        if !pp.is_file() {
            self.err(
                GateTier::L1,
                self.display_path(&pp),
                "missing PRINCIPLE.textproto",
            );
        } else {
            self.check_only_entries(dir, &["PRINCIPLE.textproto"], &["Guides"], "principle");
            match read_text(&pp)
                .map_err(|e| e.to_string())
                .and_then(|t| Record::parse(&t).map_err(|e| e.to_string()))
            {
                Ok(mut record) => {
                    if has_field(&record, "guides") {
                        self.err(
                            GateTier::L1,
                            self.display_path(&pp),
                            "field 'guides' must not be embedded in PRINCIPLE.textproto",
                        );
                    }
                    match Principle::from_record(&mut record) {
                        Ok(parsed) => {
                            if parsed.id != folder_name(dir) {
                                self.err(
                                    GateTier::L1,
                                    self.display_path(&pp),
                                    format!(
                                        "principle id '{}' does not equal folder name '{}'",
                                        parsed.id,
                                        folder_name(dir)
                                    ),
                                );
                            }
                            p = parsed;
                        }
                        Err(e) => self.err(
                            GateTier::L1,
                            self.display_path(&pp),
                            format!("invalid Principle record: {e}"),
                        ),
                    }
                }
                Err(e) => self.err(
                    GateTier::L1,
                    self.display_path(&pp),
                    format!("parse failed: {e}"),
                ),
            }
        }
        p.guides = self.inspect_guides(&dir.join("Guides"));
        p
    }

    fn inspect_component(&mut self, dir: &Path) -> Component {
        let cp = dir.join("COMPONENT.textproto");
        let mut c = Component {
            id: folder_name(dir),
            ..Component::default()
        };
        if !cp.is_file() {
            self.err(
                GateTier::L1,
                self.display_path(&cp),
                "missing COMPONENT.textproto",
            );
        } else {
            self.check_only_entries(dir, &["COMPONENT.textproto"], &["Principles"], "component");
            match read_text(&cp)
                .map_err(|e| e.to_string())
                .and_then(|t| Record::parse(&t).map_err(|e| e.to_string()))
            {
                Ok(mut record) => {
                    if has_field(&record, "principles") {
                        self.err(
                            GateTier::L1,
                            self.display_path(&cp),
                            "field 'principles' must not be embedded in COMPONENT.textproto",
                        );
                    }
                    match Component::from_record(&mut record) {
                        Ok(parsed) => {
                            if parsed.id != folder_name(dir) {
                                self.err(
                                    GateTier::L1,
                                    self.display_path(&cp),
                                    format!(
                                        "component id '{}' does not equal folder name '{}'",
                                        parsed.id,
                                        folder_name(dir)
                                    ),
                                );
                            }
                            c = parsed;
                        }
                        Err(e) => self.err(
                            GateTier::L1,
                            self.display_path(&cp),
                            format!("invalid Component record: {e}"),
                        ),
                    }
                }
                Err(e) => self.err(
                    GateTier::L1,
                    self.display_path(&cp),
                    format!("parse failed: {e}"),
                ),
            }
        }
        let pdir = dir.join("Principles");
        if !pdir.is_dir() {
            self.err(
                GateTier::L1,
                self.display_path(&pdir),
                "component is missing Principles/ directory",
            );
        }
        for file in sorted_files(&pdir).unwrap_or_default() {
            self.err(
                GateTier::L1,
                self.display_path(&file),
                "unexpected file inside Principles/ (expected principle directories)",
            );
        }
        for sub in sorted_dirs(&pdir).unwrap_or_default() {
            c.principles.push(self.inspect_principle(&sub));
        }
        c.principles.sort_by(|a, b| a.id.cmp(&b.id));
        c
    }

    fn check_only_entries(
        &mut self,
        dir: &Path,
        allowed_files: &[&str],
        allowed_dirs: &[&str],
        kind: &str,
    ) {
        for file in sorted_files(dir).unwrap_or_default() {
            let name = file_name_str(&file);
            if !allowed_files.contains(&name.as_str()) {
                self.err(
                    GateTier::L1,
                    self.display_path(&file),
                    format!("unexpected file '{name}' in {kind} directory (section 1.7 layout)"),
                );
            }
        }
        for sub in sorted_dirs(dir).unwrap_or_default() {
            let name = folder_name(&sub);
            if !allowed_dirs.contains(&name.as_str()) {
                self.err(
                    GateTier::L1,
                    self.display_path(&sub),
                    format!(
                        "unexpected directory '{name}' in {kind} directory (section 1.7 layout)"
                    ),
                );
            }
        }
    }

    fn inspect_domain(&mut self, dir: &Path) -> Domain {
        let dp = dir.join("DOMAIN.textproto");
        let mut d = Domain {
            id: folder_name(dir),
            ..Domain::default()
        };
        if !dp.is_file() {
            self.err(
                GateTier::L1,
                self.display_path(&dp),
                "missing DOMAIN.textproto",
            );
        } else {
            match read_text(&dp)
                .map_err(|e| e.to_string())
                .and_then(|t| Record::parse(&t).map_err(|e| e.to_string()))
            {
                Ok(mut record) => {
                    for inline in ["components", "standards", "practitioner_notes"] {
                        if has_field(&record, inline) {
                            self.err(
                                GateTier::L1,
                                self.display_path(&dp),
                                format!(
                                    "field '{inline}' must not be embedded in DOMAIN.textproto"
                                ),
                            );
                        }
                    }
                    let has_status = has_field(&record, "status");
                    match Domain::from_record(&mut record) {
                        Ok(parsed) => {
                            if !has_status || parsed.status == super::DomainStatus::Unspecified {
                                self.err(
                                    GateTier::L1,
                                    self.display_path(&dp),
                                    "required scalar field 'status' is missing or unspecified",
                                );
                            }
                            if parsed.id != folder_name(dir) {
                                self.err(
                                    GateTier::L1,
                                    self.display_path(&dp),
                                    format!(
                                        "domain id '{}' does not equal folder name '{}'",
                                        parsed.id,
                                        folder_name(dir)
                                    ),
                                );
                            }
                            d = parsed;
                        }
                        Err(e) => self.err(
                            GateTier::L1,
                            self.display_path(&dp),
                            format!("invalid Domain record: {e}"),
                        ),
                    }
                }
                Err(e) => self.err(
                    GateTier::L1,
                    self.display_path(&dp),
                    format!("parse failed: {e}"),
                ),
            }
        }

        if dp.is_file() {
            for file in sorted_files(dir).unwrap_or_default() {
                let name = file_name_str(&file);
                if name != "DOMAIN.textproto" {
                    self.err(
                        GateTier::L1,
                        self.display_path(&file),
                        format!(
                            "unexpected file '{name}' in domain directory (section 1.7 layout)"
                        ),
                    );
                }
            }
            for sub in sorted_dirs(dir).unwrap_or_default() {
                let name = folder_name(&sub);
                if !is_component_dir_name(&name)
                    && !matches!(
                        name.as_str(),
                        "Standards" | "Practitioner-Notes" | "Assets" | "Evals"
                    )
                {
                    self.err(
                        GateTier::L1,
                        self.display_path(&sub),
                        format!("unexpected directory '{name}' in domain directory (section 1.7 layout)"),
                    );
                }
            }
        }

        d.standards = self.inspect_source_store(&dir.join("Standards"), "Standards", true);
        d.practitioner_notes =
            self.inspect_source_store(&dir.join("Practitioner-Notes"), "Practitioner-Notes", false);

        for entry in sorted_dirs(dir).unwrap_or_default() {
            let name = folder_name(&entry);
            if is_component_dir_name(&name) {
                d.components.push(self.inspect_component(&entry));
            }
        }

        if let Some(suite_path) = optional_routing_path(dir) {
            let sp = self.display_path(&suite_path);
            match read_text(&suite_path)
                .map_err(|e| e.to_string())
                .and_then(|t| RoutingSuite::from_textproto(&t).map_err(|e| e.to_string()))
            {
                Ok(suite) if suite.domain != d.id => self.err(
                    GateTier::L1,
                    &sp,
                    format!(
                        "RoutingSuite.domain '{}' does not equal domain id '{}'",
                        suite.domain, d.id
                    ),
                ),
                Ok(_) => {}
                Err(e) => self.err(GateTier::L1, &sp, format!("invalid RoutingSuite: {e}")),
            }
        }
        if dir.join("Evals").is_dir() {
            for sub in sorted_dirs(&dir.join("Evals")).unwrap_or_default() {
                self.err(
                    GateTier::L1,
                    self.display_path(&sub),
                    "unexpected directory inside Evals/",
                );
            }
            for file in sorted_files(&dir.join("Evals")).unwrap_or_default() {
                if !is_textproto(&file) {
                    self.err(
                        GateTier::L1,
                        self.display_path(&file),
                        "eval records must be .textproto files, never JSON or other formats",
                    );
                }
            }
        }

        d.standards.sort_by(|a, b| a.id.cmp(&b.id));
        d.practitioner_notes.sort_by(|a, b| a.id.cmp(&b.id));
        d.components.sort_by(|a, b| a.id.cmp(&b.id));
        for c in &mut d.components {
            c.principles.sort_by(|a, b| a.id.cmp(&b.id));
            for p in &mut c.principles {
                p.guides.sort_by(|a, b| a.id.cmp(&b.id));
            }
        }
        d
    }
}

fn file_name_str(p: &Path) -> String {
    p.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

fn optional_routing_path(dir: &Path) -> Option<PathBuf> {
    let p = dir.join("Evals").join("routing.textproto");
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

/// Inspect a domain directory without failing fast, collecting all L1 storage
/// issues alongside the best-effort loaded model for L2 graph checks.
pub fn inspect_domain_dir(dir: &Path) -> Inspection {
    let mut ctx = Ctx {
        domain_dir: dir.to_path_buf(),
        issues: Vec::new(),
    };
    let domain = ctx.inspect_domain(dir);
    Inspection {
        domain,
        issues: ctx.issues,
    }
}
