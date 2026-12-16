# Progress — resume here

Last pushed commit: `11a4353` (security). Working tree at that commit was clean except this
progress file and `plan/tools/convert/backfill/` (helper scripts, added now).

## Corpus state: 19 of 34 domains converted

Done: `cli`, `rust`, `statistics`, `learning`, `networking`, `media`, `graphics`,
`machine-learning`, `data-engineering`, `open-source`, `ios`, `programming`, `web`, `backend`,
`ui`, `database`, `security`, `architecture`, `devops`, `code-review`.

Wave 0 (`backend`, `ui`) and Wave 1 are complete. Wave 2 is 5 of 11 done.

Remaining, in order:
1. **Wave 2 (6 left)**: `qa-testing`, `ai-engineering`,
   `analytics`, `seo`, `ux`, `android`.
2. **Wave 3 (8)**: `copywriting`, `marketing`, `paid-ads`, `product-management`,
   `technical-documentation`, `technical-research`, `reverse-engineering`, `language`.
3. **Pilot eval** (`eval/`): 20 tasks per pilot domain (`cli`, `rust`), rubric from each guide's
   `verify` list + laws kept/broken with reason; arms old skill vs new vs no skill; metrics pass
   rate, unstated violations, tool calls, tokens, locator-backed claims.
4. **v4.0.0 release**: five target binaries + `SHA256SUMS`, release on `comicsplug-cmd/lucid-skills`,
   CI release-audit to blocking, `install.sh` / `install.ps1`, refresh installed copy.

## Current task: `qa-testing`

- `plan/tools/convert/backfill/cfg_architecture.py` is written (evidence sources for all 12
  components, ~60 laws, 26 new).
- NOT yet run: `python3 plan/tools/convert/backfill/evidence.py architecture` (auto-fetches with
  2s spacing + retries and writes notes into `/tmp/lucid-v3/skills/architecture`).
- Then `python3 plan/tools/convert/backfill/vendor.py architecture` to copy notes into
  `plan/tools/convert/evidence/architecture/`.
- Then author `plan/tools/convert/content/architecture.py` (META, BREAKS for every law,
  NEW_LAWS for the 26 new laws, _SRC map, 12 guides with stdlib Python snippets).
- Build/gate/finish exactly like the last domains (see "Per-domain checklist" below).

## Per-domain checklist (do every step, then push)

```sh
# v3 source corpus (needed once per machine):
git clone --depth 1 https://github.com/comicsplug-cmd/lucid-skills /tmp/lucid-v3

# 1. See what exists: laws, why/do, which have sources, which are [NEW].
python3 plan/tools/convert/lucid_extract.py <domain> --summary

# 2. Backfill evidence (2s between requests, retries with backoff; auto-verifies quotes).
python3 plan/tools/convert/backfill/evidence.py <domain>
python3 plan/tools/convert/backfill/vendor.py <domain>

# 3. Author plan/tools/convert/content/<domain>.py, then build + gates + snippets.
python3 plan/tools/convert/lucid_build.py <domain> plan/tools/convert/content/<domain>.py
python3 plan/format/gate.py --store corpus --domain <domain>
cargo run --release -- gate corpus --domain <domain>
cargo run --release -- compile corpus --out out
# execute every python block in corpus/<domain>/guides.jsonl (stdlib only)

# 4. Reproducibility: wipe notes, rebuild, expect no diff.
git -C /tmp/lucid-v3 clean -fdx skills/<domain>
python3 plan/tools/convert/lucid_build.py <domain> plan/tools/convert/content/<domain>.py

# 5. Add 3-4 probes to plan/tools/route_probes.py and run the battery.
python3 plan/tools/route_probes.py

# 6. Update docs (README, plan/STATUS.md, plan/TASKS.md, plan/tools/convert/README.md,
#    cli/src/route.rs calibration comment, plan/DELIVERY.md §10), run tests, commit, push.
cargo test --release --locked
cargo clippy --all-targets --locked -- -D warnings
./target/release/lucid gate corpus
./target/release/lucid compile corpus --check
git add -A && git commit -m "Add <domain> domain: N of 34 domains" && git push origin main
```

## Parallel work on this repo

Another session pushes domains to the same `main` (seen 2026-12-16: `architecture`,
`devops`, `code-review`). Before pushing, `git fetch && git log HEAD..origin/main` and
rebase; keep the other session's corpus for any domain it owns unless yours is strictly
more complete and gate-green, and say so in the commit message.

Two traps seen during that rebase:
- `out/` must be regenerated with `rm -rf out && cargo run --release -- compile corpus --out out`
  when a domain is replaced; stale files left in `out/` make
  `compile_output_is_byte_identical_to_checked_in_payloads` fail.
- The rebase can leave a duplicated `plan/tools/convert/evidence/<domain>/Knowledge/` tree if
  notes were copied with `cp -r src/*/Knowledge dest/`; keep only the component-relative dirs.

## Environment notes

- The v3 source corpus at `/tmp/lucid-v3` is a shallow clone and can vanish; re-create it with
  the clone command above before any build. The builder reads law/why/do text from it, so a
  missing tree fails the gate with "law missing or empty".
- Backfilled notes live in the repo at `plan/tools/convert/evidence/<domain>/` and are
  auto-synced into the v3 tree by `lucid_extract.py`, so a re-clone does not lose them.
- `/tmp/lucid-v3-old-backfill` holds the previous tree before the re-clone; safe to delete.

## Hard-won rules (don't rediscover)

- Quotes are extracted verbatim from the live page and verified by a normalized substring check;
  the extractor also falls back to a window around the keyword so nav text never leaks in.
- HTTP fetches are spaced 2s apart with retry/backoff on 429/403/5xx (see `backfill/evidence.py`).
- Synonym `from` terms must be single unambiguous tokens: hyphenated forms (`query-plan`,
  `empty-state`) tokenize into generic words (`plan`, `state`) and pull off-domain queries into
  a domain. `exit` must stay in the exitcode group (cli tests depend on it).
- Token budgets: SKILL body ≤700, law line ≤140, guide payload ≤1600, source line ≤120.
  Long v3 why/do text gets shortened in a `_TRIMS` dict appended to the content file.
- Duplicate law names across components are overridden per component with `"<Component>/<Law>"`
  keys (unqualified key supplies defaults).
- Builder enforces: every law has a BREAKS clause, resolves to a locator-quoted note and is
  cited by ≥1 guide; every component has ≥1 guide; sources resolve; all budgets fail closed.
- Python guide snippets must be stdlib-only and are executed before committing.
- Docs totals live in `plan/STATUS.md` (components/laws/guides/sources) — keep them in sync with
  the build output line.

## Open non-domain work

- `eval/` does not exist yet (pilot exit condition).
- Release work: tag v4.0.0, build target binaries + SHA256SUMS, publish release, bootstrap
  scripts, flip `.forgejo/workflows/ci.yml` release-audit to blocking, `lucid install` refresh.
