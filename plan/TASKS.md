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

## Done — delivery track (Rust binary, this pass)

- [x] Build Rust `lucid` workspace — `core/` (`lucid-core`: store, payload compiler, gate v2, corpus packer, cl100k_base budgets via `tiktoken-rs`) + `cli/` (`lucid`: `build.rs` gate-and-embed, `#![forbid(unsafe_code)]`). `lucid gate corpus` / `lucid compile corpus --out` are byte-identical to `plan/format/gate.py` / `compile.py` (asserted by tests).
- [x] Implement the CLI surface — `brief`, `route`, `guide search|show`, `laws`, `law`, `domain`, `src`, `list`, `doctor`, `install`, `uninstall`, `update`, dev: `compile`, `gate`, `next`, `release-audit`, `export`; `--json` envelope everywhere; exit codes 0/1/3/4.
- [x] Implement BM25 router — tokenizer + stopwords + light plural strip, field weights (when ×3, title ×2, desc ×2, principles ×1.5, domain desc ×1), `corpus/synonyms.jsonl` expansion, domain/component aggregation, τ = 5.0 (LUCID_TAU override), `--session` state with TTL 24h and promoted/demoted/primary_changed.
- [x] Implement install/update — harness scan (`cli/harnesses.json`), umbrella skill template, legacy folder/index/retrieval migration (ownership = frontmatter marker, foreign skills untouched), `--dry-run`, exit 4 when nothing detected, `uninstall` router-only; `update [--check] [--version] [--force]` with sha256 verification + atomic swap; `release-audit` (6 checks).
- [x] Write umbrella + updater templates — `cli/templates/lucid/SKILL.md`, `cli/templates/lucid-updater/SKILL.md` (updater loop calls `lucid next` / `lucid gate` / `lucid compile`).
- [x] Add CI workflow — `.forgejo/workflows/ci.yml`: fmt, clippy `-D warnings`, tests, release build, `cargo tree` purity (no `*-sys` crates), `lucid gate corpus`, `lucid compile corpus --check`, compiled payloads diff vs `out/`, release audit (non-blocking pre-release).
- [x] Add README at repo root and `.gitattributes` (LF in repo).

Gate snapshot (Python and Rust agree):

```
cli   PASS   SKILL body 374/450 · max law 136/140 · max guide 959/1600
rust  PASS   SKILL body 412/450 · max law 139/140 · max guide 788/1600
```

## Open

- [ ] Record pilot eval — `eval/` with 20 tasks per pilot domain; rubric from guide Verify lists + laws kept/broken with reason; arms old skill vs new vs no skill; metrics pass rate, unstated violations, tool calls, tokens, locator-backed claims. Last pilot exit condition.
- [ ] Convert remaining Wave 1 domains — `web`, `programming`, `data-engineering`, `ios`, `graphics`, `machine-learning`, `media`, `networking`, `open-source`, `learning`, `statistics`; 6–10 guides each, gate green.
- [ ] Run Waves 2–3 evidence backfill and conversion — 15 C + 4 D domains, order per `plan/AUDIT.md` phase 3.
- [ ] Publish v4.0.0 release — build the five target binaries + `SHA256SUMS`, attach to a release on `comicsplug-cmd/lucid-skills`, flip the CI release-audit step to blocking; write `install.sh` / `install.ps1` bootstrap scripts (fetch + verify + exec only); refresh the installed copy (`lucid install`).
- [ ] Recalibrate the router per wave — re-run the probe set, update τ and `corpus/synonyms.jsonl` when new domains land.
