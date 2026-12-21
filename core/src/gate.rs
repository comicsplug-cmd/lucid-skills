use crate::model::{Guide, Skill, Source};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub path: String,
    pub message: String,
}

impl Issue {
    fn new(path: impl Into<String>, message: impl Into<String>) -> Issue {
        Issue {
            path: path.into(),
            message: message.into(),
        }
    }
}

fn valid_ident(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn valid_language(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '+' | '#' | '-' | '_' | '.')
        })
}

fn placeholder_id(id: &str) -> bool {
    id.starts_with("example-")
}

fn check_source(path: &str, s: &Source, issues: &mut Vec<Issue>) {
    if !valid_ident(&s.id) {
        issues.push(Issue::new(
            path,
            format!("source id '{}' is not valid", s.id),
        ));
    }
    if placeholder_id(&s.id) {
        issues.push(Issue::new(
            path,
            format!("source id '{}' is a placeholder", s.id),
        ));
    }
    if s.title.trim().is_empty() {
        issues.push(Issue::new(path, format!("source '{}' has no title", s.id)));
    }
    if s.locator.trim().is_empty() {
        issues.push(Issue::new(
            path,
            format!("source '{}' has no locator", s.id),
        ));
    }
    if s.quote.trim().is_empty() {
        issues.push(Issue::new(path, format!("source '{}' has no quote", s.id)));
    }
    if s.url.trim().is_empty() && s.path.trim().is_empty() {
        issues.push(Issue::new(
            path,
            format!("source '{}' needs a url or a path", s.id),
        ));
    }
}

fn guide_fingerprint(g: &Guide) -> String {
    let mut out = String::new();
    out.push_str(&g.title);
    out.push('\u{1f}');
    out.push_str(&g.when);
    for step in &g.steps {
        out.push('\u{1e}');
        out.push_str(step);
    }
    for block in &g.code {
        out.push('\u{1e}');
        out.push_str("code:");
        out.push_str(&block.language);
        out.push(':');
        out.push_str(&block.body);
    }
    for pitfall in &g.pitfalls {
        out.push('\u{1e}');
        out.push_str("pitfall:");
        out.push_str(pitfall);
    }
    for verify in &g.verify {
        out.push('\u{1e}');
        out.push_str("verify:");
        out.push_str(verify);
    }
    out
}

