use lucid_core::textproto::Record;
use lucid_core::wire::{decode_skill, encode_skill};
use lucid_core::{Component, Guide, Principle, Skill, Source};

const SKILL: &str = r#"
# domain manifest
domain: "cli"
description: "Command-line interface design."
preamble: "Name the default answer. Name its opposite. Then name the third answer."
code_languages: "rust"
"#;

const COMPONENT: &str = r#"
id: "arguments"
summary: "Arguments, flags, and positional values."
"#;

const PRINCIPLE: &str = r#"
id: "never-prompt-in-scripts"
name: "Never Prompt in Scripts"
law: "A command must not wait for input when no terminal is attached."
why: "A prompt in a script blocks automation and hides the cause."
how: "Detect a non-interactive stream. Read flags and environment variables."
deliberate_break: "Break this law only when the command cannot continue without a secret."
standards: "clig-guidelines"
"#;

const GUIDE: &str = r#"
id: "never-prompt-in-scripts-guide"
title: "Fail fast when no terminal is attached"
when: "A command needs a value and stdin is not a terminal."
steps: "Check that stdin is a terminal."
steps: "If stdin is not a terminal, read the value from a flag."
code {
  language: "rust"
  body: "if !std::io::stdin().is_terminal() {\n    return Err(Error::MissingFlag);\n}"
}
pitfalls: "A prompt hides the missing flag from the caller."
verify: "Run the command with stdin closed. It exits with code 2 and no prompt."
sources: "clig-guidelines"
"#;

const STANDARD: &str = r#"
id: "clig-guidelines"
title: "Command Line Interface Guidelines"
url: "https://clig.dev/"
locator: "Section: Robustness"
quote: "If your command is expecting to have something piped to it and stdin is a tty, it should print an error message rather than hang."
"#;

fn sample_skill() -> Skill {
    let mut skill = Skill::from_textproto(SKILL).unwrap();
    let mut component = Component::from_textproto(COMPONENT).unwrap();
    let mut principle = Principle::from_textproto(PRINCIPLE).unwrap();
    principle.guides.push(Guide::from_textproto(GUIDE).unwrap());
    skill
        .standards
        .push(Source::from_textproto(STANDARD).unwrap());
    component.principles.push(principle);
    skill.components.push(component);
    skill
}

#[test]
fn textproto_parses_every_record() {
    let skill = sample_skill();
    assert_eq!(skill.domain, "cli");
    assert_eq!(skill.components.len(), 1);
    let p = &skill.components[0].principles[0];
    assert_eq!(p.name, "Never Prompt in Scripts");
    assert_eq!(p.guides[0].code[0].language, "rust");
    assert!(p.guides[0].code[0].body.contains("is_terminal"));
    assert_eq!(p.standards, vec!["clig-guidelines"]);
    assert_eq!(skill.standards[0].id, "clig-guidelines");
    assert_eq!(skill.code_languages, vec!["rust"]);
}

#[test]
fn textproto_rejects_unknown_field() {
    let bad = "domain: \"cli\"\ndescription: \"x\"\npreamble: \"y\"\nextra: \"no\"\n";
    let err = Skill::from_textproto(bad).unwrap_err();
    assert!(err.to_string().contains("unknown field 'extra'"));
}

#[test]
fn textproto_rejects_missing_field() {
    let bad = "domain: \"cli\"\ndescription: \"x\"\n";
    let err = Skill::from_textproto(bad).unwrap_err();
    assert!(err.to_string().contains("preamble"));
}

#[test]
fn textproto_reports_line_number() {
    let bad = "domain: \"cli\"\ndescription: \"x\"\npreamble: \"unterminated\n";
    let err = Skill::from_textproto(bad).unwrap_err();
    assert!(err.to_string().starts_with("textproto line 3"));
}

#[test]
fn wire_roundtrip_is_lossless() {
    let skill = sample_skill();
    let bytes = encode_skill(&skill);
    let back = decode_skill(&bytes).unwrap();
    assert_eq!(skill, back);
}

#[test]
fn wire_encoding_is_deterministic() {
    let skill = sample_skill();
    let a = encode_skill(&skill);
    let b = encode_skill(&skill);
    assert_eq!(a, b);
    assert!(!a.is_empty());
}

#[test]
fn wire_decoder_skips_unknown_fields() {
    let skill = sample_skill();
    let mut bytes = encode_skill(&skill);
    // Append an unknown field: field 15, varint 1.
    bytes.push(15 << 3);
    bytes.push(1);
    let back = decode_skill(&bytes).unwrap();
    assert_eq!(skill, back);
}

#[test]
fn wire_decoder_rejects_truncated_input() {
    let skill = sample_skill();
    let bytes = encode_skill(&skill);
    let err = decode_skill(&bytes[..bytes.len() - 1]).unwrap_err();
    assert!(err.to_string().contains("truncated"));
}

#[test]
fn wire_decoder_rejects_invalid_utf8() {
    // field 1, wire type 2, length 1, byte 0xff
    let bytes = [0x0a, 0x01, 0xff];
    let err = decode_skill(&bytes).unwrap_err();
    assert!(err.to_string().contains("UTF-8"));
}

#[test]
fn generic_record_keeps_repeated_fields() {
    let record = Record::parse("a: \"one\" a: \"two\" b { c: \"x\" }").unwrap();
    assert_eq!(record.fields.len(), 3);
}
