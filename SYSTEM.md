# Lucid Skills — System Specification (v6)

Status: authoritative for the v6 build. Read this file before you change the
taxonomy, folder layout, schema, compiler, gate, router, installer, or updater.

Rollout state: L0 (specification), L1 (schema v6, pure-Rust `lucid-codegen`,
generated v6 structs / deterministic wire codecs / textproto mappings, pure-Rust
SHA-256, verified `SkillPack` envelope), L2 (canonical v6 folder loader, L1/L2
gates, deterministic per-domain `skill.pb` compiler, v5→v6 migration), and L3
(binary-only `skill.pb` runtime CLI with BM25/phrase/alias search, L3/L4 gates,
`SKILL.md` rendering, domain-first installer, fetching updater with atomic
rollback, pure-Rust `check`, pack-delivery installers and CI) are merged. Legacy
v5 modules and `route`/`find`/`brief` commands are removed.
`Domains/` is flat v6 (`DOMAIN.textproto` per domain; 7 `active` domains —
`ai-engineering`, `art-history` (non-code pilot), `design`, `natural-language`,
`programming`, `rust` (renamed from the Rust-only `programming-languages` per
section 8.4), and `system-design` — and 52 `draft` domains per L4.4 until domains
pass L3/L4 and record `Evals/` suites; local source HTML lives in `Assets/` with
pinned `sha256`). L4 foundation content is complete and L5 archetype pilots are
complete (`system-design`, `ai-engineering`, and non-code pilot `art-history`).

## 1. Model

A domain is one craft. A domain is a skill. The skill operates at domain level.

```
Theme (catalog tag only)
  └── Domain (standalone skill, self-contained)
        └── Component (subdomain aspect, boundary + internal prerequisite DAG)
              └── Principle (law) -> 1 Core Guide (+ optional named variants)
                    └── evidence refs -> domain source store (Standards, Practitioner-Notes)
```

### 1.1 Theme (catalog grouping, never a runtime unit)

A theme is a catalog tag on the domain manifest (for example `software`, `design`,
`art`, `writing`, `marketing`, `data`, `science`, `people`, `business`).

Rules:

1. A theme groups domains for human browsing and bundle installation only.
2. `Domains/` is flat. Never put theme folders between `Domains/` and a domain.
3. Changing a domain's theme never moves its folder and never changes its IDs.
4. Themes add zero runtime dependencies. A domain never requires its theme's other
   domains to be installed.

Starter theme tags: `software`, `design`, `art`, `writing`, `marketing`, `data`,
`science`, `people`, `business`. New tags may be added to this list when a new
craft group needs one. The gate checks that `theme` is a non-empty known tag.

### 1.2 Domain (the standalone skill)

A domain is an independent, self-contained skill. A domain skill folder installed
into a harness contains exactly two files:

```
<skills-root>/<domain-id>/
├── SKILL.md      # domain workflow, precedence, law index, exact retrieve commands
└── skill.pb      # compiled binary pack for THIS domain only
```

Rules:

1. A domain skill must install, retrieve, and execute with zero other Lucid domains
   installed. It never fetches guides, principles, or sources from another domain
   at runtime.
2. `related_domains` is advisory metadata for humans. `lucid retrieve` never reads
   another domain's pack.
3. Overlapping topics across domains are authored in each domain's own context.
   For example, `Proximity` in `design` concerns general composition; `Proximity`
   in `ui` concerns screen layout. Do not copy identical guide bodies verbatim
   between domains (L3 gate rejects verbatim cross-domain guide body duplicates).
4. `status` is `active` or `draft`. Draft domains pass L1/L2 gates, are excluded
   from default install and default search unless explicitly requested with
   `--include-draft`, and pass L3/L4 before they can be marked `active`.

### 1.3 Component

A component is one aspect or subdomain of a domain. A component is not a separate
skill.

A component record has:

