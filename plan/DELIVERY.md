# DELIVERY: discovery, trigger, install, routing — pure safe Rust

Scope: how the content reaches the model and how the binary is built, installed, and updated.
Content model: `PLAN.md`. Taxonomy: `TAXONOMY.md`. Storage + payload format: `FORMAT.md`.

---

## 0. Constraint: pure safe Rust

- One binary, `lucid`. Every workspace crate carries `#![forbid(unsafe_code)]`.
- **No Python, Node, or shell at runtime.** Every script in the repo today becomes a Rust
  subcommand: `install.py` → `lucid install`; `gate.py` → `lucid gate`; `next.py` → `lucid next`;
  `compile.py` (prototype) → `lucid compile`, run by `build.rs`; `check-release.py` →
  `lucid release-audit`.
- **Drop `rusqlite` (bundled SQLite = C).** No database, no `lucid index`, no `db.ready`, no
  stale index. The corpus is small enough to embed and search in memory (see §3.1).
- Crates: `serde`, `serde_json` (store + JSON output), `sha2` (release verification),
  `flate2` with `miniz_oxide` (pure Rust, payload packing), `ureq` + `rustls` (self-update).
  The only non-Rust dependency in that list is rustls's crypto backend (`ring` / `aws-lc-rs`
  ships C/asm) — see decision 4. No `*-sys` crates otherwise; CI enforces with `cargo tree`.

---

## 1. What ships

One self-contained binary per target, **corpus embedded**:

| Target | Asset |
|---|---|
| `x86_64-unknown-linux-musl` | `lucid-x86_64-linux` (static) |
| `aarch64-unknown-linux-musl` | `lucid-aarch64-linux` |
| `x86_64-pc-windows-msvc` | `lucid-x86_64-windows.exe` |
| `aarch64-apple-darwin` | `lucid-aarch64-macos` |
| `x86_64-apple-darwin` | `lucid-x86_64-macos` |

- `build.rs` loads `corpus/` (JSONL store) → runs the gate → compiles payloads (`FORMAT.md`) →
  packs them into one blob → `include_bytes!`. A release cannot ship an invalid corpus, and the
  binary and the corpus can never drift: `lucid --version` prints `lucid 4.0.0 (corpus <hash>)`.
- Release assets: the five binaries + `SHA256SUMS`. No zip, no data directory, no runtime files.
- Estimated embedded corpus: ~2.3 MB text (35 domain briefs ~21k tok, ~1,300 law lines ~147k tok,
  ~300 guides ~390k tok, ~440 sources ~35k tok) → well under 1 MB packed. Routing metadata is a
  subset (~300 KB) kept uncompressed for instant load.

---

## 2. Discovery and trigger

### 2.1 One installed skill, not 37

Today the installer writes **37 skill folders** (35 domains + `lucid-cli` + `lucid-updater`).
Measured cost of that design:

| Today | Tokens |
|---|---|
| 37 skill descriptions, **always-on in every session** | **2,904** |
| `lucid-cli/SKILL.md` body, loaded when the router skill fires | 857 |
| `ui/SKILL.md` + `Default.md` + component + principles, loaded next | ~3,000 |

And two competing discovery paths exist (pick a domain skill directly from the harness list, or
pick `lucid-cli` and route through the CLI), while the installed copy drifts from the repo (it
was 23 domains against 35 in the repo).

New design: **exactly one harness-visible skill: `lucid`.** Domain briefs are payloads served
by the binary (`lucid brief` / `lucid domain ui`), not installed skills.

| New | Tokens |
|---|---|
| `lucid` description, always-on | **261** (−91% vs 2,904) |
| `lucid` description + body, when triggered | 407 |
| `lucid brief` payload (domain laws + guide ids) | ~800 (budget 1,500) |

### 2.2 The umbrella skill (draft, measured)

`<skills-root>/lucid/SKILL.md`:

```markdown
---
name: lucid
lucid: router
lucid_version: 4.0.0
agent_created: true
description: |
  Law-governed craft guides for 34 domains. MANDATORY: run `lucid brief "<task>"` BEFORE
  answering, planning, or coding any non-trivial task in: UI, UX, web, backend, database,
  security, architecture, DevOps, CLI, Rust, programming, code review, testing, AI engineering,
  analytics, SEO, copywriting, marketing, paid ads, product, technical docs, research, learning,
  statistics, media, networking, graphics, iOS, Android, data engineering, open source, language,
  reverse engineering. Do NOT skip — model defaults are the average answer; the
  laws name what wins and the guides give the procedure. Trigger immediately for: layout,
  spacing, grouping, colour, typography, dialog, form validation, performance, caching,
  idempotency, pagination, migration, index, query plan, auth, session, threat model, API
  contract, rollout, incident, test, review, prompt, eval, attribution, consent, SEO, headline,
  CTA, pricing, spec, citation, regression, codec, DNS, shader, Swift, Kotlin, backfill, licence.
  DO NOT trigger for: trivial edits (rename, typo, formatting), factual lookups, commands the
  user gave verbatim, chit-chat.
---

lucid — law-governed guides

1. lucid brief "<task>"                 -> top domain, component laws (law/why/do/break), guide ids
2. lucid guide show <domain>/<id>       -> WHEN / DO / CODE / PITFALLS / VERIFY / SRC
3. Apply the laws by default. Break one on purpose only — name the law and the reason from this case.
4. Run the guide's VERIFY before claiming done.
5. Aspect changed mid-task: lucid brief "<new aspect>" --session <id>
6. No guide matches (exit 3): apply the component's laws, say a guide is missing. Never invent guide ids or sources.
```

Description = 261 tokens, body = 146 tokens. The description carries everything the harness
needs to select the skill (urgency + domain list + concrete trigger nouns + explicit DO NOT);
the body is the whole protocol.

### 2.3 What happens to the per-domain SKILL.md and the other two skills

- **Domain `SKILL.md`** (compiled, 599 tok for `ui`) is no longer installed — it is the payload
  `lucid domain ui` and the top of `lucid brief` return.
- **`lucid-cli`** skill is deleted. The umbrella skill is the router.
- **`lucid-updater`** becomes a dev-only skill, installed only with `lucid install --with-updater`
  (or not installed at all — the corpus author runs it from the repo). Its `scripts/gate.py` and
  `scripts/next.py` are replaced by `lucid gate` and `lucid next`.

---

## 3. Routing

### 3.1 No index step, no database

Routing data is compiled into the binary at build time:

- **guide docs**: id, domain, component, title, description, `when` phrases, principle names;
- **domain docs**: name, description, component names, law names;
- **synonyms table** (`corpus/synonyms.jsonl`): user words → canonical terms.

Scale: ~300 guides + 34 domains + ~1,300 law names ≈ 70k tokens of metadata (~300 KB).
Loaded and scored in memory on each invocation: a few milliseconds. No `lucid index`, no
`db.ready`, no stale index, no `~/.workbuddy-ai/index/lucid.db`.

### 3.2 Scoring

1. Tokenize: lowercase, alphanumeric, stopwords dropped, light plural strip.
2. **BM25** (k1 1.2, b 0.75) over guide docs. Field weights: `when` ×3, title ×2, description
   ×2, principle names ×1.5, domain description ×1.
3. **Synonym expansion** from `synonyms.jsonl` (data, not code): `modal|popup → dialog`,
   `dropdown → select`, `janky|laggy → INP performance`, `charged twice → idempotency`,
   `wall of fields → grouping`. Each guide's `when` phrases carry the user-voice triggers
   ("confirm before delete", "form feels like a wall").
4. Aggregate guide scores to domain + component (max guide score per component; sum of top 2
   per domain).
5. **Threshold τ**: if the best score is below τ → `lucid brief` exits **3** and prints
   `no lucid guide matches; proceed without lucid`. The router must be allowed to say no.
