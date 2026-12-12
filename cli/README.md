# lucid (Rust)

Query and validate the Lucid domain skills. This CLI is also the router: it
ranks domains for a request and tracks the working top three per session.

The CLI is Rust-only. Build it with Cargo, or let `install.py` download the
release binary for your platform:

```bash
cargo build --release --manifest-path cli/Cargo.toml
cp cli/target/release/lucid ~/.local/bin/
```

On Windows the binary is `lucid.exe`; no shim or interpreter is needed.
Dependencies: `rusqlite` (bundled SQLite, so FTS5 works without a system
library) and `serde_json`. First build compiles the vendored SQLite and
takes a few minutes.

## Commands

| Command | Purpose |
|---|---|
| `lucid domains` | every domain with component, principle and knowledge counts, plus each domain's core-principle tag |
| `lucid components ui` | the components inside one domain |
| `lucid show ui` | one domain: its tagged core principle, then its components |
| `lucid show ui/spacing` | one component in full: principles, knowledge, bend |
| `lucid search "contrast ratio"` | search principles, components and knowledge (sqlite FTS if indexed, else a scan) |
| `lucid symptoms "it charged my customer twice"` | match a request phrased as a symptom to components by their trigger sentences |
| `lucid retrieve ui/layout#how-to` | one section of one component, as markdown |
| `lucid route "the spacing feels cramped" --session work-1` | rank domains for a request; with `--session`, diff against the session's top three and persist the new working set |
| `lucid brief "<task>" --session <id>` | one-shot: route plus top domains' core principles, matched component principles, bend, and knowledge titles |
| `lucid update [--check] [--force]` | self-update from the latest GitHub release: skills, retrieval, index (prebuilt DB when its fingerprint matches, else rebuilt), and the binary itself; refuses downgrades |
| `lucid index` | build the sqlite FTS5 index (`~/.workbuddy-ai/index/lucid.db`) from the corpus and `retrieval/` triggers |
| `lucid export [--out DIR]` | write the TSV tables: components, principles (with `priority`), knowledge, sources, edges, triggers |
| `lucid validate` | structural checks on the installed set; exit 2 on failure |
| `lucid doctor` | environment, counts, gaps, index state, and drift against the vault |

Global flags: `--json`, `--root <path>`, `--db <path>`. Root defaults to
`~/.workbuddy-ai/skills`, then `LUCID_ROOT`. The markdown corpus is the
source; the sqlite index and TSV tables are derived from it and from the
curated tables in `retrieval/` (symptom triggers, companions). Nothing
derived is committed.

## JSON policy

Every command takes `--json` and prints one object:

```json
{"ok": true, "command": "show", "data": { ... }}
```

Errors keep the same envelope and exit 1:

```json
{"ok": false, "error": {"code": "unknown_domain", "message": "no domain named 'uix'"}}
```

`validate` exits 2 when it finds problems, 0 otherwise. Warnings do not
change the exit code. `data.counts` is stable across commands;
`data.problems` and `data.warnings` are lists of strings.

## What validate enforces

- no router skill is required (a leftover `classifier/` from an older install
  is a deprecation warning, not a failure)
- `name` matches the folder, `agent_created: true`, description present
- descriptions are unique
- every relative link resolves and stays inside its own skill folder
- every component has a note
- every domain has exactly one core principle (`Default.md`) whose
  `priority:` tag matches its tier (`must-follow`, `consult`, or
  `inspiration`); component principles carry no `priority:` tag

Warnings, not failures: components without principles or without standards.
Those are known gaps in the corpus, not packaging defects.

## Routing

`lucid route` ranks domains by scoring the request against domain ids,
component names, descriptions and principle statements, and returns the
three most relevant with the component and core-principle tag to load.
It is the runtime router — the `lucid-cli` skill (`lucid: router`) summons it and is not a domain. With `--session <id>`
it persists the working top three (plus a trail of rank changes) in a
state file next to the index and reports `promoted`, `demoted` and
`primary_changed` against the previous call, so when the scope of the
work changes the model re-routes through the CLI and loads the promoted
domain instead of finishing in the wrong frame. Each domain's "How to
use" section carries the same instruction.

## Why Rust (race record)

The Python CLI (1,536 lines, stdlib only) and this Rust port were built to
the same contract and compared on this corpus (2026-12-10, Windows):
identical `validate` counts/problems, identical `index` meta
(23 domains, 1,976 docs, 261 triggers, 227 sources), identical `export`
row counts, matching search/symptoms totals and top hits. Median
wall-clock: validate ~8.9s Python vs ~3.1s Rust; show ~0.63s vs ~0.09s;
scan search ~4.0s vs ~1.0s. Rust won on speed everywhere and is the only
CLI shipped from now on; the Python implementation was removed when this
port landed. Known simplification vs the Python reranker: `route` scores
differ (top hit matches) and search reranking is a best-sentence IDF
without the Python hint-weighting stage.