1. `id`. Kebab-case identifier, equal to its folder name.
2. `title`. Short human name.
3. `summary`. What this component covers, in plain words.
4. `boundary`. What belongs here and what belongs to a sibling component.
5. `depends_on`. Component IDs in the same domain that give prerequisite concepts.
   This relation is an authoring and teaching order only, never a cross-domain
   dependency. It must form a directed acyclic graph (L2 gate).
6. `entry_principle`. The principle ID inside this component to start with when a
   task enters at component level.

### 1.4 Principle

A principle is a law. It states what is acceptable and what is not acceptable in
its scope.

A principle record has:

1. `id`. Kebab-case identifier, equal to its folder name, unique in its component.
2. `name`. Short name a practitioner can cite.
3. `law`. One sentence stating the rule.
4. `why`. The causal mechanism of the failure this law prevents. Not a restatement
   of `law`.
5. `how`. The default move in one concise statement.
6. `scope`. The preconditions and situations where this law applies.
7. `break_allowed` and `deliberate_break`. If `break_allowed` is false,
   `deliberate_break` is absent. If `break_allowed` is true, `deliberate_break`
   is an `ExceptionBranch` with three non-empty parts:
   - `condition`: the specific situation where breaking the law is correct.
   - `justification`: the reason that condition changes the trade-off.
   - `cost_or_risk`: what is still lost or risked by breaking it.

   A `deliberate_break` never grants a permission and then calls that same
   permission "the defect". It states a bounded exception and its cost.
8. `evidence`. A list of `EvidenceRef` records (`source_id`, `relevance`).
   `source_id` names a record in the domain's source store. `relevance` states
   which part of that source supports which mechanism of this principle, and must
   not be copied unchanged across sibling principles citing the same source.
9. `related_guides`. Guide IDs owned by other principles in the same domain.
   References only, never copies of guide files.
10. `guides` (compiled field only). The guide files loaded from `Guides/`. On disk,
    guides live in `Guides/*.textproto`, never inline in `PRINCIPLE.textproto`.

Each principle owns **one core guide** in its `Guides/` folder. Its core guide has
an empty `variant` field and `principle_id` equal to the owning principle's `id`.
A principle may additionally have named variant guides for distinct operating
modes (for example `variant: "audit"` or `variant: "offline"`). A variant guide
must have a non-empty unique `variant` slug and a unique `guide.id` across the
domain. A principle never shares a physical guide file with another principle.

### 1.5 Guide (the procedure of one core principle)

A guide is the procedure for one core principle. A guide can only be authored after
the domain ontology, failure mechanisms, and evidence ledger exist. It must stop
the model from guessing, from thinking in loops, and from revising repeatedly.

A guide record has:

1. `id`. Kebab-case, equal to the file stem. Unique across the entire domain.
2. `principle_id`. Equal to the owning principle's `id`.
3. `variant`. Empty string for the default core guide; non-empty slug for a variant.
4. `title`. Short action-oriented title.
5. `when`. Concrete trigger context. Aligns with short action-oriented search
   phrases (2 to 5 words).
6. `when_not`. Counter-indications and user-override cases. Includes the break
   conditions and what to do instead.
7. `prerequisites`. Tools, context, or prior knowledge needed before starting.
8. `steps`. Ordered `Step` records. Each `Step` has:
   - `instruction`: one imperative action (action + object, active voice).
   - `condition`: decision condition for this step (`always` or explicit test).
   - `expected`: the observable result that tells the practitioner this step worked.
9. `artifacts`. One or more typed `Artifact` records appropriate to the domain
   medium (section 4). `Artifact.kind` is one of `CODE`, `MARKUP`, `CONFIG`,
   `FORMULA`, `SPECIMEN`, `WORKED_EXAMPLE`, `DIAGRAM`, `CHECKLIST_SPEC`.
   `Artifact` has `label`, `language` (for code/markup/config), `body`, and
   optional `path` (domain-relative file under `Assets/`). Each artifact is
   substantive: complete runnable code, a worked before/after specimen, a real
   formula with units, or a labeled diagram — never a tautological stub.
10. `fallbacks`. `Fallback` records (`condition`, `strategy`) for environment,
    tool, or context limitations.
