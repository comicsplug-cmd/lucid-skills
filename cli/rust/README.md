# lucid (Rust port, alternative implementation)

A Rust implementation of the `lucid` CLI, built to the same contract as the
Python `cli/lucid`: same commands, same JSON envelope and exit codes, same
sqlite FTS5 schema, same TSV exports. It is **not** the shipped CLI — the
installer installs the Python script. This port exists because the Python/Rust
race was run and recorded here.

## Build

```bash
cargo build --release
./target/release/lucid --root ~/.workbuddy-ai/skills validate
```

Dependencies: `rusqlite` (bundled SQLite, so FTS5 works without a system
library) and `serde_json`. First build compiles the vendored SQLite C
amalgamation and takes minutes; the resulting binary is ~4.6 MB.

## Race outcome (2026-12-10, Windows, this corpus)

Parity fixtures passed on both: `validate` counts/problems/warnings identical,
`index` meta identical (23 domains, 1,976 docs, 261 triggers, 227 sources),
`export` row counts identical (995 principles incl. 23 cores), search/symptoms
totals and top hits match.

Median wall-clock over 5 runs:

| Command | Python | Rust |
|---|---|---|
| `validate --json` | ~8.9 s | ~3.1 s |
| `domains --json` | ~2.1 s | ~1.4 s |
| `show ui/spacing` | ~0.63 s | ~0.09 s |
| `search` (index scan fallback) | ~4.0 s | ~1.0 s |

Rust is faster everywhere; most of the remaining time on both is walking and
parsing 2,010 markdown files. Python is cleaner for this system: one
1,536-line file, zero dependencies (stdlib `sqlite3`/`csv`), inspectable
before install, and it keeps the existing one-line installer working
unchanged. Shipping the binary instead would need a per-platform release
pipeline (and breaks the `curl | python` bootstrap), which the corpus side
does not justify yet.

Known divergences from the Python CLI: `route` scoring is a simpler scan
(top hit matches; scores differ), and search reranking is a simplified
best-sentence IDF rather than the Python weighted rerank. `doctor` reports
`runtime: "rust"` instead of a Python version.

To revisit: cut GitHub release binaries (linux/macos/windows) with checksums,
teach `install.py` to fetch the platform binary, then re-run this comparison.
