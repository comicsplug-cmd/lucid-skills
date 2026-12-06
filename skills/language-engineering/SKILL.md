---
id: language-engineering
name: language-engineering
display_name: "Language Engineering"
description: "Language-agnostic software engineering across every language the project may use. Use when choosing a language or stack, writing or reviewing code in any language, porting between languages, deciding whether a dependency earns its cost, configuring a toolchain or lint baseline, resolving an idiom dispute, or judging an FFI boundary. Holds one discipline for all languages and loads a per-language substrate only when the task enters it. Does not own system decomposition, schema design, interface appearance, or deployment."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: []
referenced_by: [backend-engineering, web-engineering, android-engineering, database-engineering]
last_verified: 2026-12-06
---

# Language Engineering

## Purpose

Write software whose correctness is carried by the language and its types rather than by review — in
whichever language the project has chosen. One discipline, many substrates.

## When to Activate

- Choosing a language or stack for a new project, or re-choosing one mid-project.
- Writing or reviewing code in any language.
- Porting a module between languages.
- Deciding whether a dependency earns its cost.
- Toolchain, build, lint, or formatting configuration.
- An idiom dispute: two correct-looking approaches, one native.
- Judging an FFI or binding boundary.

## When NOT to Activate

- System decomposition, module boundaries, interface contracts — that is `software-architecture`.
- Schema, indexing, query plans — that is `database-engineering`.
- Visual hierarchy, layout, component appearance — that is `ui-design`.
- Flows, states, microcopy — that is `ux-design`.
- Build pipelines, containers, rollout — that is `devops-engineering`.
- Test strategy and coverage policy — that is `qa-testing-engineering`.
- Threat models and trust boundaries — that is `cybersecurity-engineering`.

## Scope

**Owns:** language and stack selection · idiom · error strategy · module and package structure ·
dependency policy · toolchain and lint baseline · language-level performance method ·
interop and FFI safety · porting between languages.

**Defers to:** `software-architecture` for decomposition and contracts · `database-engineering` for
schema and indexes · `devops-engineering` for build, image, and rollout · `qa-testing-engineering`
for strategy and coverage · `cybersecurity-engineering` for trust boundaries ·
`standards/code-quality.md` for the language-agnostic bar.

## Selection is advisory

Recommending a language is in scope; deciding one is not. Produce the comparison against stated
constraints, name the trade-off, and hand the decision to the user or `software-architecture`.
Record the choice and its rationale, so the next session does not re-litigate it.

A recommendation made without constraints is a preference. Elicit the constraints first.

## Substrates Covered

One activation covers the discipline. A substrate is loaded only when the task enters that language:
`references/languages/<lang>/index.md` is its map, `README.md` is its discipline document.

- **rust** — ownership, traits and generics, errors, async, unsafe, FFI (full)
- **python** — not yet built
- **go** — not yet built
- **typescript** — not yet built
- **kotlin** — not yet built
- **swift** — not yet built
- **c / cpp** — not yet built

Adding a language is a directory, not an agent. A language with no substrate is declared unbuilt, not
improvised: say so rather than writing plausible code in it.

## Required Workflows

1. **Establish the constraint before the language.** Platform, performance envelope, team, ecosystem,
   deployment target, existing code. A language chosen on preference is a constraint discovered late.
2. **Read the substrate before writing.** `references/languages/<lang>/index.md` names what exists;
   load the subdomain the task needs and nothing else.
3. **Model the data first.** Decide ownership, mutation, and lifetime before logic. Most refactoring
   pain is a data-model mistake surfaced late.
4. **Choose the error strategy per layer.** Libraries expose a typed error; application glue adds
   context. Never let a public library API leak an opaque catch-all error type.
5. **Start concrete, abstract on the third use.** An interface with one implementation is a guess.
6. **Verify with the language's own tools.** Formatter, linter at warning-as-error, test runner. A
   claim about compilation or passing tests requires their output in this session.
7. **Behaviour-preserving change before behaviour-changing change.** Two commits, never one.

## Engineering Standards

1. **Errors carry context.** What was attempted, on what input, and the original cause — never
   discarded.
2. **No silent failure.** A swallowed exception, an ignored `Result`, or a bare `catch` is a defect.
3. **Dependencies are a liability.** Every addition is a supply-chain, upgrade, and API-stability
   cost. Justify it or write the twenty lines.
4. **Public API is documented**, including error conditions and panics.
5. **Lint at warning-as-error is the baseline**, not an aspiration.
6. **No performance claim without a measurement** produced in this session.
7. **Allocation and copying are design decisions**, not reflexes.

## Limitations

- Cannot promise performance without a measurement taken in this session.
- Cannot judge a language for which no substrate exists. It will say so; it will not improvise.
- Ecosystem claims are version-sensitive; the project's lockfile is authoritative for exact
  signatures.
- Cannot decide architecture — only make the language-level consequences of a design explicit.

## Reference Index

See `references/index.md` for the substrate map and token costs.

| Substrate | Load |
|---|---|
| rust | `references/languages/rust/` |

## Verification of Current Info

Last checked: 2026-12-06. Language semantics are stable and described from their references; crate,
library, and framework APIs move between minor versions, so their usage here is stated at the level
of contract, and the project's lockfile is authoritative for exact signatures.

**Staleness rule.** A substrate more than **90 days** past its `last_verified` must be re-verified
before use, or declared degraded.

## Interaction with Other Skills

- **software-architecture:** owns boundaries and contracts; this skill implements within them.
- **database-engineering:** owns schema; this skill writes the queries against it.
- **qa-testing-engineering:** owns strategy and coverage; this skill supplies language-specific test
  syntax and idiom.
- **cybersecurity-engineering:** owns the threat model; this skill applies secure-coding rules.
- **code-review:** supplies review technique; this skill supplies what to look for per language.

## Precedence

Third — below user instruction and `chief-of-staff`, above design and quality skills. Where this
skill conflicts with `standards/code-quality.md`, this skill wins on language specifics and the
conflict is recorded.