11. `pitfalls`. Failure modes of not following the law, plus the over-correction
    failure mode (what goes wrong when applying the law blindly).
12. `verify`. `Check` records (`method`, `pass_condition`, `limit`, optional
    `command`). `limit` states what this check cannot see. Automated checks state
    their blind spot and are paired with an observation check where needed.
13. `sources`. Source IDs from the principle's `evidence` list. Every ID in
    `sources` must appear in `principle.evidence` and exist in the domain source
    store. Cite the source that governs the steps.
14. `see_also`. Optional IDs of other guides inside the same domain only. Never a
    cross-domain runtime fetch.

Two guide modes are supported via `variant`:
- Default mode (`variant` empty): build or do the job.
- Audit mode (for example `variant: "audit"`): review existing work with explicit
  keep/drop criteria and a stated coverage limit. Never tell the user to change
  correct work only to force a scanner to zero findings.

Rendering order when `retrieve` outputs a guide for a model:

```
PRINCIPLE (law, why, scope, break branch)
WHEN / WHEN NOT / PREREQUISITES / STEPS (condition + expected) / ARTIFACTS /
FALLBACKS / PITFALLS / VERIFY (with limits) / SRC (verbatim quotes + locators)
```

### 1.6 Standards and Practitioner's Notes (domain source store)

Physical ownership is single-copy in a domain-level store. Logical ownership is
the principle's `evidence` citation list with `relevance`. This replaces the old
v5 rule that put source files inside each principle folder and banned shared
stores.

A domain keeps its source files in:
- `Standards/<source-id>.textproto` — normative sources (`kind` `STANDARD`,
  `SPECIFICATION`, `PAPER`, `DATASET`).
- `Practitioner-Notes/<note-id>.textproto` — cases and synthesis (`kind`
  `PRACTITIONER_NOTE` or `SYNTHESIS`).
- `Assets/...` — local worked artifacts referenced by `Source.path` or
  `Artifact.path` (HTML case studies, SVG diagrams, tables, datasets).

A `Source` record has:
- `id`: kebab-case, unique across both source folders of the domain. File stem
  must equal `id`. Must not start with `example-` in an `active` domain.
- `kind`: `SourceKind` (`STANDARD`, `SPECIFICATION`, `PAPER`,
  `PRACTITIONER_NOTE`, `DATASET`, `SYNTHESIS`).
- `title`, `locator` (section, page, rule number, or accession number).
- `url` or `path`. `path` is relative to the domain folder and must exist with a
  matching `sha256` recorded on the `Source` record (L2 gate).
- `quote`: verbatim text from the source. Never rewrite a quote in ASD-STE100.
  For `SYNTHESIS` notes (internal reasoning not attributed to an external work),
  `quote` holds the concise statement of the synthesis and `title` states it is a
  domain synthesis. A `SYNTHESIS` note never masquerades as an external quote.
  External standards and notes require `quote` of at least 40 characters (L3 gate
  for `active` domains) and `retrieved_at` ISO date for URL sources.
- `retrieved_at`: ISO date `YYYY-MM-DD` for URL sources.
- `sha256`: hex digest of the file at `path` when `path` is set.

When compiling `skill.pb`, the compiler resolves every `EvidenceRef.source_id`
against the domain source store and inlines the full `Source` records needed by
the domain into `domain.standards` and `domain.practitioner_notes` inside
`skill.pb`. Runtime `retrieve` reads source quotes from `skill.pb` only.

### 1.7 Folder layout (authoring repository)

