# STATUS: pilot `rust` + `cli`

Where the plan stands. Update this file whenever a wave or gate state changes.

## Done

| Piece | Where | State |
|---|---|---|
| Content model (laws per component, MWG-style guides, deduped sources) | `plan/PLAN.md`, `plan/PRINCIPLES.md` | approved |
| Storage + payload format | `plan/FORMAT.md`, `plan/format/compile.py` | implemented, budgets enforced |
| Delivery design (pure safe Rust binary, embedded corpus, BM25, harness scan) | `plan/DELIVERY.md` | design accepted, binary not built |
| Gate v2 (fail-closed store validation) | `plan/format/gate.py` | green on both pilot domains |
| Pilot store `rust` | `corpus/rust/` | 7 components · 22 laws · 9 guides · 12 sources |
| Pilot store `cli` | `corpus/cli/` | 7 components · 22 laws · 7 guides · 4 sources |

Pilot coverage: every component has ≥ 1 guide, every law is served by ≥ 1 existing guide,
law ↔ guide references agree in both directions, every law is sourced with a locator quote.

Budgets (cl100k_base, `gate.py`):

| Domain | SKILL body (≤ 450) | max law line (≤ 140) | max guide (≤ 1,600) |
|---|---|---|---|
| `cli` | 374 | 136 | 959 |
| `rust` | 412 | 139 | 788 |

Compiled payloads in `out/<domain>/` are regenerated from the store, never hand-edited.

```bash
python3 plan/format/gate.py --store corpus
python3 plan/format/compile.py --store corpus/rust --out out/rust
python3 plan/format/compile.py --store corpus/cli  --out out/cli
```

## Unfinished

1. **Pilot eval** (`eval/` does not exist yet) — the last exit condition for the pilot:
   20 tasks per pilot domain, rubric from each guide's `verify` list + laws kept/broken with a
   stated reason; arms = old lucid skill vs new skill vs no skill; metrics = pass rate, unstated
   law violations, guides retrieved / tool calls, tokens, claims backed by locator quotes.
   `rust` and `cli` are the two domains the eval runs on.
2. **Wave 1 — remaining 11 domains** (`web`, `programming`, `data-engineering`, `ios`,
   `graphics`, `machine-learning`, `media`, `networking`, `open-source`, `learning`,
   `statistics`): all are grade A (100% sourced) in `plan/AUDIT.md` — mechanical rewrite of the
   existing 285-law corpus into `corpus/<domain>/` (22 of those laws are already in `rust` +
   `cli`), plus 6–10 guides per domain. Exit: gate green, ≥ 1 guide per component.
3. **Waves 2–3** (`plan/AUDIT.md` phase 3 order): evidence backfill first, then conversion.
4. **Delivery track** (`plan/DELIVERY.md`): the Rust `lucid` crate — `build.rs` embed, `gate`,
   `compile`, `next`, BM25 router (`brief`/`route`/`guide`), `install` with harness scan,
   `update`; CI workflow running `lucid gate corpus` + `lucid compile corpus --check` +
   `cargo clippy -D warnings` + `cargo tree` purity check + `lucid release-audit`;
   `lucid-updater` loop switched to `lucid next` / `lucid gate` / `lucid compile`.
5. **Distribution**: README (missing at repo root), release binaries + `SHA256SUMS`,
   bootstrap scripts, installed-copy refresh.
