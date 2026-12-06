# Reference Index — Testing/QA

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Flake | `references/flake/` | 1 | 800 |
| Strategy | `references/strategy/` | 1 | 850 |

Total: **~1650 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/flake/flake-and-ci.md` | Flake taxonomy and quarantine, suite speed, CI gate design, coverage and mutation | A test is unstable, slow, or gating | 800 |
| `references/strategy/strategy-and-levels.md` | Risk mapping, level selection, the pyramid's real shape, test data, contract and performance tests | Planning what to test | 850 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
