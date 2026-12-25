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

`Domains/` is the flat v6 canonical store with **7 `active` domains (`ai-engineering`,
`art-history`, `design`, `natural-language`, `programming`, `rust`, and
`system-design`) and 52 `draft` domains**. L4 foundation content and L5 archetype
pilots are complete: `programming-languages` (Rust-only) was renamed back to
`rust` per `SYSTEM.md` 8.4; `ai-engineering` (58 principles, 29 executed Python
artifacts, 55/58 Top-5 routing) and the non-code pilot `art-history` (6 principles,
12 specimen/worked-example/diagram/checklist artifacts, 13 live-verified external
quotes, 24/24 Top-5 routing) are active L1–L4 alongside `natural-language`,
`design`, `system-design`, `programming`, and `rust`. All active domains carry
paired blind/guided deterministic task evals showing guided improvement.
Under L4.4, remaining migrated domains stay `draft` until the L6 authoring
waves bring them through L3/L4 with substantive artifacts and `Evals/` records. Legacy
v5 modules, commands (`route`/`find`/`brief`), and the `~/.local/share/lucid/Domains`
source-store runtime dependency are removed.

Consequences while 52 domains remain `draft`:

- `lucid gate` (default) checks L1+L2 on all 59 domains and L3+L4 on the 7 `active` ones.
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
