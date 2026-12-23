use lucid_core::sha256::{sha256_hex, Sha256};
use lucid_core::v6::*;

#[test]
fn sha256_fips_and_boundary_vectors() {
    let vectors: &[(&[u8], &str)] = &[
        (
            b"",
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            b"abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
        (
            &[b'a'; 55],
            "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
        ),
        (
            &[b'a'; 56],
            "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
        ),
        (
            &[b'a'; 63],
            "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34",
        ),
        (
            &[b'a'; 64],
            "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
        ),
        (
            &[b'a'; 65],
            "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0",
        ),
        (
            "Lucid 工艺 ✓ — café".as_bytes(),
            "ea945fbc7f2d99190a3b37b68b37bad8bd7acfc9a5161d9958259d15536de9c1",
        ),
    ];
    for (data, expected) in vectors {
        assert_eq!(&sha256_hex(data), expected);
        let mut h = Sha256::new();
        for chunk in data.chunks(3) {
            h.update(chunk);
        }
        assert_eq!(&lucid_core::sha256::hex_encode(&h.finalize()), expected);
    }

    let million_a = vec![b'a'; 1_000_000];
    let mut h = Sha256::new();
    for chunk in million_a.chunks(997) {
        h.update(chunk);
    }
    assert_eq!(
        lucid_core::sha256::hex_encode(&h.finalize()),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

fn sample_domain() -> Domain {
    Domain {
        id: "art-history".into(),
        title: "Art History".into(),
        description: "Analyze artworks by period, iconography, and provenance. DO NOT generate images.".into(),
        theme: "art".into(),
        status: DomainStatus::Active,
        precedence: DEFAULT_PRECEDENCE.into(),
        workflow: "Identify medium -> situate period -> test attribution evidence".into(),
        primary_medium: Medium::Visual,
        triggers: vec!["iconographic reading".into(), "workshop attribution".into()],
        aliases: vec!["kunstgeschichte".into()],
        exclusions: vec![Exclusion {
            topic: "image generation prompt writing".into(),
            redirect_domain: "digital-art".into(),
        }],
        related_domains: vec!["curation".into(), "painting".into()],
        schema_version: SCHEMA_VERSION.into(),
        standards: vec![Source {
            id: "panofsky-iconology".into(),
            kind: SourceKind::Standard,
            title: "Iconology: An Introduction to the History of Visual Meaning".into(),
            url: "https://example.org/panofsky".into(),
            locator: "Chapter I, pp. 3-17".into(),
            quote: "Intrinsic meaning or content constitutes the world of symbolical values. It differs from conception in that it reveals the work's essential cultural significance.".into(),
            path: String::new(),
            retrieved_at: "2026-12-23".into(),
            sha256: String::new(),
        }],
        practitioner_notes: vec![Source {
            id: "synth-porcelain".into(),
            kind: SourceKind::Synthesis,
            title: "Domain synthesis: kiln atmosphere attribution".into(),
            url: String::new(),
            locator: String::new(),
            quote: "Cross-check reduction firing marks with body paste and glaze thickness.".into(),
            path: String::new(),
            retrieved_at: String::new(),
            sha256: String::new(),
        }],
        components: vec![Component {
            id: "iconography".into(),
            title: "Iconography".into(),
            summary: "Identify conventional subjects and symbols".into(),
            boundary: "Symbols inside artworks; not conservation chemistry.".into(),
            depends_on: Vec::new(),
            entry_principle: "pre-iconographic-inventory".into(),
            principles: vec![Principle {
                id: "pre-iconographic-inventory".into(),
                name: "Describe before symbolizing".into(),
                law: "Inventory visible forms and motifs before assigning symbolic meaning.".into(),
                why: "Attaching allegory to an unnamed shape anchors interpretation on projection instead of depicted evidence.".into(),
                how: "List figures, objects, gestures, and spatial relations from primary inspection first.".into(),
                scope: "Applies to first-pass analysis of paintings, sculpture, and relief.".into(),
                break_allowed: true,
                deliberate_break: Some(ExceptionBranch {
                    condition: "Fragmentary loss removes over 60% of the pictorial field.".into(),
                    justification: "Fewer surviving motifs shift inference toward documented parallels.".into(),
                    cost_or_risk: "Parallel-based readings carry higher false-attribution risk.".into(),
                }),
                evidence: vec![
                    EvidenceRef {
                        source_id: "panofsky-iconology".into(),
                        relevance: "Pre-iconographic description governs factual motif inventory before secondary meaning.".into(),
                    },
                    EvidenceRef {
                        source_id: "synth-porcelain".into(),
                        relevance: "Concrete visual inventory precedes cross-check inference.".into(),
                    },
                ],
                related_guides: vec!["cross-check-patronage".into()],
                guides: vec![Guide {
                    id: "pre-iconographic-inventory-guide".into(),
                    principle_id: "pre-iconographic-inventory".into(),
                    variant: String::new(),
                    title: "Run a pre-iconographic inventory".into(),
                    when: "Starting analysis of an unfamiliar artwork or image detail".into(),
                    when_not: "Do not use as a substitute for archival provenance proof or chemical dating".into(),
                    prerequisites: vec!["High-resolution image or direct view".into()],
                    steps: vec![Step {
                        instruction: "Record every figure, object, gesture, and material support with position labels.".into(),
                        condition: "always".into(),
                        expected: "A numbered inventory table with no interpretive adjectives".into(),
                    }],
                    artifacts: vec![Artifact {
                        kind: ArtifactKind::Specimen,
                        label: "Worked before/after description".into(),
                        language: String::new(),
                        body: "Before: 'A holy man in grief.'\nAfter: '1 standing male figure, head inclined 20 deg, both hands raised near face, ochre drapery; background cypress at left third.'".into(),
                        path: String::new(),
                    }],
                    fallbacks: vec![Fallback {
                        condition: "Image resolution below 1024 px hides fine attributes".into(),
                        strategy: "Restrict claims to macro-composition and mark fine attributes as unresolved".into(),
                    }],
                    pitfalls: vec![
                        "Naming an attribute from expectation rather than visible geometry".into(),
                        "Over-correction: refusing all period context during inventory".into(),
                    ],
                    verify: vec![Check {
                        method: "Independent observer recount".into(),
                        pass_condition: "Second viewer confirms all numbered positions without new motifs".into(),
                        limit: "Cannot verify pigment chemistry or date of execution".into(),
                        command: String::new(),
                    }],
                    sources: vec!["panofsky-iconology".into()],
                    see_also: Vec::new(),
                }],
            }],
        }],
    }
}

#[test]
fn domain_wire_roundtrip_and_determinism() {
    let d = sample_domain();
    let b1 = d.encode_to_vec();
    let b2 = d.encode_to_vec();
    assert_eq!(b1, b2, "wire encoding must be deterministic");
    let back = Domain::decode(&b1).expect("decode wire");
    assert_eq!(back, d);
    assert_eq!(back.encode_to_vec(), b1, "re-encode must be canonical");
}

#[test]
fn noncanonical_field_order_decodes_to_canonical_bytes() {
    // Encode Exclusion.topic (field 1) and redirect_domain (field 2) out of order + unknown field 99.
    let mut raw = Vec::new();
    // field 2 first
    raw.push((2 << 3) | 2);
    raw.push(5);
    raw.extend_from_slice(b"other");
    // unknown varint field 99
    raw.extend_from_slice(&[0x98, 0x06, 0x07]);
    // field 1
    raw.push((1 << 3) | 2);
    raw.push(5);
    raw.extend_from_slice(b"topic");
    let ex = Exclusion::decode(&raw).expect("out-of-order fields decode");
    assert_eq!(ex.topic, "topic");
    assert_eq!(ex.redirect_domain, "other");
    // Re-encoding writes field 1 then field 2 (ascending), no unknown field 99.
    let re = ex.encode_to_vec();
    assert_eq!(re, b"\x0a\x05topic\x12\x05other");
}

#[test]
fn empty_submessage_presence_is_preserved() {
    let p = Principle {
        id: "p".into(),
        deliberate_break: Some(ExceptionBranch::default()),
        ..Default::default()
    };
    let bytes = p.encode_to_vec();
    let back = Principle::decode(&bytes).unwrap();
    assert_eq!(back.deliberate_break, Some(ExceptionBranch::default()));
    // Absent message -> None
    let p2 = Principle {
        id: "p".into(),
        ..Default::default()
    };
    assert_eq!(
        Principle::decode(&p2.encode_to_vec())
            .unwrap()
            .deliberate_break,
        None
    );
}

#[test]
fn domain_textproto_roundtrip_with_escapes_and_multiline() {
    let mut d = sample_domain();
    d.description = "Quotes \"x\" and slash \\ and newline\nand tab\tunicode 中文 — é".into();
    d.components[0].principles[0].guides[0]
        .prerequisites
        .push(String::new());
    d.components[0].principles[0].break_allowed = false;
    d.components[0].principles[0].deliberate_break = None;
    let tp = d.to_textproto();
    let back = Domain::from_textproto(&tp).expect("parse emitted textproto");
    assert_eq!(back, d, "textproto roundtrip must preserve every field");

    // Alternative enum spellings accepted (full, short, lowercase).
    let compact = r#"
        id: "ui"
        status: "active"
        primary_medium: MIXED
        components {
          id: "c"
          principles {
            id: "p"
            break_allowed: false
          }
        }
    "#;
    let dom = Domain::from_textproto(compact).unwrap();
    assert_eq!(dom.status, DomainStatus::Active);
    assert_eq!(dom.primary_medium, Medium::Mixed);

    // Unknown fields fail closed
    assert!(Domain::from_textproto("id: \"x\" bogus_field: 1").is_err());
    // Duplicate singular fields fail closed
    assert!(Domain::from_textproto("id: \"a\" id: \"b\"").is_err());
}

#[test]
fn skillpack_envelope_roundtrip_and_tamper_rejection() {
    let d = sample_domain();
    let bytes = encode_pack(&d, "deadbeef");
    assert_eq!(decode_pack(&bytes).unwrap(), d);
    let env = decode_pack_envelope(&bytes).unwrap();
    assert_eq!(env.magic, SKILLPACK_MAGIC);
    assert_eq!(env.schema_hash, SCHEMA_HASH);
    assert_eq!(env.source_commit, "deadbeef");

    // Flip one byte inside the domain payload region: either wire decode fails or hash mismatches.
    let mut tampered = bytes.clone();
    let mid = tampered.len() / 2;
    tampered[mid] ^= 0x40;
    assert!(
        decode_pack(&tampered).is_err(),
        "tampered pack must fail closed"
    );

    // Wrong magic rejected
    let bad_magic = SkillPack {
        magic: "lucid.skillpack.v5".into(),
        ..env.clone()
    };
    assert!(decode_pack(&bad_magic.encode_to_vec()).is_err());

    // Wrong schema hash rejected
    let bad_schema = SkillPack {
        schema_hash: "0".repeat(64),
        ..env
    };
    assert!(decode_pack(&bad_schema.encode_to_vec()).is_err());
}

#[test]
fn eval_messages_roundtrip_and_truncated_wire_fails() {
    let report = TaskEvalReport {
        domain: "design".into(),
        model_label: "test-model".into(),
        git_commit: "abc123".into(),
        scores: vec![TaskEvalScore {
            task_id: "t1".into(),
            used_guides: true,
            criteria_passed: 4,
            criteria_total: 5,
            notes: "Missed check 5 limit".into(),
        }],
    };
    assert_eq!(
        TaskEvalReport::decode(&report.encode_to_vec()).unwrap(),
        report
    );
    assert_eq!(
        TaskEvalReport::from_textproto(&report.to_textproto()).unwrap(),
        report
    );

    let b = report.encode_to_vec();
    assert!(TaskEvalReport::decode(&b[..b.len() - 2]).is_err());
    assert!(
        TaskEvalReport::decode(&[0x0b]).is_err(),
        "wire type 3 (group) rejected"
    );
}
