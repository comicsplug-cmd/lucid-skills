# Lucid Skills — System Specification

Status: authoritative. Read this file before you change the taxonomy, the folder layout,
the storage format, or the skill model. This file replaces all earlier explanations.

## 1. Model

A skill is a body of craft knowledge. A skill has this shape:

```
Domain -> Component -> Principle -> Guide
Domain -> Standards store + Practitioner-Notes store (referenced by principle id)
```

### 1.1 Domain

A domain is one craft. A domain is an independent skill. The harness installs each domain
skill on its own. The domain folder holds a skill manifest and one folder for each component.

Examples: `ui`, `natural-language`, `programming-languages`, `system-design`, `design`.

### 1.2 Component

A component is a subdomain. A component is one aspect of a domain. A component is not a
separate skill.

Example: `Rust` and `Python` are components of the `programming-languages` domain. Each
language is one aspect of that domain.

### 1.3 Principle

A principle is a law. A principle tells the practitioner what is acceptable and what is not
acceptable in that field.

Example: the laws of library material acquisition for a librarian. Those laws tell the
librarian what makes an item acceptable for the collection and what does not.

A principle is not one line of text. A principle is a full record with these parts:

1. Name. A short name that a practitioner can cite. Example: `Proximity`.
2. Law. One sentence that states the rule.
3. Why. The failure that the law prevents.
4. How it guides. The default move that the practitioner makes.
5. Breaking it, on purpose. The case where a deliberate break is correct, and the reason
   that justifies the break.
6. Guide. Exactly one guide that expands this principle into a procedure.
7. Sources. IDs of the standards and practitioner's notes that support this principle.
   The records live in the domain-level stores.

The principle folder holds the principle record and its one guide. Standards and
practitioner's notes live once in the domain-level stores.

### 1.4 Guide

A guide is the procedure for one job. A guide belongs to one principle. A guide uses the
MWG style:

```
WHEN / DO / [CODE] / PITFALLS / VERIFY / SRC
```

Each principle has exactly one guide, and a guide id belongs to one principle. The guide is
the principle expanded into a procedure: `when` states the trigger, `steps` expand `how`,
`pitfalls` name the failures `why` warns about, `verify` checks the law, and `sources` cite
sources held by the principle. Include code only when the craft uses code, commands, or
markup, and declare the allowed languages in the domain `SKILL.textproto` as
`code_languages`. Do not add stub code for non-software crafts. A good guide stops the
model from guessing, from thinking too long, and from making many revisions.

### 1.5 Standard

A standard is a source that supports a principle. A standard is a normative work: a
specification, a rule, or a platform requirement.

Example: WCAG 2.2 Success Criterion 1.4.3. It states that text contrast is at least 4.5:1.

A standard record has a URL, a verbatim quote, and a locator. The quote stays verbatim.
Do not rewrite a quote in ASD-STE100.

### 1.6 Practitioner's Note

A practitioner's note is an example of the principle in action. A note shows how a
practitioner applies the principle. A note can be a text record, an HTML page, an image,
or a case file.

Example: a Gestalt psychology reference for `Proximity`. Another example: an HTML page
that shows grouped form fields with no borders.

A note record has a URL or a path, a verbatim quote or a description, and a locator.

### 1.7 Folder ownership

A standard or a practitioner's note is stored once in the domain that owns it, under
`Standards/` or `Practitioner-Notes/`. A principle references it by ID in `standards:` or
`practitioner_notes:`. Do not copy a source into a principle folder. A source that must
differ for another principle is a new source with a new id and a new quote.

## 2. Folder Layout

Each part of the system has its own folder. One top-level folder has the literal name
`Domains`. Each domain has one folder under `Domains/`. Each component has one folder
under its domain. Each principle has one folder under its component.

```
repo/
├── Domains/
│   ├── <domain>/
│   │   ├── SKILL.textproto              # domain manifest (+ code_languages)
│   │   ├── Standards/
│   │   │   └── <id>.textproto           # normative source record
│   │   ├── Practitioner-Notes/
│   │   │   ├── <id>.textproto           # example in action
│   │   │   └── <id>.html                # optional body
│   │   └── <Component>/
│   │       ├── COMPONENT.textproto      # component record
│   │       └── Principles/
│   │           └── <Principle>/
│   │               ├── PRINCIPLE.textproto        # principle record + source ids
│   │               └── Guides/
│   │                   └── <guide-id>.textproto   # MWG-style guide
│   └── draft/                           # parked domains awaiting rebuild; not loaded
├── Schema/
│   └── lucid.proto          # the single schema for all records
├── core/                    # Rust crate: model, textproto parser, wire codec, gate, compiler
├── cli/                     # Rust crate: `lucid` router skill and tooling
└── out/                     # generated binary payloads (do not edit)
```

Rules:

