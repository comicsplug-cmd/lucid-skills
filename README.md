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
| L1 | `lucid.proto` v6 + pure-Rust codegen, generated model/wire/textproto, SHA-256 | In progress |
| L2 | Canonical store loader, L1/L2 gates, per-domain `skill.pb` compiler, v5→v6 migration | Pending |
| L3 | Binary-only runtime CLI, L3/L4 gates, domain-first installer, real updater | Pending |
| L4 | Standalone foundation domains (`natural-language`, `design`, `system-design`, `programming`) | Pending |
| L5 | Archetype pilots (`system-design`, `ai-engineering`, non-code pilot) | Pending |
| L6 | Remaining domain waves and per-domain binary release packs | Pending |

Note: until L2 and L3 merge, the legacy v5 CLI commands and old installer script
install the old layout. Do not run `install.sh` on intermediate rollout commits;
use the development build and test commands below. The installers and CLI switch
to self-contained per-domain packs in L3.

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
