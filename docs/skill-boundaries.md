# Skill Boundaries

Where two super-skills meet, both will try to own the seam. This file decides, once.

The unit here is the **super-skill**: one activation loads an entire discipline — `Rust Engineering`
brings ownership, async, error design, SQLx, security, testing, and performance together. Boundaries
therefore run between *disciplines*, not between micro-skills, and a boundary is crossed far less
often than it used to be.

---

## The nine boundaries

| # | Super-Skill | Owns | Defers To |
|---|---|---|---|
| 1 | **UI Design** | Layout, components, responsive, visual accessibility | Branding for colors, fonts, tokens, voice |
| 2 | **UX Design** | Flows, microcopy, error states | Branding for voice, personality |
| 3 | **Backend Engineering** | API design, auth implementation, business logic | Cybersecurity for threat modeling, security principles |
| 4 | **Frontend (Web / Android)** | Theme implementation | Branding for token source |
| 5 | **Domain Engineering** | Stack-specific test syntax | Testing/QA for strategy, coverage, tooling |
| 6 | **Cybersecurity** | Principles, audit, supply chain | Engineering skills for application |
| 7 | **Procedure Engineering** | When to research, final review | Research/Verification for method |
| 8 | **Code Review** | Review technique | Procedure Engineering for final sign-off |
| 9 | **Technical Documentation** | Doc types, structure, staleness | Domain skills for stack-specific needs |

**Note on Branding.** It appears as a *defers-to target* in rows 1, 2, and 4 rather than as its own
row. That is deliberate: Branding owns the visual and verbal system, but every one of its consumers is
a UI-facing skill, so its ownership is expressed at those seams. Branding does not own layout, flows,
or implementation — which is precisely why it never appears as the owner of one.

---

## 1. UI Design → Branding

**Owner:** UI Design. **Defers:** colors, fonts, tokens, voice.

**Worked example.** A settings page needs a new "danger zone" section.

- Branding supplies `action.danger`, `text.onDanger`, `surface.raised`, and the rule that a destructive
  action is never adjacent to a frequent one.
- UI Design decides: the section sits last, separated by `space.12`; the button uses the `danger`
  variant; the heading uses `size.lg` with `weight.semibold`; the confirmation is a modal because the
  action is irreversible.

UI Design never writes `#b91c1c`. Branding never decides that the section goes last.

## 2. UX Design → Branding

**Owner:** UX Design. **Defers:** voice, personality.

**Worked example.** An error on a payment form.

- Branding's `voice.md` says: second person, present tense, no exclamation marks, no blame, name the
  consequence, buttons are verbs.
- UX Design decides: the error appears inline under the card field, is announced to assistive
  technology, persists until corrected, and the submit button stays enabled.

Branding sets *how it sounds*; UX sets *where it appears and what happens next*.

## 3. Backend Engineering → Cybersecurity

**Owner:** Backend. **Defers:** threat modeling, security principles.

**Worked example.** An endpoint returns an invoice by id.

- Cybersecurity requires: an authorization decision per request, server-side, against the specific
  resource; `404` rather than `403` where existence is itself sensitive; an audit entry on denial.
- Backend decides: the handler calls `authz.require(user, Resource::Invoice(id))` before the query,
  maps the domain error to a status once, and keeps the error `code` stable.

The requirement is not negotiable by the engineering skill; the implementation shape is not dictated
by the security skill.

## 4. Frontend (Web / Android) → Branding

**Owner:** the frontend skill. **Defers:** token source.

**Worked example.** Wiring tokens into a Next.js app and a Compose app.

- Branding owns the values and their contrast guarantees.
- `web` maps them once to CSS custom properties at `:root`, declares the dark set under a media query,
  and components use `var(--color-action-primary)`.
- `android` maps the same values into a theme object exposed through a `CompositionLocal`.

The engineering skill owns the mechanism; Branding owns the numbers. A hardcoded hex in either is a
defect in the engineering skill, not a branding decision.

## 5. Domain Engineering → Testing/QA

**Owner:** the domain skill. **Defers:** strategy, coverage, tooling.

**Worked example.** A developer adds a permission check.

- `rust` says: write `#[test] fn denies_when_tenant_mismatch()` in the crate's existing module layout,
  using `assert!`.
