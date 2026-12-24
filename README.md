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
| L3 | Binary-only runtime CLI, L3/L4 gates, domain-first installer, real updater | Pending (next) |
| L4 | Standalone foundation domains (`natural-language`, `design`, `system-design`, `programming`) | Pending |
| L5 | Archetype pilots (`system-design`, `ai-engineering`, non-code pilot) | Pending |
| L6 | Remaining domain waves and per-domain binary release packs | Pending |

Note: `Domains/` is now the flat v6 canonical store (59 domains: 35 `active`, 24
`draft`; `Domains/draft/` is retired). `lucid gate` (L1+L2 + codegen sync),
`lucid compile` (`<out>/<domain>.skill.pb`), and `lucid migrate` operate on v6.
Pre-L3 runtime commands (`route`/`find`/`brief`, `show`, `list`, `index`,
`install`, `update`) project the v6 store into the legacy model (active domains
only by default) and switch to binary-only pack reading and self-contained
`SKILL.md` + `skill.pb` delivery in L3. Do not run `install.sh` until L3 merges.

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
