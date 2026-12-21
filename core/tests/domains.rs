use lucid_core::gate::validate;
use lucid_core::store::{find_banned_files, load_all};
use std::path::PathBuf;

fn domains_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("Domains")
}

#[test]
fn all_59_domains_load_and_pass_gate() {
    let skills = load_all(&domains_root()).unwrap();
    assert_eq!(skills.len(), 59, "expected 34 existing + 25 new domains");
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
fn all_new_domains_are_present() {
    let skills = load_all(&domains_root()).unwrap();
    let names: Vec<&str> = skills.iter().map(|s| s.domain.as_str()).collect();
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
                assert!(
                    !principle.standards.is_empty() || !principle.practitioner_notes.is_empty(),
                    "{}/{}/{} has no source",
                    skill.domain,
                    component.id,
                    principle.id
                );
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
