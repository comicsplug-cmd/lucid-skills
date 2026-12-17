# Lucid v4 — law-governed craft guides

Lucid is a corpus of engineering craft knowledge organised as **domain → component → laws
(principles) + guides (procedures) + sources (evidence)**, plus one pure-Rust binary `lucid`
that embeds the corpus, routes a task to the right laws and guides with in-memory BM25, and
installs itself as a single harness skill.

- **Laws** are the named criteria a practitioner thinks with (`Proximity`, `Cache Key`,
  `Backpressure`, `Zero Is Success`). They apply by default; breaking one on purpose is a design
  decision that must be stated with a reason from the case.
- **Guides** are MWG-style procedures for one job: `WHEN / DO / CODE / PITFALLS / VERIFY / SRC`,
  each citing the laws it applies and a verbatim locator quote for every normative claim.
- **Sources** are deduplicated works with `[quote, locator]` pairs.

## Layout

```
plan/            design docs — PLAN.md (content model), PRINCIPLES.md (law map, 34 domains),
                 FORMAT.md (store + payload format), DELIVERY.md (binary, routing, install),
                 AUDIT.md, TAXONOMY.md, STATUS.md, TASKS.md; plan/format/*.py reference gate
corpus/<domain>/ authoring JSONL store: meta.json, components/laws/guides/sources.jsonl
corpus/synonyms.jsonl   router synonym table (user words -> canonical terms)
core/src/domains/ safe Rust domain modules (compiled source of truth for embedded corpus)
out/<domain>/    compiled payloads (SKILL.md, laws/*.txt, guides/**, sources/*.txt) — generated
core/            crate `lucid-core`: store, payload compiler, gate v2, corpus packer
cli/             crate `lucid`: embedded corpus, BM25 router, installer, self-update
```

Pilot domains in the store: `cli` and `rust` (7 components / 22 laws each, 7 + 9 guides);
converted Wave 1 adds 11 domains, Wave 0 adds `backend` and `ui`, Wave 2 adds 7 more (22 of 34 in the store).

## Quick start

```sh
cargo build --release                 # build.rs gates the corpus and embeds it (fail-closed)
./target/release/lucid --version      # lucid 4.0.0 (corpus <hash>)

lucid brief "my cli hangs waiting for confirmation in CI"
# -> domain: cli | component: Arguments | match: ...
#    LAWS cli/Arguments ... (law / why / do / break lines)
#    GUIDES ... NEXT: lucid guide show cli/arguments/never-prompt-in-scripts
lucid guide show cli/arguments/never-prompt-in-scripts
lucid brief "make the settings form less of a wall"   # exit 3: no guide matches
```

Commands: `brief`, `route`, `guide search|show`, `laws`, `law`, `domain`, `src`, `list`,
`doctor`, `install`, `uninstall`, `update`, plus dev commands `compile`, `gate`, `next`,
`release-audit`, `export`. Every command accepts `--json` (`{ok, command, data}` envelope).
Exit codes: `0` ok, `1` error, `3` no guide match, `4` no harness detected.

## Install

```sh
lucid install --dry-run      # show the harness scan and what would change
lucid install                # write <skills-root>/lucid/SKILL.md into every detected harness
```

One harness-visible skill (`lucid`) replaces the 35 per-domain skills. Install scans for
harnesses (`workbuddy`, `claude`, `codex`, `cursor`, `gemini` in `cli/harnesses.json`), never
creates a config dir for a harness it did not detect, and migrates legacy owned folders
(frontmatter `lucid: domain` / `lucid: router` / `lucid: updater`) plus the old index and
retrieval tables. Foreign skills are never touched.

## Development

```sh
cargo test                            # unit + integration (parity, budgets, install, update mock)
cargo clippy --all-targets -- -D warnings
./target/release/lucid gate corpus            # fail-closed store validation (same rules as gate.py)
./target/release/lucid compile corpus --check # payload budgets (cl100k_base)
./target/release/lucid compile corpus --out out
./target/release/lucid next corpus            # thinnest guide coverage -> updater queue
```

The reference Python gate/compiler remain in `plan/format/` (`gate.py`, `compile.py`); the Rust
gate and compiler reproduce their output byte for byte (asserted by tests).

CI (`.forgejo/workflows/ci.yml`): fmt, clippy `-D warnings`, tests, release build, dependency
purity (`cargo tree`, no `*-sys` crates), `lucid gate corpus`, `lucid compile corpus --check`,
and a diff of compiled payloads against `out/`.

## Status

See `plan/STATUS.md` and `plan/TASKS.md`. Open: pilot eval (`eval/`), Waves 2–3 evidence backfill, publishing
v4.0.0 release binaries + `SHA256SUMS` and bootstrap scripts.