```
repo/
├── Domains/
│   └── <domain-id>/                       # flat; kebab-case; equals manifest id
│       ├── DOMAIN.textproto               # domain manifest (no inline components/sources)
│       ├── Standards/                     # one file per normative Source id
│       │   └── <source-id>.textproto
│       ├── Practitioner-Notes/            # one file per note Source id
│       │   └── <note-id>.textproto
│       ├── Assets/                        # optional local artifact files (sha256 pinned)
│       ├── Evals/
│       │   └── routing.textproto          # optional golden routing suite (.textproto, never JSON)
│       └── <component-id>/
│           ├── COMPONENT.textproto        # id, title, summary, boundary, depends_on, entry_principle
│           └── Principles/
│               └── <principle-id>/
│                   ├── PRINCIPLE.textproto    # law, why, how, scope, break, evidence refs, related_guides
│                   └── Guides/
│                       └── <guide-id>.textproto  # core guide (plus optional named variants)
├── Schema/
│   └── lucid.proto                        # single source of truth for all records and wire codec
├── core/                                  # pure safe Rust: model (generated), textproto, wire, sha256, gate, compiler
├── cli/                                   # pure safe Rust: binary-pack runtime, gate, compiler, installer, updater
└── tools/codegen/                         # pure safe Rust generator from Schema/lucid.proto to Rust code
```

Disk manifests (`DOMAIN.textproto`, `COMPONENT.textproto`, `PRINCIPLE.textproto`)
never embed `components`, `principles`, `guides`, `standards`, or
`practitioner_notes`. Those fields are populated by the loader from folders and
inlined by the compiler into `skill.pb`.

### 1.8 Evals record format (golden routing)

`Evals/routing.textproto` holds one `RoutingSuite` message containing `domain`
and repeated `RoutingCase` records (`query`, `expect_guides` repeated string,
`forbid_guides` repeated string, `hard_negative` bool). Golden sets are
`.textproto`, never JSON. Recorded with/without-skill task evaluations live in
one or more additional `.textproto` files under `Evals/` (convention:
`Evals/task-eval.textproto`), each holding a `TaskEvalReport` with at least one
paired `task_id` run both blind (`used_guides: false`) and guided
(`used_guides: true`), and non-empty `model_label`.

## 2. Storage format and single-source codegen

1. JSON and JSONL are banned for all skill data, manifests, evals, and lockfiles in
   `Domains/`.
2. Authored records use proto3 text format (`.textproto`). Unknown fields and
   duplicate singular fields are rejected at parse time.
3. `Schema/lucid.proto` is the single source of truth. Rust structs, enum types,
   deterministic proto3 wire encoders/decoders, and textproto mappings are
   generated from it into checked-in Rust source.
4. `cargo test` and CI run codegen in check mode and fail if the checked-in
   generated file differs by even one byte from what `Schema/lucid.proto`
   produces. Hand-editing generated files is forbidden.
5. Canonical wire encoding is deterministic: ascending field number order, no
   unknown fields written, repeated fields in list order, no maps.
6. Each compiled domain pack (`skill.pb`) is encoded as a `SkillPack` message in
   binary wire format carrying:
   - `magic`: literal `"lucid.skillpack.v6"`.
   - `schema_hash`: hex SHA-256 of the exact `Schema/lucid.proto` bytes (embedded
     as a constant by codegen; mismatch rejects the pack with a clear error).
   - `source_commit`: git commit that produced the pack (empty if unknown).
   - `content_sha256`: hex SHA-256 of the canonical `Domain` payload bytes inside
     the pack, verified on load (fail closed on corruption or partial writes).
   - `domain`: the complete compiled `Domain` message.
7. Runtime commands (`search`, `retrieve`, `list`, `index`, `show`) read `skill.pb`
   binary packs only. They never open, parse, or require `.textproto` files, and
   they never require `Domains/` or a machine-wide source directory to be present.
   Build-time commands (`gate`, `compile`, `migrate`) read `.textproto` source trees.
8. Implementation constraints: pure safe Rust (`#![forbid(unsafe_code)]`), no
   `*-sys` crates, no JSON crates, no external code generator binaries such as
   `protoc` required at build time. All code and tests build with `cargo build`
   and `cargo test` offline. SHA-256 is implemented in pure Rust with RFC test
   vectors.

## 3. Language and writing rules (ASD-STE100)

1. Use approved words. Use one word for one meaning.
2. Write instructions in active voice and imperative mood. One action per step.
3. Keep instruction sentences short (target 25 words or fewer). Every step states
   its expected observable result in `expected`.
4. `why` states a causal mechanism, not a slogan. Steps may be concise without
   becoming empty telegraphy like `"Describe the work"`. A step must give a
   decision criterion or concrete object of action.