1. Use the literal name `Domains` for the top-level domain folder.
2. Use one folder for each component.
3. Use one folder for each principle. Put exactly one guide inside it.
4. Put standards and practitioner's notes once in the domain-level `Standards/` and
   `Practitioner-Notes/` folders. Reference them by id from the principle.
5. Do not use a JSON file. The gate rejects JSON and placeholder `example-*` ids.
6. Domains that are not ready for the gate live in `Domains/draft/<domain>/` until rebuilt.

## 3. Storage Format

Do not use JSON. JSON is banned for all skill data.

Use Protocol Buffers (proto3) as the single data format:

1. `Schema/lucid.proto` defines every record: `Skill`, `Component`, `Principle`,
   `Guide`, `CodeBlock`, `Source`, and `Corpus`.
2. Authors write records in protobuf text format (`.textproto`). Text format is typed,
   schema-checked, and has no JSON quoting noise.
3. The compiler writes canonical binary wire format. Use deterministic serialization:
   fixed field order, no unknown fields, no map ordering drift.
4. The runtime reads only the binary wire format. The runtime does not parse text.
5. The binary payload is the embedded skill payload. It is compact, fast, and language
   neutral.
6. The gate rejects any record that does not match the schema. It also rejects a
   principle with zero or more than one guide, duplicate guide ids or guide bodies,
   duplicate source ids or source bodies, ids not in the domain `code_languages` list,
   placeholder ids, and non-deterministic output.

Implementation constraints: pure safe Rust, no `*-sys` crates, no JSON crate. The build
fails closed.

## 4. Language: ASD-STE100

Write all skill text in ASD-STE100 Simplified Technical English. This rule applies to
principles, guides, descriptions, trigger text, component records, notes, and comments.

Rules:

1. Use approved words. Use one word for one meaning.
2. Use active voice. Use imperative mood for instructions.
3. Write short sentences. Keep one instruction in one sentence.
4. Do not use marketing words, filler, or vague qualifiers.
5. Use the same term for the same thing in every file.
6. Keep source quotes verbatim. A quote is not subject to this rule.

The precision of ASD-STE100 removes ambiguity. The model reads exact text and does not
guess.

## 5. Architecture

1. Each domain is an independent skill. Install it on its own.
2. The `lucid` CLI is a router skill. The user names the skills to use. The router sends
   the task to the correct domain skill. The harness does not select one skill from
   hundreds.
3. Keep one updater: `Lucid Updater`. The updater updates all installed Lucid skills at
   once. It is a single skill. Do not create one updater for each domain. Do not keep
   per-domain update logic inside the domain skills.
4. Keep the router small. The router selects, loads, and reports. It does not carry
   domain knowledge. The updater does not route tasks.

## 6. Taxonomy Scope

The current set has about 30 domains. The set is not closed. Add any craft that passes the
domain tests. The goal is full coverage of every craft.

A domain can split, merge, or rename as coverage grows. Example: `Architecture` can
become its own domain at a later time if it passes the domain tests.

Taxonomy decisions already agreed:

| Old | New |
|---|---|
| `language` | `natural-language` |
| `rust` (domain) | component `Rust` inside `programming-languages` (with `Assembly`, `C`, `Python`, ...) |
| `architecture` | `system-design` |
| — | new universal domain `design` (separate from `ui`) |

`ui` stays the visual design of screens. `design` is the universal craft of design. Other
domains pull from `design`. `design` does not live inside another domain.

## 7. Default.md

Remove `Default.md` now. Do not create it in the `design` domain unless the guides fail.

`Default.md` had one purpose: to stop generic design choices. It did this with two rules:

1. "Identify the most obvious designs for this task. Cast them aside. Then identify the
   most opposing choices. Cast them aside. Whatever remains is your choice."
2. "If a button or a design choice has no use, remove it."

Example: do not show a `Live` badge on a static site. The badge has no function.

The goal is different now. A good guide makes the model do well without a default file.
Make the guides and the principles strong enough that the model does not need
`Default.md`. Do not add `Default.md` until a proven gap remains after the guides are
complete.

## 8. Token Budget

Clarity of the principles is the first requirement. Do not cut a principle to meet a small
token limit. A correct, complete guide is cheaper than a wrong answer and a second
revision.

The gate checks that each payload fits the model context and has no duplicate text. The
gate does not impose a low fixed cap.

## 9. Required Changes

Apply these changes to the repository:

1. Restructure the store to the folder layout in section 2.
2. Replace all JSONL and JSON records with proto3 text records and compiled binary
   payloads.
3. Rename `language` to `natural-language`.
4. Move `rust` to a `Rust` component inside `programming-languages`.
5. Rename `architecture` to `system-design`.
6. Add the `design` domain.
7. Remove `Default.md`. Keep one `Lucid Updater` skill that updates all installed skills
   at once. Remove any per-domain updater.
8. Rewrite all skill text in ASD-STE100.
