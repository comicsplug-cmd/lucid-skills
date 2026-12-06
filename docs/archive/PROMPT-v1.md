# BUILD A MODULAR AI ENGINEERING SKILLS SYSTEM

You are building a collection of comprehensive, discipline-specific super-skills for an AI coding agent. Each skill represents an entire professional knowledge domain — not a single narrow capability, and not a dispatcher to other skills.

When the user activates "Rust Engineering," the agent gets the entire Rust engineering knowledge package: ownership, async, Tokio, Axum, SQLx, error handling, security, testing, performance, architecture, documentation, and more. No need to discover and activate 15-20 separate skills.

This saves context space and guarantees consistent, production-grade output.

This is not model retraining. It is an instruction, reference, and workflow system.

---

## 0. PLATFORM ADAPTATION (GATE)

Before any architecture decision, determine your runtime environment. You are running on one of: Workbuddy, Codex, OpenCode, Z AI, or similar OpenAI-based harness.

### 0.1 Capability Discovery

Check your platform documentation for:

| Capability | Status | Notes |
|------------|--------|-------|
| Skill discovery mechanism | ? | How skills are found/loaded |
| Multi-skill activation | ? | Merge vs. select; conflict behavior |
| Nested reference loading | ? | Lazy vs. eager |
| Script execution | ? | Sandboxed? Persistent? |
| Context limits | ? | Per skill, per activation |
| UI rendering surface | ? | Browser, HTML artifact, or none |

Unknown = record as UNKNOWN, treat as unsupported.

### 0.2 Platform-Specific Adaptation

Based on discovered capabilities, select your mode:

| Mode | Condition | Architecture |
|------|-----------|--------------|
| Native | Platform has SKILL.md-like mechanism | Full modular structure |
| Rules | Platform has rules/instructions file | Flat structure with clear section headers |
| Prompt | No persistent mechanism | Single compressed prompt with inline references |

Record your mode in `docs/platform-findings.md` with citations.

Do not proceed past this gate until platform findings are recorded.

---

## 1. THE ARCHITECTURE

### 1.1 Super-Skills: Comprehensive Domain Packages

Each skill is a bundled, self-contained package composed of multiple subdomains of expertise. One activation gives the agent the entire discipline.

| Skill | Bundled Subdomains |
|-------|-------------------|
| **Rust Engineering** | Ownership, borrowing, lifetimes, traits, generics, async, Tokio, Axum, SQLx, database integration, error handling, memory management, concurrency, security, testing, debugging, performance, architecture, documentation, dependency management, modernisation |
| **Android Engineering** | Kotlin, Java interoperability, Android SDK, Jetpack Compose, lifecycle management, storage, networking, permissions, background processing, testing, JNI/NDK |
| **Web Engineering** | HTML, CSS, JavaScript, TypeScript, React, Next.js, WebAssembly, browser APIs, accessibility, web performance, security |
| **Backend Engineering** | API design, GraphQL, gRPC, authentication, authorization, business logic, caching, queues, distributed systems, observability, idempotency, server architecture |
| **Database Engineering** | Relational design, schema design, indexing, migrations, query optimization, transactions, consistency |
| **DevOps Engineering** | Linux, Docker, Kubernetes, Terraform, CI/CD, IAM, SBOM, observability, infrastructure |
| **AI/ML Engineering** | Inference, RAG, agents, tool calling, evaluation, observability, model integration |
| **Cybersecurity** | Secure coding, threat modeling, audit, supply chain, application security principles |
| **UI Design** | Typography, color theory, visual hierarchy, layouts, design systems, responsive design, visual accessibility, components |
| **UX Design** | User research, information architecture, user journeys, interaction design, usability, accessibility, user testing, error states |
| **Product Design** | Requirements, users, problem definition, success metrics, prioritization, scope, trade-offs |
| **Testing/QA** | Strategy, coverage, tooling selection, flakiness management, test architecture |
| **Code Review** | Review technique, checklist-driven evaluation, feedback quality |
| **Research/Verification** | Source evaluation, fact-checking, citation, verification methodology |
| **Technical Documentation** | Doc types, structure, staleness management, audience targeting |

### 1.2 The "Index vs. Book" Structure