/// Fail-closed validation of one compiled domain model.
pub fn validate(skill: &Skill) -> Vec<Issue> {
    let mut issues = Vec::new();
    let dpath = format!("Domains/{}", skill.domain);
    if !valid_ident(&skill.domain) {
        issues.push(Issue::new(&dpath, "domain id is not valid"));
    }
    if skill.description.trim().is_empty() {
        issues.push(Issue::new(&dpath, "description is empty"));
    }
    if skill.preamble.trim().is_empty() {
        issues.push(Issue::new(&dpath, "preamble is empty"));
    }
    if skill.components.is_empty() {
        issues.push(Issue::new(&dpath, "domain has no components"));
    }

    let mut languages = BTreeSet::new();
    for language in &skill.code_languages {
        if !valid_language(language) {
            issues.push(Issue::new(
                &dpath,
                format!("code language '{language}' is not valid"),
            ));
        }
        if !languages.insert(language.as_str()) {
            issues.push(Issue::new(
                &dpath,
                format!("duplicate code language '{language}'"),
            ));
        }
    }

    let mut source_ids: BTreeSet<&str> = BTreeSet::new();
    let mut source_bodies: BTreeMap<String, String> = BTreeMap::new();
    for (kind, dir, sources) in [
        ("standard", "Standards", &skill.standards),
        (
            "practitioner note",
            "Practitioner-Notes",
            &skill.practitioner_notes,
        ),
    ] {
        for s in sources {
            let spath = format!("{dpath}/{dir}/{}", s.id);
            check_source(&spath, s, &mut issues);
            if !source_ids.insert(s.id.as_str()) {
                issues.push(Issue::new(
                    &spath,
                    format!("duplicate {kind} id '{}' in domain store", s.id),
                ));
            }
            let body = format!(
                "{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}",
                s.title, s.url, s.locator, s.quote, s.path
            );
            if let Some(first) = source_bodies.insert(body, spath.clone()) {
                issues.push(Issue::new(
                    &spath,
                    format!("duplicate source body (same as {first})"),
                ));
            }
        }
    }

    let mut component_ids = BTreeSet::new();
    let mut guide_ids = BTreeSet::new();
    for component in &skill.components {
        let cpath = format!("{dpath}/{}", component.id);
        if !valid_ident(&component.id) {
            issues.push(Issue::new(&cpath, "component id is not valid"));
        }
        if !component_ids.insert(component.id.as_str()) {
            issues.push(Issue::new(&cpath, "duplicate component id"));
        }
        if component.summary.trim().is_empty() {
            issues.push(Issue::new(&cpath, "component summary is empty"));
        }
        if component.principles.is_empty() {
            issues.push(Issue::new(&cpath, "component has no principles"));
        }

        let mut principle_ids = BTreeSet::new();
        let mut law_names = BTreeSet::new();
        for principle in &component.principles {
            let ppath = format!("{cpath}/Principles/{}", principle.id);
            if !valid_ident(&principle.id) {
                issues.push(Issue::new(&ppath, "principle id is not valid"));
            }
            if placeholder_id(&principle.id) {
                issues.push(Issue::new(&ppath, "principle id is a placeholder"));
            }
            if !principle_ids.insert(principle.id.as_str()) {
                issues.push(Issue::new(&ppath, "duplicate principle id in component"));
            }
            if !law_names.insert(principle.name.as_str()) {
                issues.push(Issue::new(&ppath, "duplicate principle name in component"));
            }
            for (field, value) in [
                ("name", &principle.name),
                ("law", &principle.law),
                ("why", &principle.why),
                ("how", &principle.how),
                ("deliberate_break", &principle.deliberate_break),
            ] {
                if value.trim().is_empty() {
                    issues.push(Issue::new(&ppath, format!("{field} is empty")));
                }
            }
            if principle.law.chars().count() > 200 {
                issues.push(Issue::new(&ppath, "law is longer than 200 characters"));
            }

            let mut held_sources: BTreeSet<&str> = BTreeSet::new();
            let mut resolved_sources = 0usize;
            for (field, refs) in [
                ("standards", &principle.standards),
                ("practitioner_notes", &principle.practitioner_notes),
            ] {
                for sid in refs {
                    if !source_ids.contains(sid.as_str()) {
                        issues.push(Issue::new(
                            &ppath,
                            format!("{field} references unknown source '{sid}'"),
                        ));
                    } else {
                        resolved_sources += 1;
                    }
                    if !held_sources.insert(sid.as_str()) {
                        issues.push(Issue::new(
                            &ppath,
                            format!("duplicate {field} reference '{sid}'"),
                        ));
                    }
                }
            }
            if resolved_sources == 0 {
                issues.push(Issue::new(
                    &ppath,
                    "principle has no standard and no practitioner's note",
                ));
            }

            if principle.guides.is_empty() {
                issues.push(Issue::new(&ppath, "principle has no guide"));
            } else if principle.guides.len() > 1 {
                issues.push(Issue::new(
                    &ppath,
                    format!(
                        "principle has {} guides; exactly one is required",
                        principle.guides.len()
                    ),
                ));
            }

            for guide in &principle.guides {
                let gpath = format!("{ppath}/Guides/{}", guide.id);
                if !valid_ident(&guide.id) {
                    issues.push(Issue::new(&gpath, "guide id is not valid"));
                }
                if placeholder_id(&guide.id) {
                    issues.push(Issue::new(&gpath, "guide id is a placeholder"));
                }
                if !guide_ids.insert(guide.id.as_str()) {
                    issues.push(Issue::new(&gpath, "duplicate guide id in domain"));
                }
                if guide.title.trim().is_empty() {
                    issues.push(Issue::new(&gpath, "guide title is empty"));
                }
                if guide.when.trim().is_empty() {
                    issues.push(Issue::new(&gpath, "guide has no when clause"));
                }
                if guide.steps.is_empty() {
                    issues.push(Issue::new(&gpath, "guide has no steps"));
                }
                for block in &guide.code {
                    if block.body.trim().is_empty() {
                        issues.push(Issue::new(&gpath, "code block body is empty"));
                    }
                    if block.language.trim().is_empty() {
                        issues.push(Issue::new(&gpath, "code block has no language"));
                    } else if !languages.contains(block.language.as_str()) {
                        issues.push(Issue::new(
                            &gpath,
                            format!(
                                "code language '{}' is not declared in code_languages",
                                block.language
                            ),
                        ));
                    }
                }
                if guide.pitfalls.is_empty() {
                    issues.push(Issue::new(&gpath, "guide has no pitfalls"));
                }
                if guide.verify.is_empty() {
                    issues.push(Issue::new(&gpath, "guide has no verify step"));
                }
                if guide.sources.is_empty() {
                    issues.push(Issue::new(&gpath, "guide cites no source"));
                }
                for sid in &guide.sources {
                    if !held_sources.contains(sid.as_str()) {
                        issues.push(Issue::new(
                            &gpath,
                            format!("guide cites source '{sid}' not held by its principle"),
                        ));
                    }
                }
            }
        }
    }
    issues
}

/// Fail-closed validation that spans every domain in the corpus.
pub fn validate_corpus(skills: &[Skill]) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut guide_ids: BTreeMap<&str, String> = BTreeMap::new();
    let mut bodies: BTreeMap<String, String> = BTreeMap::new();
    for skill in skills {
        for component in &skill.components {
            for principle in &component.principles {
                for guide in &principle.guides {
                    let path = format!(
                        "Domains/{}/{}/Principles/{}/Guides/{}",
                        skill.domain, component.id, principle.id, guide.id
                    );
                    if let Some(first) = guide_ids.insert(guide.id.as_str(), path.clone()) {
                        issues.push(Issue::new(
                            &path,
                            format!("guide id '{}' is already used by {first}", guide.id),
                        ));
                    }
                    let fp = guide_fingerprint(guide);
                    if let Some(first) = bodies.insert(fp, path.clone()) {
                        issues.push(Issue::new(
                            &path,
                            format!("duplicate guide body (same as {first})"),
                        ));
                    }
                }
            }
        }
    }
    issues
}
