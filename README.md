# Lucid Skills

Lucid Skills is a set of independent domain skills. Each domain is a skill. The `lucid`
CLI is the router. The system uses Protocol Buffers proto3 for all skill data. JSON is
banned. All code is safe Rust.

Read `SYSTEM.md` before you change the taxonomy, the folder layout, the storage format,
or the skill model.

## Commands

```sh
cargo test
cargo run -- gate --domains Domains
cargo run -- compile --domains Domains --out out
cargo run -- list --domains Domains
cargo run -- route --domains Domains "my cli hangs waiting for confirmation in CI"
cargo run -- install --domains Domains --root <skills-root> --dry-run
```

## Layout

- `Domains/<domain>/` — one folder for each domain skill.
- `Domains/<domain>/<Component>/Principles/<Principle>/` — principle, guide, standards,
  and practitioner's notes.
- `Schema/lucid.proto` — the schema for all records.
- `core/` — Rust crate: model, textproto parser, deterministic proto3 wire codec, gate,
  and compiler.
- `cli/` — Rust crate: `lucid` router, installer, and the single `Lucid Updater` skill.