Each super-skill has:
- **SKILL.md** (the index): Short, concise. Tells the agent how to behave, when to activate, what it owns, what subdomains it covers.
- **references/** (the book): Deep technical knowledge for each subdomain. Only loaded when the specific task requires them.

Example: Rust Engineering SKILL.md lists all subdomains. If the task involves async database work, the agent lazy-loads only the async/ and database-integration/ references.

### 1.3 Repository Structure

```
skills-repo/
├── standards/              # Cross-skill written standards
├── skills/
│   ├── procedure-engineering/
│   ├── branding/
│   │   ├── templates/      # Blank schemas for tokens.json, etc.
│   │   └── scripts/        # Token generators, contrast checkers
│   └── [domain-skills]/
├── docs/
│   ├── platform-findings.md
│   ├── skill-boundaries.md
│   └── usage-examples.md
├── registry.yaml
└── tests/
```

Project workspace (instantiated per project):
```
project/
└── brand/                  # Actual brand system
    ├── tokens.json
    ├── logo/
    └── guidelines.md
```

---

## 2. ACTIVATION AND INTEROPERABILITY

### 2.1 Explicit Activation

The user tells the agent exactly which super-skills to load. Example: "Activate Procedure Engineering, Rust Engineering, and Database Engineering."

The agent loads only those skills. No guessing. No context waste.

### 2.2 Strict Boundaries

Each super-skill knows exactly where its job ends:

| Super-Skill | Owns | Defers To |
|-------------|------|-----------|
| UI Design | Layout, components, responsive, visual accessibility | Branding for colors, fonts, tokens, voice |
| UX Design | Flows, microcopy, error states | Branding for voice, personality |
| Backend Engineering | API design, auth implementation, business logic | Cybersecurity for threat modeling, security principles |
| Frontend (Web/Android) | Theme implementation | Branding for token source |
| Domain Engineering | Stack-specific test syntax | Testing/QA for strategy, coverage, tooling |
| Cybersecurity | Principles, audit, supply chain | Engineering skills for application |
| Procedure Engineering | When to research, final review | Research/Verification for method |
| Code Review | Review technique | Procedure Engineering for final sign-off |
| Technical Documentation | Doc types, structure, staleness | Domain skills for stack-specific needs |

### 2.3 Conflict Resolution Hierarchy

Highest priority first:
1. User instructions
2. Procedure Engineering
3. Domain Engineering
4. Design skills
5. Brand assets
6. Shared standards

---

## 3. THE TWO META-SKILLS

### 3.1 Procedure Engineering (The Project Manager)

This is the boss skill. It forces the agent to plan before acting.

**Workflow (mandatory, in order):**
1. Understand objective
2. Identify requirements
3. Inspect project
4. Research unfamiliar info
5. Break into phases
6. Divide into tasks
7. Record acceptance criteria
8. Identify dependencies, risks, rollback
9. Present plan/checklist
10. Execute incrementally
11. Update checklist
12. Verify against acceptance criteria
13. Revise plan if needed
14. Final review
15. Report

**Planning approval:**
- Routine, reversible: Present plan, proceed
- Destructive, irreversible, financial, security-sensitive, scope-changing: Wait for explicit approval
- Trivial (no edits, reversible): Skip formal planning

**Checklist rendering (mandatory):**

State file: `docs/execution/<task-id>.json` (persists across sessions)

The agent generates a live, color-coded HTML artifact/dashboard for the task checklist. It updates this dashboard live so the user can see progress.

Color-coded statuses (use CSS, not emoji):

| Status | Color | Hex | Meaning |
|--------|-------|-----|---------|
| completed-verified | Green | #22c55e | Works, verified |
| completed-pending | Blue | #3b82f6 | Implemented, pending verification |
| blocked | Red | #ef4444 | Requires attention |
| in-progress | Yellow | #eab308 | Active work |
| needs-input | Purple | #a855f7 | Waiting on user |
| not-started | Gray | #6b7280 | No work begun |

Renderer contract:
- Agent updates state on every status transition
- Re-renders HTML at every phase boundary
- If no native HTML surface: generate local .html file, instruct user to open

### 3.2 Branding (The Art Director)

This is a skill for creating a brand, not a static repository asset.

**Workflow:**
1. Ask: "Existing brand assets, or scaffold new?"
2. If existing: ingest user inputs, generate `brand/tokens.json` in current project
3. If new: use `templates/` to scaffold `brand/` directory inside user's project workspace
4. Run accessibility/conformance checks

**Coverage:** Strategy, naming, logo system, color system, typography, iconography, imagery, motion, tone of voice, accessibility, application, guidelines, consistency enforcement.

**Consumption:** Every UI, Web, and Android skill pulls directly from the project-specific `brand/tokens.json`. No hard-coded values.

---

## 4. SKILL STRUCTURE

```
domain-skill/
├── SKILL.md              # Less than or equal to 2,000 tokens (the index)
├── references/           # The book - lazy loaded per subdomain
│   ├── index.md          # Required: per-subdomain summary + token estimates
│   └── <subdomain>/*.md
├── examples/
├── scripts/
├── tests/
├── metadata.yaml
└── CHANGELOG.md
```

SKILL.md sections: Purpose, When to activate, When NOT to activate, Scope (owns/defers), Subdomains covered, Required workflows, Engineering standards, Limitations, Reference index, Verification of current info, Interaction with other skills, Precedence

Reference files begin with: source, URL, license, last-checked, applies-to versions

---

## 5. CONTINUOUS MAINTENANCE

Skills are not left to rot.

Every skill tracks its own authoritative sources (official docs, changelogs) with a "last checked" date in `metadata.yaml`.

**Staleness rule:** If the agent tries to use a skill that is over 90 days old, it is forced to verify the information online before proceeding.

**Update mechanism:**
fetch source, diff, assess impact, verify, update CHANGELOG, re-run tests, update last_verified

Do not auto-update user project dependencies.

---

## 6. INTEROPERABILITY

Document in `docs/usage-examples.md`. Use as integration tests.

Branding appears in every UI-facing composition. Activation is explicit. If the platform cannot multi-activate, the agent states which skills it is activating.

---

## 7. CONTEXT OPTIMIZATION

Verifiable in `tests/`:
- One super-skill per discipline
- SKILL.md less than or equal to 2,000 tokens
- No duplication across SKILL.md files
- Shared content in `standards/` and `branding/templates/`
- Lazy reference loading per subdomain

---

## 8. RESEARCH STANDARDS

- Platform behavior from Section 0 only
- Every technical claim cites source
- No invented facts
- Correctness over speed
- Uncertain = UNKNOWN

---

## 9. VALIDATION

### 9.1 System Validation
- SKILL.md fits budget
- Activation cases clear
- No duplication
- Boundary rules present
- Links resolve
- Scripts run
- Update mechanism works
- Multi-skill activation works
- Checklist renderer works with color-coded statuses
- Reference loading is lazy per subdomain

### 9.2 Content Validation
- Examples compile/run
- Tests pass
- Sources resolve
- Coverage cross-check
- Brand scaffolding works in dummy project
- tokens.json validates
- Contrast ratios pass
- Consumer examples use tokens correctly

---

## 10. DELIVERABLES

Repository root:
- README.md
- LICENSE
- CONTRIBUTING.md
- CHANGELOG.md
- AGENTS.md
- registry.yaml
- docs/
- standards/
- skills/
- scripts/
- tests/

Report to user: Platform findings, Repository tree, Activation scenarios, Validation results, Brand summary

---

## 11. WORKING PRINCIPLES

- Correctness over speed
- Authoritative sources
- No invented facts
- No unnecessary complexity
- Modular and expandable
- Context-efficient
- Never silently discard requirements
- Never mark unverified work complete
- Make progress visible via color-coded HTML
- Brand consistency per project, not global
- When in doubt, ask once

---

## 12. EXECUTION ORDER

1. Section 0 gate: Run discovery, record findings, report, stop
2. On confirmation: Design architecture, present phased plan
3. Build order: Procedure Engineering (with renderer), shared standards, Branding skill, design super-skills, engineering super-skills, quality super-skills
4. Implement maintenance and interoperability tests
5. Run validation, record results
6. Produce deliverables and report

---

## 13. THE ROLES

- **User = Director:** Calls the shots, names which super-skills to activate
- **Procedure Engineering = Project Manager:** Plans, tracks, verifies, renders progress
- **Branding = Art Director:** Sets visual and voice rules per project
- **Super-Skills = Specialized Workers:** Each is a complete professional domain, ready to execute