5. Do not use marketing words, filler, or vague qualifiers (`"seamless"`,
   `"robust"`, `"best-in-class"`, `"leverage"`).
6. Use the same term for the same thing in every file.
7. Keep source quotes verbatim. Quotes and code are exempt from ASD-STE100.
8. Explicit precedence in every domain manifest `precedence` field:
   `hard safety/security invariants > user's explicit task specification >
   user's standing project rules (AGENTS.md, CLAUDE.md, memory) > domain principle
   laws > stylistic defaults`. A skill never overrides an explicit user choice.

`Default.md` remains banned. Never restore its "name the default, name its
opposite, pick a third" rule as a generic boilerplate preamble across domains.
Domain `workflow` and `precedence` fields carry domain-specific framing, and any
anti-default method that a domain uses is a specific principle with evidence,
not a boilerplate prefix.

## 4. Medium profiles (content varies, schema does not)

`Domain.primary_medium` uses `Medium`: `MEDIUM_CODE`, `MEDIUM_PROCEDURE`,
`MEDIUM_VISUAL`, `MEDIUM_MATERIAL`, `MEDIUM_TEXT`, `MEDIUM_MIXED`.

The folder layout, `PRINCIPLE` fields, `Guide` fields, and gates are identical for
every medium. The medium profile controls which `ArtifactKind` values are natural
for a domain and the L3 artifact substance check:

| Medium | Expected primary `ArtifactKind` examples | Typical `verify` checks |
|---|---|---|
| `MEDIUM_CODE` | `CODE`, `CONFIG`, `WORKED_EXAMPLE` | Automated tests/commands with `limit` + edge-case review |
| `MEDIUM_PROCEDURE` | `WORKED_EXAMPLE`, `CHECKLIST_SPEC`, `SPECIMEN` | Rubric pass condition + second-pass blind check |
| `MEDIUM_VISUAL` | `SPECIMEN`, `DIAGRAM`, `WORKED_EXAMPLE` | Measurement/contrast checks + visual eye check noting reproduction limits |
| `MEDIUM_MATERIAL` | `FORMULA`, `SPECIMEN`, `WORKED_EXAMPLE` | Physical measurement/chart match with kiln/light/environment variance `limit` |
| `MEDIUM_TEXT` | `SPECIMEN`, `WORKED_EXAMPLE` | Banned-phrase/lint check + independent reader comprehension check |
| `MEDIUM_MIXED` | Any combination matching the specific principle | Combination of the above |

`guide.artifacts` must never be empty for an `active` domain (L3 gate), and `CODE`
artifacts must never be demanded from non-code domains (no L1/L2 artifact-kind
presence requirement exists).

## 5. Architecture and routing

1. Domain is the skill unit. Each domain is self-contained.
2. Themes are catalog tags for browsing (`lucid index --theme software`) and
   bundle installation (`lucid install --theme software`). Users can also install
   selected domains (`--domains a,b`) or all active domains explicitly (`--all`).
3. Do not install all domain skills into harness skill directories by default.
   Default install behavior is explicit: named domains, named themes, or a small
   optional gateway router skill.
4. Every installed domain `SKILL.md` contains real usable procedure access:
   - frontmatter `name` and `description` (clear when-to-use and when-NOT-to-use
     boundaries; avoid every domain shouting `MANDATORY` simultaneously);
   - domain `precedence` and `workflow`;
   - component index and principle law index with guide IDs;
   - exact `lucid retrieve` and `lucid search` commands with the pack path so the
     model can pull full guides on demand (progressive disclosure, MWG pattern).
5. An optional gateway skill (name `lucid`, metadata marker `lucid: router`) helps
   select domains across what is installed and enforces the retrieval loop:
   - Step 1: `search` with a 2–5 word action query (within one domain via `--pack`
     when a domain is already active, or across installed packs).
   - Fallback ladder: if results are weak or empty, rephrase once with a concrete
     noun or synonym; then list components/principles with `list`; if still no
     match, proceed without unrelated guides rather than forcing a bad match.
   - Step 2: `retrieve` one or more guide IDs from the chosen domain pack.
   - Step 3: cross-check implementation against the guide's `verify` and
     `fallbacks`, respecting precedence.
