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

## Done — Wave 1 conversion (this pass, converted from the v3 corpus via `plan/tools/convert/`)

- [x] `statistics` — 7 components · 23 laws · 7 guides · 14 sources (body 411 tok)
- [x] `learning` — 7 · 21 · 7 · 6 (417 tok; two new map laws authored: Specific First, Examples Show Essentials)
- [x] `networking` — 7 · 22 · 7 · 8 (406 tok; Robustness Principle authored)
- [x] `media` — 7 · 22 · 7 · 7 (394 tok; Format Choice, Live Per-Frame Control, Bins Make Elements authored)
- [x] `graphics` — 7 · 24 · 7 · 8 (432 tok; ten map laws authored from the cited notes)
- [x] `machine-learning` — 7 · 23 · 7 · 10 (431 tok)
- [x] `data-engineering` — 8 · 24 · 8 · 11 (479 tok; Bounded Backfill authored; SKILL body budget raised 450 → 700 across compile.rs / gate.rs / compile.py / gate.py / tests / docs)
- [x] `open-source` — 7 · 23 · 7 · 11 (422 tok)
- [x] Converter committed — `plan/tools/convert/` (`lucid_extract.py`, `lucid_build.py`, `content/<domain>.py`, README)
- [x] Gate + compile green on all 10 domains; Python snippets executed for every guide; tests updated to be corpus-growth tolerant

## Open
- [ ] Record pilot eval — `eval/` with 20 tasks per pilot domain; rubric from guide Verify lists + laws kept/broken with reason; arms old skill vs new vs no skill; metrics pass rate, unstated violations, tool calls, tokens, locator-backed claims. Last pilot exit condition.
- [x] Convert Wave 1 grade-A domains — `ios` (7 · 23 · 7 · 11) and `programming` (10 · 39 · 10 · 19), via `plan/tools/convert/`; gate + compile green, Python snippets run.
- [x] Convert `web` (Wave 1, grade C) — evidence backfilled (61 locator-quoted notes vendored in `plan/tools/convert/evidence/web/`, verified against live sources), then converted: 17 components · 69 laws · 17 guides · 60 sources; both gates green.
- [x] Convert Wave 0 `backend` (grade C) — 46 evidence notes backfilled + 7 authored map laws; 14 components · 58 laws · 14 guides · 48 sources; both gates green, 14 Python snippets executed; router probes extended (53 in-domain, τ = 9.0 still mid-gap).
- [x] Convert Wave 0 `ui` (grade B) — 48 evidence notes backfilled + 11 authored map laws (Layout split, Responsive Layout); 13 components · 72 laws · 13 guides · 62 sources; both gates green, Python snippets executed; builder now supports component-qualified overrides for duplicate law names.
- [x] Convert Wave 2 `database` — 38 evidence notes + 12 authored map laws; 13 components · 64 laws · 13 guides · 38 sources; both gates green, 13 Python snippets executed; router probes extended (61 in-domain); hyphenated synonym terms cleaned (generic-token misfires).
- [x] Convert Wave 2 `security` — 32 evidence notes + 25 authored map laws; 12 components · 55 laws · 12 guides · 34 sources; both gates green, 12 Python snippets executed; router probes extended (65 in-domain).
- [x] Convert Wave 2 `architecture` — 38 evidence notes + 21 authored map laws; 11 components · 58 laws · 11 guides · 38 sources; both gates green, Python snippets executed; router probes extended.
- [x] Convert Wave 2 `devops` — 9 components · 39 laws · 9 guides · 13 sources; both gates green, Python snippets executed.
- [x] Convert Wave 2 `code-review` — 7 components · 23 laws · 7 guides · 6 sources; both gates green, Python snippets executed.
- [x] Convert Wave 2 `qa-testing` — 38 evidence notes + 19 authored map laws; 11 components · 34 laws · 11 guides · 16 sources; both gates green, 11 Python snippets executed; router probes extended.
- [x] Convert Wave 2 `ai-engineering` — 46 curated locator evidence notes (every quote verified verbatim against fetched pages) + 57 authored laws; 14 components · 58 laws · 14 guides · 40 sources; both gates green, 14 Python snippets executed; router probes extended (80 in-domain, τ 9.0 still mid-gap).
- [ ] Convert Wave 2 remaining (4) — `analytics`, `seo`, `ux`, `android` (evidence backfill first).
- [ ] Convert Wave 3 domains (8) — `copywriting`, `marketing`, `paid-ads`, `product-management`, `technical-documentation`, `technical-research`, `reverse-engineering`, `language` (evidence backfill first).
- [x] Recalibrate the router for 10+ domains — τ 5.0 → 9.0; 11 new synonym groups; probe battery `plan/tools/route_probes.py` (80 in-domain + 6 off-domain) green with separation (7.9, 9.2].
- [ ] Publish v4.0.0 release — build the five target binaries + `SHA256SUMS`, attach to a release on `comicsplug-cmd/lucid-skills`, flip the CI release-audit step to blocking; write `install.sh` / `install.ps1` bootstrap scripts; refresh the installed copy (`lucid install`).