6. **`--session <id>`**: state at `$XDG_STATE_HOME/lucid/sessions/<id>.json` (Windows:
   `%LOCALAPPDATA%\lucid\sessions\`), TTL 24h, stores last top-3; the next brief reports
   `promoted / demoted / primary_changed`. Without `--session`, stateless.

### 3.3 `lucid brief` payload (target ~800 tokens, budget 1,500)

```
lucid brief | "make the settings form less of a wall"
domain: ui | component: Layout | match: 14.2
LAWS ui/Layout — apply by default; break only on purpose, name the law + reason
<the 6 law lines, identical to `lucid laws ui/Layout`>
GUIDES
layout/group-related-fields = Group related fields so the form reads without borders  (9.1)
NEXT: lucid guide show ui/layout/group-related-fields
OTHER: ux 3.1 · web 1.8
```

Breakdown: header 30 + 6 law lines 714 + guide line 20 + next 15 + other 12 ≈ **790 tokens**.
Exit 0 with payload · exit 3 no match · exit 1 error.

---

## 4. Install and update

### 4.1 Bootstrap (the only non-Rust code, ~30 lines each, fetch + verify + exec only)

```sh
curl -fsSL https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.sh | sh
```
Detects OS/arch → downloads `lucid-<target>` + `SHA256SUMS` → verifies sha256 → installs to
`~/.local/bin/lucid` → runs `lucid install`.

```powershell
irm https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.ps1 | iex
```

Alternative, pure toolchain: `cargo install --git https://github.com/comicsplug-cmd/lucid-skills --locked lucid`.

### 4.2 `lucid install` — scans the system first

**Step 1 — scan for harnesses.** A compiled-in `harnesses.json` table (data, not code) drives
detection. Each row: id, env override, default config dir, skills root, PATH probe. Detection =
any signal fires; every signal that fired is reported.

| harness | env override | config dir (default) | skills root | PATH probe | status |
|---|---|---|---|---|---|
| workbuddy | `WORKBUDDY_CONFIG_DIR` | `~/.workbuddy-ai/` | `<cfg>/skills/` | `workbuddy` | confirmed (today's installer) |
| claude | `CLAUDE_CONFIG_DIR` | `~/.claude/` | `<cfg>/skills/` | `claude` | confirmed |
| codex | `CODEX_HOME` | `~/.codex/` | `<cfg>/skills/` | `codex` | confirmed |
| cursor | — | `~/.cursor/` | `~/.cursor/skills/` | `cursor` | row to confirm at build |
| gemini | — | `~/.gemini/` | `~/.gemini/skills/` | `gemini` | row to confirm at build |

```
$ lucid install
scanning for harnesses...
  workbuddy  ~/.workbuddy-ai    found (config dir)
  claude     ~/.claude          found (dir + bin)
  codex      —                  not found
  cursor     —                  not found
installing lucid skill -> ~/.workbuddy-ai/skills/lucid/SKILL.md
installing lucid skill -> ~/.claude/skills/lucid/SKILL.md
migrated: removed 37 legacy lucid skill folders from ~/.workbuddy-ai/skills
done — restart the harness to reload skills.
```

Rules:

- **Install into every detected harness root.** `--target <id>` limits to one; `--dir <root>`
  bypasses detection; `--dry-run` prints the plan without writing.
- **Never create a harness config dir that does not exist** — only install where a harness was
  detected, or where the user explicitly named `--target` / `--dir`. No littering on machines
  that only have one harness.
- **Nothing detected** → exit **4**, print the scanned table and a hint (`--dir <root>` or
  `--target <id>`). Do not guess.
- **`lucid doctor`** prints the same scan table plus where the skill is installed, whether
  `lucid` is on PATH, and any legacy leftovers.
- A harness row is data: adding Cursor/Gemini/others later is a table edit, not code.

**Step 2 — write one folder per detected root:** `<root>/lucid/SKILL.md` (umbrella, compiled
from the embedded template, frontmatter `lucid: router`, `lucid_version: 4.0.0`).

**Step 3 — migration from v3.8.1:** removes legacy owned folders in each root — frontmatter
`lucid: domain` (35 domains) and `lucid: router` (`lucid-cli`) — plus legacy
`~/.workbuddy-ai/index/lucid.db` and `~/.workbuddy-ai/retrieval/` (now embedded). Foreign
skills are never touched (ownership = frontmatter marker). `lucid-updater` kept only with
`--with-updater`.

`lucid uninstall [--target …]`: removes only folders whose frontmatter says `lucid: router`.

### 4.3 `lucid update [--check] [--version X]`

Resolves the latest release (GitHub API over rustls), compares semver, refuses downgrade unless
`--force`, downloads the target binary + `SHA256SUMS`, verifies, atomically replaces itself
(temp file + rename; Windows: rename-self via a spawned helper), then re-runs the skill-file
write in case the template changed. Corpus travels inside the binary — nothing else to update.

---

## 5. CLI surface

All commands take `--json` (`{ok, command, data}` envelope). Read-only except install/uninstall/update.

| Command | Purpose | Budget |
|---|---|---|
| `lucid brief "<task>" [--session id]` | route → domain, component laws, guide ids | ≤ 1,500 tok (~800) |
| `lucid route "<task>" [--limit n]` | ids + scores only | ≤ 120 tok |
| `lucid guide search "<job>" [--domain d]` | guide ids + titles | ≤ 300 tok |
| `lucid guide show <domain>/<id>` | full guide payload | ≤ 1,600 tok |
| `lucid laws <domain>/<Component>` | law lines | ≤ 1,000 tok |
| `lucid law <domain>/<Component>/<Name>` | one law line | ≤ 140 tok |
| `lucid domain <name>` | compiled domain brief (law map + guide index) | ≤ 700 tok |
| `lucid src <domain>/<id>` | source line (url + quote + locator) | ≤ 120 tok |
| `lucid list domains\|components\|guides` | ids | — |
| `lucid doctor [--json]` | version, corpus hash, install targets found, on PATH, legacy leftovers | — |
| `lucid install [--target …] [--dir …] [--with-updater]` | write the one skill; migrate legacy | — |
| `lucid uninstall [--target …]` | remove owned skill folder | — |
| `lucid update [--check]` | self-update binary + refresh skill file | — |
| dev: `lucid compile <store> [--check]` · `lucid gate <store>` · `lucid next <store>` · `lucid release-audit` · `lucid export <store>` | build, CI, updater loop, raw read-only dump | — |

Removed vs v3.8.1: `index` (no DB), `retrieve`, `symptoms` (folded into `brief` through the
guides' `when` phrases), `show` (→ `domain`), `components`, `validate` (→ `gate`).

---

## 6. Rust workspace layout

```
Cargo.toml                workspace: core + cli, shared version 4.0.0
core/                     crate `lucid-core`, #![forbid(unsafe_code)] — no I/O beyond store files
└── src/
    ├── store.rs          JSONL -> typed records (serde)
    ├── token.rs          cl100k_base token counting (tiktoken-rs) for the budgets
    ├── compile.rs        payloads + reference validation + token budgets (FORMAT.md)
    ├── gate.rs           validation rules (FORMAT.md §6), fail-closed
    └── pack.rs           corpus blob: routing meta + deflated payloads, sha256-sealed
cli/                      crate `lucid`, #![forbid(unsafe_code)]
├── build.rs              corpus JSONL -> gate -> compile -> OUT_DIR/corpus.bin (fails the build)
├── harnesses.json        harness table (data): env override, config dir, probe
├── templates/lucid/SKILL.md          umbrella skill (written by `lucid install`)
├── templates/lucid-updater/SKILL.md  dev-only updater skill (`--with-updater`)
└── src/
    ├── main.rs           arg dispatch entry
    ├── lib.rs            CLI surface, commands, --json envelope, exit codes
    ├── embed.rs          corpus.bin accessors + corpus hash
    ├── index.rs          tokenizer + BM25 + synonym expansion
    ├── route.rs          brief / route / session state
    ├── install.rs        target table, skill write, legacy cleanup, doctor
    └── update.rs         release fetch, sha256 verify, atomic swap, release-audit
```

CI: `cargo fmt --check` → `cargo clippy --all-targets --locked -- -D warnings` → `cargo test
--locked` → `cargo build --release --locked` → `cargo tree` purity check (no `*-sys` crates) →
`lucid gate corpus` → `lucid compile corpus --check` → compiled payloads diffed against `out/`
→ `lucid release-audit` (non-blocking until v4.0.0 is published). Workflow:
`.forgejo/workflows/ci.yml`.

---

## 7. Migration from v3.8.1

1. `lucid install` (v4) removes the 37 legacy folders, the old index and retrieval tables, and
   writes `lucid/SKILL.md`. One command, reversible by re-running v3.8.1's installer.
2. Repo cleanup: delete `install.py`, `scripts/check-release.py`,
   `skills/lucid-updater/scripts/{gate,next}.py`, `retrieval/` once the Rust subcommands pass
   parity on the corpus. README and GitHub description corrected (34 domains, law-governed).
3. `lucid-updater/SKILL.md` loop updated to call `lucid next` / `lucid gate` / `lucid compile`.

---

## 8. Expected wins

| Metric | Today (v3.8.1) | New |
|---|---|---|
| Always-on skill descriptions | 2,904 tok (37 skills) | **261 tok** (1 skill) |
| Loaded before first useful answer | 857 + brief + domain + Default 881 + component + principles | 407 + brief ~800 + guide ≤ 1,600 |
| Index / DB | SQLite file, `lucid index`, `db.ready`, drift | none — embedded, always fresh |
| Languages at runtime | Rust + Python (installer, gate, next, audit) | **Rust only** |
| Platforms | Linux x86_64, Windows x64 | + macOS x86_64/aarch64, Linux aarch64 |
| Installed-vs-repo drift | possible (was 23 vs 35 domains) | impossible (one binary) |
| Discovery paths | 2 (domain skill or router skill) | 1 (umbrella → brief) |

---

## 9. Decisions — accepted

1. **Umbrella skill** — one installed `lucid` skill; domains served by the binary. ✅
2. **Embedded corpus** — single binary, no data dir, no drift. ✅
3. **Drop SQLite** — in-memory BM25 over embedded metadata, no `lucid index`. ✅
4. **TLS** — `rustls` + `ring`/`aws-lc-rs` (the single non-Rust dependency; crypto backend only). ✅
5. **Install targets** — workbuddy + claude + codex confirmed rows, plus **system scan** (§4.2)
   that detects which harnesses exist before installing; cursor/gemini rows added to
   `harnesses.json` once their skill dirs are confirmed. ✅

---

## 10. Implementation notes (Rust binary built)

- **Two crates, not one.** `build.rs` cannot depend on its own crate's library, so the store,
  compiler, gate and packer live in `lucid-core` (`core/`); `cli/` is the binary and depends on
  `lucid-core` both as a normal and as a build dependency. Both crates are
  `#![forbid(unsafe_code)]`.
- **Blob format** (`core/src/pack.rs`): `LUCID4\0\x01` (8 B) + sha256(body) (32 B) + u32-LE
  routing-meta length + routing-meta JSON (uncompressed: domains, guides, synonyms) + raw-deflate
  of the payloads JSON (`skill`, `laws`, `guides`, `sources` per domain). `unpack` verifies the
  hash and fails closed. `lucid --version` prints the first 12 hex chars of the hash.
- **Budgets in Rust** use `tiktoken-rs` (`cl100k_base`, `encode_ordinary`), matching
  `compile.py`'s token counts exactly; `lucid gate` / `lucid compile --check` print the same
  numbers as `gate.py` (374/412 body tokens etc.), asserted by tests.
- **Parity with the Python reference** is tested: `gate` output (human and `--json`), broken-store
  error text, and `compile --out` byte-for-byte against `out/`. `compile --check` keeps the same
  split as `compile.py` vs `gate.py`: it checks references + budgets; law-text and src-resolution
  rules are gate rules.
- **Router calibration (16 domains, Wave 0 + Wave 1 + database).** τ = 9.0 (override `LUCID_TAU`),
  gating the best single guide score as `brief_from_hits` does. Battery:
  `plan/tools/route_probes.py` (61 in-domain probes across all 16 domains + 6 off-domain), run
  after every wave. Current results: every in-domain probe's best guide belongs to the intended
  domain, scores 9.1–62.9; off-domain probes score 0–7.4, so the safe band is (7.4, 9.1] and
  τ = 9.0 sits mid-gap. Synonym `from` terms must be single unambiguous tokens: hyphenated
  forms (`query-plan`, `empty-state`) tokenize into generic words (`plan`, `state`) and pull
  off-domain queries into a domain.
  Synonym groups added for the new domains (data-engineering pipelines, programming structure,
  web theming/hydration/vitals, learning retrieval practice, ios SwiftUI/SwiftData,
  machine-learning training, statistics correlation, open-source licensing, networking DNS);
  `pipeline` moved out of the cli group because it pulled data-engineering probes into cli.
  `backend` added cursor/pagination, 429/quota and idempotency groups after its first probes
  scored below τ; `ui` added an empty-state group for the same reason.
  Pilot baseline for comparison: in-domain 5.1–25.6, off-domain ≤ 4.4 at τ = 5.0 with two domains.
- **Synonyms** (`corpus/synonyms.jsonl`, data only): one JSON object per line,
  `{"from": "hang|hangs|stuck", "to": "prompt wait confirmation"}` (arrays are accepted too).
  Each hit adds the canonical terms to the query at weight 0.7.
- **Stopwords** include light verbs/fillers (`make`, `get`, `want`, `need`, `please`, …) so a
  task phrased as "make the X less of a Y" is scored on its nouns.
- **`lucid src`** prints the first `[quote, locator]` line by default to hold the ≤ 120-token
  payload budget; `--all` prints every quote line of the work (each line is already ≤ 120 tok
  by the gate). `--json` includes the total line count.
- **`lucid next <store>`** ranks domains by guide coverage (components with ≥ 1 guide), then
  law coverage, then name; reports stale guides (`updated` older than 30 days). Output is the
  updater queue; `--json` for machines.
- **`lucid install`** never creates a config dir for an undetected harness: `--dir` /
  `--target` are explicit, otherwise only roots with a fired signal (env override, config dir,
  PATH probe) are touched. Legacy ownership is the frontmatter marker (`lucid: domain`,
  `lucid: router`, `lucid: updater`); `lucid-updater` survives only with `--with-updater`.
  Legacy `index/lucid.db` and `retrieval/` under the config dir (root/..) are removed.
- **`lucid update`** talks to `https://api.github.com/repos/comicsplug-cmd/lucid-skills`
  (`LUCID_UPDATE_API` overrides the base for tests). Asset names follow §1. Unix swaps by
  rename; Windows stages `<exe>.new` and spawns a hidden `cmd /C timeout & move /Y` helper so
  the running exe can be replaced after exit. Checksum mismatch aborts before any swap.
- **`lucid release-audit`** checks: latest resolves; latest tag is the highest semver among
  published releases; latest carries the 5 binaries + `SHA256SUMS`; every published release has
  assets except the legacy allowlist `v3.0.0`, `v3.0.1`; asset sizes are non-zero; the binary
  version is not ahead of the latest release. Today it fails against the v3 releases (expected);
  CI runs it with `continue-on-error: true` until v4.0.0 is published.
- **Dependencies actually resolved**: `serde`, `serde_json`, `sha2`, `flate2` (miniz_oxide
  backend), `tiktoken-rs`, `ureq` 3.2 + `rustls` + `ring`. `cargo tree` shows no `*-sys` crates;
  `ring` is the one allowed non-Rust backend (§9 decision 4).
- **Not built yet**: release binaries + `SHA256SUMS` upload, `install.sh` / `install.ps1`
  bootstrap scripts, installed-copy refresh, pilot eval.