6. Router and updater stay small. Neither embeds domain craft knowledge. Keep one
   updater only (`lucid-updater`, metadata marker `lucid: updater`). Do not create
   per-domain updaters.
7. Updater must fetch upstream truth, not rewrite stale local files:
   - Fetch a pinned git ref/commit from the Codeberg remote into a temporary
     directory (without executing fetched scripts or building fetched code), or
     download a versioned release pack with its published SHA-256.
   - Run schema load, L1/L2 gate, and deterministic in-memory compilation to
     `skill.pb` using the running `lucid` binary's own compiler.
   - Verify pack `schema_hash` compatibility with the running binary.
   - Atomically write `SKILL.md` and `skill.pb` per domain (write temp files, fsync,
     rename; keep backups of replaced files until all succeed; roll back on error).
   - Remove only skills carrying a Lucid ownership marker that are no longer in
     the managed set. Never touch foreign skills.

## 6. Gate architecture (four tiers)

The gate is pure Rust, fail-closed, and reports all issues per tier.

### L1 — Schema and storage gate (all domains, including `draft`)
1. Codegen sync check (`lucid.proto` generates checked-in Rust byte-for-byte).
2. Strict textproto parse; unknown fields rejected; `id == folder/file name`.
3. Folder layout exact (section 1.7); no inline embedded `guides`/`standards`/
   `practitioner_notes` in `PRINCIPLE.textproto`/`DOMAIN.textproto`.
4. No `.json` or `.jsonl` files in `Domains/` or in skill packages; no `Default.md`.
5. Kebab-case identifiers matching `^[a-z0-9]+(-[a-z0-9]+)*$` (ASCII lowercase
   letters or digits separated by single hyphens; no underscores, no leading,
   trailing, or doubled hyphens) enforced by `valid_ident`. L2 migration converts
   legacy underscore IDs to hyphens and fixes collisions deterministically.
6. `DOMAIN.textproto` required scalars present (`id`, `title`, `description`,
   `theme`, `status`, `precedence`, `workflow`).

### L2 — Graph and reference integrity gate (all domains, including `draft`)
1. `guide.principle_id` equals its owner principle's `id`.
2. Exactly one default core guide (`variant` empty) per principle; each variant
   guide has a unique non-empty `variant` within its principle and a globally
   unique `guide.id` within the domain.
3. All `evidence[].source_id` IDs exist in this domain's `Standards/` or
   `Practitioner-Notes/` store; `source_id` is globally unique inside the domain
   across both folders.
4. Every `guide.sources` ID is present in `principle.evidence` and exists in the
   domain store. No dangling `related_guides` or `see_also` (intra-domain) IDs.
5. `Component.depends_on` references components in the same domain and is acyclic.
6. `related_domains` and `Exclusion.redirect_domain` are advisory/catalog only —
   never required for loading, compiling, or retrieving this domain.
7. `Source.path` and `Artifact.path` files exist inside the domain folder (no `..`
   escape outside the domain directory) and `Source.sha256` matches the file
   bytes.
8. Domain manifest `theme` is non-empty and known. `status` is `active` or `draft`.
9. Compiled `skill.pb` roundtrips losslessly and deterministically.

### L3 — Provenance and content substance gate (mandatory for `active` domains)
1. At least one external `Source` (`STANDARD`, `SPECIFICATION`, `PAPER`,
   `PRACTITIONER_NOTE`, `DATASET`) per principle in `evidence` unless an explicit
   reviewed synthesis justification is recorded; no `example-*` source IDs.
2. External source quotes are verbatim and at least 40 characters, with locator
   and (for URL sources) `retrieved_at` ISO date. Local HTML/asset files are
   substantive, not title-only stubs (minimum 1024 bytes or structured non-trivial
   content beyond a heading).
