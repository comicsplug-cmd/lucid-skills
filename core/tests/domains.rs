use lucid_core::gate::validate;
use lucid_core::store::{find_banned_files, load_all};
use std::path::PathBuf;

fn domains_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("Domains")
}

#[test]
fn all_active_domains_load_and_pass_gate() {
    let skills = load_all(&domains_root()).unwrap();
    assert_eq!(
        skills.len(),
        35,
        "expected 35 active domains (24 placeholder domains sit in Domains/draft)"
    );
    for skill in &skills {
        let issues = validate(skill);
        assert!(
            issues.is_empty(),
            "{} failed gate: {issues:?}",
            skill.domain
        );
    }
}

#[test]
fn active_and_draft_domains_total_59() {
    let root = domains_root();
    let active = std::fs::read_dir(&root)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("SKILL.textproto").is_file())
        .count();
    let draft = std::fs::read_dir(root.join("draft"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("SKILL.textproto").is_file())
        .count();
    assert_eq!(active, 35);
    assert_eq!(draft, 24);
    assert_eq!(active + draft, 59);
}

#[test]
fn all_new_domains_are_present_active_or_draft() {
    let root = domains_root();
    let mut names: Vec<String> = load_all(&root)
        .unwrap()
        .iter()
        .map(|s| s.domain.clone())
        .collect();
    for entry in std::fs::read_dir(root.join("draft")).unwrap() {
        let entry = entry.unwrap();
        if entry.path().join("SKILL.textproto").is_file() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let expected = [
        "drawing",
        "painting",
        "printmaking",
        "sculpture",
        "photography",
        "illustration",
        "art-history",
        "art-criticism",
        "curation",
        "art-conservation",
        "digital-art",
        "figure-anatomy",
        "sequential-art",
        "animation",
        "art-practice",
        "ceramics",
        "textile",
        "jewelry",
        "glass",
        "creative-writing",
        "worldbuilding",
        "publishing",
        "adaptation",
        "physics",
        "psychology",
    ];
    for name in expected {
        assert!(names.contains(&name), "missing new domain {name}");
    }
}

#[test]
fn every_component_has_principles_and_every_principle_has_guide_and_source() {
    let skills = load_all(&domains_root()).unwrap();
    let new_domains = [
        "drawing",
        "painting",
        "printmaking",
        "sculpture",
        "photography",
        "illustration",
        "art-history",
        "art-criticism",
        "curation",
        "art-conservation",
        "digital-art",
        "figure-anatomy",
        "sequential-art",
        "animation",
        "art-practice",
        "ceramics",
        "textile",
        "jewelry",
        "glass",
        "creative-writing",
        "worldbuilding",
        "publishing",
        "adaptation",
        "physics",
        "psychology",
    ];
    for skill in &skills {
        if new_domains.contains(&skill.domain.as_str()) {
            assert!(
                skill.components.len() >= 3,
                "{} has fewer than 3 components",
                skill.domain
            );
        }
        for component in &skill.components {
            assert!(
                component.principles.len() >= 2,
                "{}/{} has fewer than 2 principles",
                skill.domain,
                component.id
            );
            for principle in &component.principles {
                assert!(
                    !principle.guides.is_empty(),
                    "{}/{}/{} has no guide",
                    skill.domain,
                    component.id,
                    principle.id
                );
                let refs: Vec<&str> = principle
                    .standards
                    .iter()
                    .chain(principle.practitioner_notes.iter())
                    .map(String::as_str)
                    .collect();
                assert!(
                    !refs.is_empty(),
                    "{}/{}/{} has no source",
                    skill.domain,
                    component.id,
                    principle.id
                );
                for sid in refs {
                    assert!(
                        skill
                            .standards
                            .iter()
                            .chain(skill.practitioner_notes.iter())
                            .any(|s| s.id == sid),
                        "{}/{}/{} references missing source {}",
                        skill.domain,
                        component.id,
                        principle.id,
                        sid
                    );
                }
                for guide in &principle.guides {
                    assert!(
                        !guide.steps.is_empty(),
                        "{}/{}/{}/{} has no steps",
                        skill.domain,
                        component.id,
                        principle.id,
                        guide.id
                    );
                    assert!(
                        !guide.verify.is_empty(),
                        "{}/{}/{}/{} has no verify step",
                        skill.domain,
                        component.id,
                        principle.id,
                        guide.id
                    );
                    for block in &guide.code {
                        assert!(
                            !block.body.trim().is_empty(),
                            "{}/{}/{}/{} has an empty code block body",
                            skill.domain,
                            component.id,
                            principle.id,
                            guide.id
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn domains_tree_has_no_banned_files() {
    let banned = find_banned_files(&domains_root()).unwrap();
    assert!(banned.is_empty(), "banned files: {banned:?}");
}
