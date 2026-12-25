# Lucid Skills

Lucid Skills is a set of **standalone domain skills**. Each domain is one craft and
installs and runs on its own as a self-contained folder (`SKILL.md` + compiled
binary pack `skill.pb`). Domains can be tagged with **themes** (`software`, `art`,
`marketing`, etc.) purely for catalog browsing and bundle installation — themes
are never runtime dependencies or folder nesting levels.

All skill records use Protocol Buffers proto3 (`.textproto` for authoring,
deterministic binary wire format for runtime packs). JSON is banned for skill
data. All code is pure safe Rust with no `-sys` crates.

`SYSTEM.md` is the authoritative specification. Read it before changing the
model, layout, schema, gates, or CLI.

## Build rollout state (v6)

We build and push in strict dependency order defined in `SYSTEM.md` section 9:

| Layer | Scope | Status |
|---|---|---|
| L0 | Spec reconciliation, locked domain/theme model, canonical URLs | Done |
| L1 | `lucid.proto` v6 + pure-Rust codegen, generated model/wire/textproto, SHA-256 | Done |
| L2 | Canonical store loader, L1/L2 gates, per-domain `skill.pb` compiler, v5→v6 migration | Done |
| L3 | Binary-only runtime CLI, L3/L4 gates, domain-first installer, real updater | Done |
| L4 | Standalone foundation domains (`natural-language`, `design`, `system-design`, `programming`) + `programming-languages` -> `rust` taxonomy | Done |
| L5 | Archetype pilots (`ai-engineering` Done, `system-design` already active; non-code pilot `art-history` Done) | Done |
| L6 | Remaining domain waves and per-domain binary release packs | In progress |

### Corpus status after L5

`Domains/` is the flat v6 canonical store with **46 `active` domains** (`adaptation`, `ai-engineering`, `analytics`, `android`, `animation`, `art-conservation`, `art-criticism`, `art-history`, `art-practice`, `ceramics`, `copywriting`, `creative-writing`, `curation`, `design`, `digital-art`, `drawing`, `figure-anatomy`, `glass`, `graphics`, `illustration`, `ios`, `jewelry`, `learning`, `marketing`, `media`, `natural-language`, `paid-ads`, `painting`, `photography`, `physics`, `printmaking`, `product-management`, `programming`, `psychology`, `publishing`, `rust`, `sculpture`, `seo`, `sequential-art`, `statistics`, `system-design`, `technical-documentation`, `textile`, `ui`, `ux`, `worldbuilding`)
and **13 `draft` domains**. L4 foundations, L5 pilots, and L6 theme waves promote
domains one by one to `active` at full L1–L4 standards with verbatim live-verified external
sources, medium-native artifacts, golden routing suites (`Evals/routing.textproto`),
and paired blind/guided task eval reports (`Evals/task-eval.textproto`).
Under L4.4, remaining domains stay `draft` until promoted through L3/L4 with substantive
artifacts and `Evals/` records. Legacy v5 modules, commands (`route`/`find`/`brief`), and the
`~/.local/share/lucid/Domains` source-store runtime dependency are removed.

Consequences while 13 domains remain `draft`:

- `lucid gate` (default) checks L1+L2 on all 59 domains and L3+L4 on the 46 `active` ones.
  `lucid gate --tier L3,L4` explicitly evaluates every domain's readiness.
- `lucid install --all`, `lucid install --theme ...`, and default runtime search
  exclude drafts. Pass `--include-draft` to opt into a draft domain or pack.
- `--pack FILE` with `search`/`retrieve`/`list`/`show` reads that exact pack.

## Installing

`install.sh` (Linux/macOS) and `install.ps1` (Windows) build the `lucid` binary
from this repository and install **only** the small `lucid` gateway router skill
and single `lucid-updater` skill by default. They never copy `Domains/` into a
global data directory. Set `LUCID_DOMAINS` / `LUCID_THEME` / `LUCID_ALL` (and
`LUCID_INCLUDE_DRAFT=1` during rollout) to install domain packs at install time.

From an existing checkout, build and deliver explicitly:

```sh
cargo build --release
./target/release/lucid install --domains cli --include-draft --router --source Domains --root /path/to/skills
```

Each installed domain folder contains only `SKILL.md` (index, precedence,
workflow, law/guide IDs, and exact CLI commands) and `skill.pb` (verified binary
pack). Foreign skill directories without a Lucid ownership marker are never
overwritten or deleted. `lucid update --auto` (or `--root DIR`) fetches upstream
git truth into a temporary checkout, checks schema hash compatibility, gates and
recompiles with the running binary's own compiler, and swaps atomically with
rollback.

## Runtime commands (read `skill.pb` only)

```sh
lucid search "<2-5 word action query>" --pack path/to/domain/skill.pb
lucid retrieve <guide-id>[,<guide-id>] --pack path/to/domain/skill.pb
lucid list --pack path/to/domain/skill.pb
lucid index --root path/to/skills
lucid show principle <domain>/<component>/<principle> --pack path/to/domain/skill.pb
lucid check prose <file>     # or: lucid check pack <skill.pb>
```

## Development checks (CI-equivalent)

Run these before every push:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
cargo build --release
./target/release/lucid gate --domains Domains
./target/release/lucid compile --domains Domains --out out
./target/release/lucid compile --domains Domains --out out2
diff -r out out2
```