- `testing-qa` says: this is a pure policy function, so it belongs at the unit level; cover allow and
  deny; no integration test needed; changed-code coverage floor is 80% and this function must be at
  100%.

The seam is *what the test looks like* versus *whether it should exist and at which level*.

## 6. Cybersecurity → Engineering skills

**Owner:** Cybersecurity. **Defers:** application in code.

**Worked example.** A file upload path is added.

- Cybersecurity supplies the threat model: the boundary is browser → server, the asset is the
  filesystem, and the plausible threats are tampering (path traversal), information disclosure
  (serving a stored file to the wrong tenant), and denial of service (unbounded size).
- The engineering skill applies it: content-type allowlist, size cap, generated filename, storage
  outside the web root, authorization on read, and a test for each.

Cybersecurity names the threat and the control; the engineering skill writes the control.

## 7. Procedure Engineering → Research/Verification

**Owner:** Procedure Engineering. **Defers:** research method.

**Worked example.** A task depends on an unfamiliar SDK.

- Procedure Engineering blocks planning at step 4 until the SDK's real capability is known, because a
  plan built on a recalled API will be rewritten.
- Research/Verification runs `--help` and reads the changelog for the pinned version rather than
  trusting a two-year-old tutorial.

Procedure says *you may not skip this step*; research says *this is what the step consists of*.

## 8. Code Review → Procedure Engineering

**Owner:** Code Review. **Defers:** final sign-off.

**Worked example.** Closing a five-phase task.

- Code Review supplies the technique: reading order, severity taxonomy, and the rule that approval
  requires a command result from this session.
- Procedure Engineering supplies the gate: step 14 happens before the report, and every
  `completed-verified` item carries evidence.

Review owns *how to look*; procedure owns *that the review happened and what counts as done*.

## 9. Technical Documentation → Domain skills

**Owner:** Technical Documentation. **Defers:** stack-specific needs.

**Worked example.** Documenting a Rust crate's public API.

- Technical Documentation says: this is a reference document, so no tutorial narrative; every item gets
  its signature, constraints, error conditions, and an example; the README carries the adoption
  decision.
- `rust` says: use `///` so `cargo doc` picks it up, and include `# Errors` and `# Panics` sections
  because the ecosystem's tooling reads them.

The framework's convention overrides the general structure. This is the one boundary where a domain
skill wins on structure.

---

## Precedence

Highest first. When two active super-skills disagree, the higher one wins and the conflict is reported.

| Rank | Source | Notes |
|---|---|---|
| 1 | **User instructions** | Overrides everything. Where an instruction would create a vulnerability or data loss, the consequence is stated plainly and confirmed before proceeding |
| 2 | **Procedure Engineering** | Sequencing, gates, verification, reporting. Never technical content |
| 3 | **Domain Engineering** | `Rust Engineering`, `Android Engineering`, `Web Engineering`, `Backend Engineering`, `Database Engineering`, `DevOps Engineering`, `AI/ML Engineering`, `Cybersecurity` |
| 4 | **Design skills** | `UI Design`, `UX Design`, `Product Design`, `Branding`, plus the quality skills: `Testing/QA`, `Code Review`, `Research/Verification`, `Technical Documentation` |
| 5 | **Brand assets** | The project's `brand/` directory — `tokens.json`, `voice.md`, `guidelines.md`. Per project, never global |
| 6 | **Shared standards** | `standards/` — the cross-skill baseline |

### Reading the order

- Domain Engineering outranks design skills because implementation reality constrains design intent.
- Brand **assets** rank fifth even though the Branding **skill** ranks fourth: the skill is the method,
  the assets are the project's decisions, and a project's own decisions outrank a shared baseline.
- Shared standards are last among the written sources, but they are not optional: a project may
  deviate from `standards/accessibility.md` only by saying so explicitly.
- Generic model knowledge is **not a rank**. It is the default when nothing above applies, which is why
  it never wins a conflict — a recalled API signature loses to any written source.

### Conflict protocol

1. Name the conflict and both positions.
2. Apply the table.
3. If the lower-ranked skill is right on the facts, say so — precedence resolves *authority*, not
   *truth*.
4. Record any lasting deviation in the relevant `CHANGELOG.md`.
