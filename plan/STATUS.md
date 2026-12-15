# STATUS: corpus at 13 of 34 domains

Where the plan stands. Update this file whenever a wave or gate state changes.

## Done

| Piece | Where | State |
|---|---|---|
| Content model (laws per component, MWG-style guides, deduped sources) | `plan/PLAN.md`, `plan/PRINCIPLES.md` | approved |
| Storage + payload format | `plan/FORMAT.md`, `plan/format/compile.py` | implemented, budgets enforced (SKILL body ≤ 700 since the 8-component domain) |
| Delivery design (pure safe Rust binary, embedded corpus, BM25, harness scan) | `plan/DELIVERY.md` | implemented |
| Reference gate v2 (fail-closed store validation) | `plan/format/gate.py` | green on all 13 domains |
| Rust crate `lucid-core` (store, compiler, gate v2, corpus packer) | `core/` | gate + compile byte-identical to Python; 7 unit tests |
| Rust binary `lucid` (embedded corpus, BM25 router, install, update, dev cmds) | `cli/` | 23 integration tests; clippy `-D warnings` clean |
| Router synonym table + τ = 5.0 | `corpus/synonyms.jsonl`, `cli/src/route.rs` | calibrated on the pilot only — recalibrate after this wave |
| Umbrella skill + updater templates, CI workflow, README | `cli/templates/`, `.forgejo/workflows/ci.yml`, `README.md` | done |
| v3 → v4 converter + content files | `plan/tools/convert/` | 11 Wave 1 domains converted with it; web evidence vendored in `evidence/web/` |

### Corpus (12 domains, gate green)

| Domain | Components | Laws | Guides | Sources | SKILL body tok |
|---|---|---|---|---|---|
| `cli` | 7 | 22 | 7 | 4 | 374 |
| `rust` | 7 | 22 | 9 | 12 | 412 |
| `statistics` | 7 | 23 | 7 | 14 | 411 |
| `learning` | 7 | 21 | 7 | 6 | 417 |
| `networking` | 7 | 22 | 7 | 8 | 406 |
| `media` | 7 | 22 | 7 | 7 | 394 |
| `graphics` | 7 | 24 | 7 | 8 | 432 |
| `machine-learning` | 7 | 23 | 7 | 10 | 431 |
| `data-engineering` | 8 | 24 | 8 | 11 | 479 |
| `open-source` | 7 | 23 | 7 | 11 | 422 |
| `ios` | 7 | 23 | 7 | 11 | 446 |
| `programming` | 10 | 39 | 10 | 19 | 620 |
| `web` | 17 | 69 | 17 | 60 | 681 |

Totals: 105 components · 357 laws · 107 guides · 181 sources. Every domain passes both gates with
0 errors / 0 warnings; every guide payload ≤ 860 tok; every law line ≤ 140 tok.

SKILL body budget raised 450 → 700 when the 8-component `data-engineering` domain measured 479 tok; the
7-component domains are unchanged (374–432). Compiled payloads in `out/<domain>/` are regenerated from the
store, never hand-edited.

```bash
python3 plan/format/gate.py --store corpus
python3 plan/format/compile.py --store corpus/statistics --out out/statistics
cargo run --release -- gate corpus
cargo run --release -- compile corpus --check
cargo run --release -- compile corpus --out out
cargo run --release -- next corpus
```

## Unfinished

1. **Pilot eval** (`eval/` does not exist yet) — the last exit condition for the pilot:
   20 tasks per pilot domain, rubric from each guide's `verify` list + laws kept/broken with a
   stated reason; arms = old lucid skill vs new skill vs no skill; metrics = pass rate, unstated
   law violations, guides retrieved / tool calls, tokens, claims backed by locator quotes.
2. **Wave 0 pilots (`ui`, `backend`)** and **Waves 2–3 (19 domains)**: grade B/C/D in
   `plan/AUDIT.md` — evidence backfill first (most v3 notes are stubs without locator quotes;
   `web` shows the pattern: vendored notes under `plan/tools/convert/evidence/`), then
   conversion. Order per `plan/AUDIT.md` phase 3. Wave 1 is complete (11 domains).
3. **Delivery — release publishing**: tag `v4.0.0`, build the five target binaries + `SHA256SUMS`,
   attach to a release on `comicsplug-cmd/lucid-skills`, flip the CI release-audit step to
   blocking, write `install.sh` / `install.ps1`, refresh the installed copy.
4. **Router recalibration**: τ = 5.0 and `corpus/synonyms.jsonl` are calibrated for the
   two-domain pilot; with 10 domains in the corpus re-run the probe set (`plan/DELIVERY.md` §10)
   and adjust. The `brief` tests still pass, but `OTHER:` now lists data-engineering and
   machine-learning above rust for the CLI probe.
