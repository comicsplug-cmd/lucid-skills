# Task list

Checked = done and pushed to Codeberg (`main`). Unchecked = still open.
Detail: `plan/STATUS.md`. Historical log: `plan/PLAN.md`, `plan/DELIVERY.md`, `plan/AUDIT.md`.

## Done — pushed in `f254580` and `a15f8db`

- [x] Approve content model and plan docs — laws per component, MWG-style guides, P1–P7 / G1–G8; law map for all domains; audit; worked examples.
- [x] Implement storage format and compiler — `FORMAT.md`, JSONL store, `plan/format/compile.py`; token budgets enforced (`check_budgets`).
- [x] Write delivery design — `DELIVERY.md`: pure safe Rust binary, embedded corpus, in-memory BM25, one umbrella skill, harness scan, install/update. Design accepted; binary not built.
- [x] Build `rust` pilot corpus — 7 components · 22 laws · 9 guides · 12 sources; every component and law covered.
- [x] Build `cli` pilot corpus — 7 components · 22 laws · 7 guides · 4 sources; every component and law covered.
- [x] Implement and pass gate v2 — `plan/format/gate.py`, fail-closed; PASS on both domains, 0 errors / 0 warnings; negative test confirmed.
- [x] Verify new guide code artifacts — all 8 new snippets compile with `rustc --edition 2021 -D warnings`; CLI snippets exercised for exit codes, dry-run, subcommand help.
- [x] Push completed work to Codeberg — `main` at `a15f8db`, remote HEAD matches local.

Gate snapshot:

```
cli   PASS   SKILL body 374/450 · max law 136/140 · max guide 959/1600
rust  PASS   SKILL body 412/450 · max law 139/140 · max guide 788/1600
```

## Open

- [ ] Record pilot eval — `eval/` with 20 tasks per pilot domain; rubric from guide Verify lists + laws kept/broken with reason; arms old skill vs new vs no skill; metrics pass rate, unstated violations, tool calls, tokens, locator-backed claims. Last pilot exit condition.
- [ ] Convert remaining Wave 1 domains — `web`, `programming`, `data-engineering`, `ios`, `graphics`, `machine-learning`, `media`, `networking`, `open-source`, `learning`, `statistics`; 6–10 guides each, gate green.
- [ ] Run Waves 2–3 evidence backfill and conversion — 15 C + 4 D domains, order per `plan/AUDIT.md` phase 3.
- [ ] Build Rust `lucid` binary and CI — `build.rs` embed, gate/compile/next, BM25 router, install with harness scan, update; CI gate + compile check + clippy `-D warnings` + cargo tree purity + release audit.
- [ ] Complete distribution track — README at repo root, release binaries + `SHA256SUMS`, bootstrap scripts, installed-copy refresh.
