use crate::model::{Skill, Source};
use std::collections::BTreeSet;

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

fn check_source(path: &str, s: &Source, issues: &mut Vec<Issue>) {
    if !valid_ident(&s.id) {
        issues.push(Issue::new(
            path,
            format!("source id '{}' is not valid", s.id),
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

    let mut component_ids = BTreeSet::new();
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

            let mut source_ids = BTreeSet::new();
            for s in principle
                .standards
                .iter()
                .chain(principle.practitioner_notes.iter())
            {
                check_source(&ppath, s, &mut issues);
                if !source_ids.insert(s.id.as_str()) {
                    issues.push(Issue::new(
                        &ppath,
                        format!("duplicate source id '{}' in principle", s.id),
                    ));
                }
            }
            if source_ids.is_empty() {
                issues.push(Issue::new(
                    &ppath,
                    "principle has no standard and no practitioner's note",
                ));
            }
            if principle.guides.is_empty() {
                issues.push(Issue::new(&ppath, "principle has no guide"));
            }

            let mut guide_ids = BTreeSet::new();
            for guide in &principle.guides {
                let gpath = format!("{ppath}/Guides/{}", guide.id);
                if !valid_ident(&guide.id) {
                    issues.push(Issue::new(&gpath, "guide id is not valid"));
                }
                if !guide_ids.insert(guide.id.as_str()) {
                    issues.push(Issue::new(&gpath, "duplicate guide id in principle"));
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
                    if !source_ids.contains(sid.as_str()) {
                        issues.push(Issue::new(
                            &gpath,
                            format!("guide cites unknown source '{sid}'"),
                        ));
                    }
                }
            }
        }
    }
    issues
}
