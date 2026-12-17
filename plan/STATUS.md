# STATUS: corpus at 22 of 34 domains

Where the plan stands. Update this file whenever a wave or gate state changes.

## Done

| Piece | Where | State |
|---|---|---|
| Content model (laws per component, MWG-style guides, deduped sources) | `plan/PLAN.md`, `plan/PRINCIPLES.md` | approved |
| Storage + payload format | `plan/FORMAT.md`, `plan/format/compile.py` | implemented, budgets enforced (SKILL body ≤ 700 since the 8-component domain) |
| Delivery design (pure safe Rust binary, embedded corpus, BM25, harness scan) | `plan/DELIVERY.md` | implemented |
| Reference gate v2 (fail-closed store validation) | `plan/format/gate.py` | green on all 22 domains (Rust gate; Python gate needs tiktoken for the same budget) |
| Rust crate `lucid-core` (store, compiler, gate v2, corpus packer) | `core/` | gate + compile byte-identical to Python; 7 unit tests |
| Rust binary `lucid` (embedded corpus, BM25 router, install, update, dev cmds) | `cli/` | 23 integration tests; clippy `-D warnings` clean |
| Router synonym table + τ = 9.0 | `corpus/synonyms.jsonl`, `cli/src/route.rs`, `plan/tools/route_probes.py` | recalibrated on 22 domains: 80 in-domain + 6 off-domain probes green, separation (7.9, 9.2] |
| Umbrella skill + updater templates, CI workflow, README | `cli/templates/`, `.forgejo/workflows/ci.yml`, `README.md` | done |
| v3 → v4 converter + content files | `plan/tools/convert/` | 22 domains converted with it; backfilled evidence vendored in `evidence/` and all 22 emitted as safe Rust modules in `core/src/domains/` |

### Corpus (22 domains, gate green)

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
| `ios` | 7 | 23 | 7 | 11 | 407 |
| `programming` | 10 | 39 | 10 | 19 | 549 |
| `web` | 17 | 69 | 17 | 61 | 626 |
| `backend` | 14 | 58 | 14 | 48 | 649 |
| `ui` | 13 | 72 | 13 | 62 | 603 |
| `database` | 13 | 64 | 13 | 38 | 648 |
| `devops` | 9 | 39 | 9 | 13 | 499 |
| `code-review` | 7 | 23 | 7 | 6 | 356 |
| `security` | 12 | 55 | 12 | 34 | 570 |
| `qa-testing` | 11 | 34 | 11 | 16 | 502 |
| `architecture` | 11 | 58 | 11 | 38 | 611 |
| `ai-engineering` | 14 | 58 | 14 | 40 | 597 |

Totals: 209 components · 818 laws · 211 guides · 477 sources. Every domain passes the Rust gate
with 0 errors / 0 warnings; every guide payload ≤ 1,600 tok; every law line ≤ 140 tok.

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
2. **Waves 2–3 (remaining 12 domains)**: Wave 2 has 4 left (`analytics`, `seo`, `ux`, `android`);
   Wave 3 has 8 (`copywriting`, `marketing`, `paid-ads`, `product-management`,
   `technical-documentation`, `technical-research`, `reverse-engineering`, `language`).
   Evidence backfill first (most v3 notes are stubs without locator quotes; `web` and
   `ai-engineering` show the pattern: vendored notes under `plan/tools/convert/evidence/`), then
   conversion. Wave 1 (11 domains), Wave 0 (`backend`, `ui`), and 7 Wave 2 domains are complete.
3. **Delivery — release publishing**: tag `v4.0.0`, build the five target binaries + `SHA256SUMS`,
   attach to a release on `comicsplug-cmd/lucid-skills`, flip the CI release-audit step to
   blocking, write `install.sh` / `install.ps1`, refresh the installed copy.