3. `EvidenceRef.relevance` is non-empty and not identical across sibling
   principles citing the same source ID.
4. Non-empty `law`, `why`, `how`, `scope`. `law`, `why`, `how`, and
   `deliberate_break.condition` pairwise similarity stays below a paraphrase
   threshold. `break_allowed == false` iff `deliberate_break` is absent. No
   self-negating break text.
5. `when`, `when_not`, `steps` (each step `instruction` and `expected` non-empty),
   `artifacts`, `pitfalls`, and `verify` (each check `pass_condition` and `limit`
   non-empty) present on every active guide.
6. Artifact substance by medium: no single-line tautological predicates
   (`!facts.is_empty()` style) masquerading as procedure examples; code artifacts
   contain real logic and match their language tag; specimen and worked-example
   artifacts contain concrete annotated or before/after content.
7. Anti-boilerplate checks: no global anti-default preamble boilerplate; ASD-STE100
   banned filler words rejected in instructions.
8. Cross-domain verbatim check at repository level: two different domains must
   not share a byte-identical guide body (`steps` + `artifacts`).

### L4 — Behavioral and routing evals (mandatory for `active` domains)
1. Standalone domain routing eval: run each domain pack in isolation (no other
   domain packs loaded). Golden `Evals/routing.textproto` cases: at least 12
   positive cases and at least 6 hard-negative cases per active domain. Measure
   Top-5 guide hit rate and ensure forbidden guides do not dominate hard negatives.
2. Cross-pack / theme routing eval when packs are combined: domain selection
   respects `exclusions` and returns per-domain grouped hits rather than hiding
   all other domains when a query spans domains.
3. With/without-skill task evaluation for pilot and newly activated domains:
   held-out tasks run blind vs with retrieved guides, scored against the guides'
   own `verify` criteria. Record results as `.textproto` records in domain `Evals/`.
4. A domain may merge as `draft` with L1/L2 green only. It becomes `active` (and
   installable/searchable by default) only when L3 and L4 are green.

## 7. CLI contract (L3 target)

| Command | Reads | Purpose |
|---|---|---|
| `lucid search "<query>" [--pack FILE ...] [--domain ID] [--theme TAG] [--include-draft] [--top N]` | `skill.pb` | Rank guides (BM25 + phrase/alias boosts, dedup by guide ID, diversity cap per component). Across multiple packs, group hits by domain; never hard-drop all other domains when a query spans them. |
| `lucid retrieve <guide-id>[,...] --pack FILE` (or installed domain) | `skill.pb` | Print PRINCIPLE header + guide sections in canonical order (section 1.5), with verbatim source quotes and locators. Never reads another pack. On large output (>9 KB) also write full output to a temp file and instruct reading it with the Read tool. |
| `lucid list --pack FILE [--component ID]` | `skill.pb` | Component/principle/guide tree for fallback browsing. |
| `lucid index [--root DIR] [--theme TAG] [--include-draft]` | `skill.pb` headers | List installed domains grouped by theme with capabilities and exclusions. |
| `lucid show principle <domain>/<component>/<principle> --pack FILE` | `skill.pb` | Print principle record and its core guide ID. |
| `lucid check <kind> <path>` | target file | Deterministic checks in pure Rust (e.g. prose banned marks) with `keepWhen`/`dropWhen` guidance and declared coverage limit. |
| `lucid gate [--tier L1\|L2\|L3\|L4] [--domains DIR]` | source tree | Run tiered gates. Default: L1+L2 on all, L3+L4 on `active`. |
| `lucid compile [--domains DIR] [--out DIR]` | source tree | Compile each domain to `<domain>.skill.pb` after required gates; deterministic. |
| `lucid install (--domains a,b \| --theme t \| --all) [--root DIR \| --auto] [--router]` | source tree (build) | Compile-gate and write self-contained domain folders (`SKILL.md` + `skill.pb`) plus optional router and single updater. |
| `lucid update [--root DIR \| --auto] [--ref REF]` | Codeberg git ref or release | Fetch, verify, gate, atomically update installed Lucid domains with rollback. Never updates from stale local copies silently. |

