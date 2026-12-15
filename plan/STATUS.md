# STATUS: pilot `rust` + `cli`

Where the plan stands. Update this file whenever a wave or gate state changes.

## Done

| Piece | Where | State |
|---|---|---|
| Content model (laws per component, MWG-style guides, deduped sources) | `plan/PLAN.md`, `plan/PRINCIPLES.md` | approved |
| Storage + payload format | `plan/FORMAT.md`, `plan/format/compile.py` | implemented, budgets enforced |
| Delivery design (pure safe Rust binary, embedded corpus, BM25, harness scan) | `plan/DELIVERY.md` | implemented |
| Reference gate v2 (fail-closed store validation) | `plan/format/gate.py` | green on both pilot domains |
| Pilot store `rust` | `corpus/rust/` | 7 components · 22 laws · 9 guides · 12 sources |
| Pilot store `cli` | `corpus/cli/` | 7 components · 22 laws · 7 guides · 4 sources |
| Rust crate `lucid-core` (store, compiler, gate v2, corpus packer) | `core/` | gate + compile byte-identical to Python; 7 unit tests |
| Rust binary `lucid` (embedded corpus, BM25 router, install, update, dev cmds) | `cli/` | 23 integration tests; clippy `-D warnings` clean; release binary 4.7 MB (Windows x64) |
| Router synonym table | `corpus/synonyms.jsonl` | data-only; τ = 5.0 calibrated on the pilot (in-domain 5.1–25.6, off-domain ≤ 4.4) |
| Umbrella skill + dev-only updater templates | `cli/templates/` | written by `lucid install` / `--with-updater` |
| CI workflow | `.forgejo/workflows/ci.yml` | fmt · clippy · tests · release build · purity · gate · compile check · out/ diff · release audit (non-blocking pre-release) |
| README | `README.md` | repo root |

Pilot coverage: every component has ≥ 1 guide, every law is served by ≥ 1 existing guide,
law ↔ guide references agree in both directions, every law is sourced with a locator quote.

Budgets (cl100k_base, `gate.py` and `lucid gate`):

| Domain | SKILL body (≤ 700) | max law line (≤ 140) | max guide (≤ 1,600) |
|---|---|---|---|
| `cli` | 374 | 136 | 959 |
| `rust` | 412 | 139 | 788 |

SKILL body budget raised 450 → 700 when the 8-component `data-engineering` domain measured 479 tok; the
7-component pilots are unchanged (374 / 412). Compiled payloads in `out/<domain>/` are regenerated from the
store, never hand-edited.

```bash
python3 plan/format/gate.py --store corpus
python3 plan/format/compile.py --store corpus/rust --out out/rust
python3 plan/format/compile.py --store corpus/cli  --out out/cli

# the same checks through the Rust binary
cargo test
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
   `rust` and `cli` are the two domains the eval runs on. The new arm can now be driven by
   `lucid brief` / `lucid guide show` (exit 3 = no guide).
2. **Wave 1 — remaining 11 domains** (`web`, `programming`, `data-engineering`, `ios`,
   `graphics`, `machine-learning`, `media`, `networking`, `open-source`, `learning`,
   `statistics`): all are grade A (100% sourced) in `plan/AUDIT.md` — mechanical rewrite of the
   existing 285-law corpus into `corpus/<domain>/` (22 of those laws are already in `rust` +
   `cli`), plus 6–10 guides per domain. Exit: gate green, ≥ 1 guide per component.
3. **Waves 2–3** (`plan/AUDIT.md` phase 3 order): evidence backfill first, then conversion.
4. **Delivery — release publishing**: tag `v4.0.0`, build the five target binaries + `SHA256SUMS`,
   attach to a release on `comicsplug-cmd/lucid-skills`, flip the CI release-audit step to
   blocking, write the `install.sh` / `install.ps1` bootstrap scripts (fetch + verify + exec only),
   refresh the installed copy.
5. **Router recalibration per wave**: τ and `corpus/synonyms.jsonl` are calibrated for the
   two-domain pilot; re-run the probe set (see `plan/DELIVERY.md` §10) when a wave lands.