Runtime packs never depend on `~/.local/share/lucid/Domains`. That legacy global
source directory is obsolete and must not be created by new installers.

## 8. Taxonomy rules

1. Domain set is open; craft domains pass domain tests (independent craft boundary,
   clear triggers and `exclusions`, standalone completeness).
2. `ui` is visual design of screens. `design` is the universal craft of design — a
   standalone domain. Other domains author their own design applications locally;
   they do not import `design` at runtime.
3. `architecture` is `system-design`. `language` is `natural-language`.
4. `programming-languages` must contain real language components (Rust, Python,
   JavaScript/TypeScript, C, etc.) or be renamed back to `rust` until sibling
   languages exist. Its `description` and `triggers` must match its actual
   contents (never a Rust-only description on a `programming-languages` ID).
   Resolved 2026-12-24: Rust-only `programming-languages` (single `rust` component)
   was renamed back to `rust`, upgraded to full L1–L4, and promoted to `active`.
   Reintroduce a multi-language domain ID only when sibling language components
   with real content exist.
5. Each domain `description` states concise trigger phrases and `DO NOT trigger`
   boundaries; structured `exclusions` records list out-of-scope topics with
   suggested redirect domain IDs for catalog display.

## 9. Dependency-ordered build plan

Layers merge and push in this strict order. Never push a layer that breaks
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test --release`, codegen sync checks, or applicable gates.

1. **L0 Spec truth**: this file; URLs point to `lucid-skills`; locked decisions.
2. **L1 Schema and codegen**: `Schema/lucid.proto` v6 + pure-Rust generator +
   generated `Domain`/record structs, textproto mappings, deterministic wire
   codecs, pure-Rust SHA-256, `SkillPack` envelope, generated `RoutingSuite` eval
   records, codegen sync unit test, roundtrip and determinism tests. v6 code lands
   as a clean module alongside v5 during L1 so every commit builds green; v5 code
   is removed when L2/L3 cut over.
3. **L2 Canonical store and per-domain compiler**: new folder loader, L1/L2 gates,
   deterministic per-domain `skill.pb` compiler, Rust migration from the current
   layout to v6 layout (`DOMAIN.textproto`, `PRINCIPLE.evidence` refs with
   relevance, 1 core guide + `related_guides` refs, ID collision and underscore
   fixes, legacy `code` converted to `Artifact`, theme assignment, domain
   `precedence`/`workflow` specific framing, domains without proven L3/L4 marked
   `draft` and proven domains marked `active`), fixture updates, tests. Push.
4. **L3 Binary runtime, gates L3/L4, delivery, updater**: binary-only runtime CLI,
   BM25/phrase/alias search over compiled packs, multi-ID `retrieve` with source
   quotes, domain `SKILL.md` renderer, explicit `--domains`/`--theme`/`--all`
   install, optional gateway router and single updater, real fetching `update`
   with atomic swap and rollback, L3 content substance lints, L4 golden routing
   harness, pure-Rust `check` subcommands, updated installers and CI. Push.
5. **L4 Foundation content (Done)**: `natural-language`, `design`,
   `system-design`, and `programming` are active L1–L4 with real evidence,
   executed or specimen artifacts, golden routing sets, and paired task evals.
   `programming-languages` taxonomy is resolved (renamed to `rust` and promoted
   to `active`). Pushed per completed domain.
6. **L5 Archetype pilots (Done)**: standalone `system-design`, `ai-engineering`,
   and the non-code pilot `art-history` are complete and `active` at full L1–L4
   standards with medium-native artifacts (Python CODE in `ai-engineering`;
   specimens, worked examples, diagrams and checklist specs in `art-history`),
   live-verified external sources, zero placeholder stubs, golden routing suites
   (55/58 and 24/24 Top-5 respectively), and paired blind/guided task evals.
   Pushed per pilot.
7. **L6 Scale and release**: complete remaining domains in authoring waves and
   theme bundles as standalone packs; publish versioned per-domain `.skill.pb`
   release assets with SHA-256 on Codeberg. Push per theme wave.
