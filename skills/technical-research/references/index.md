# Reference Index — Research/Verification

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Protocol | `references/protocol/` | 1 | 800 |
| Sources | `references/sources/` | 1 | 750 |

Total: **~1550 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/protocol/verification-protocol.md` | Query decomposition, execute-first verification, contradiction handling, confidence language | Running a verification | 800 |
| `references/sources/source-evaluation.md` | Source tiers, staleness signals, independence, how to read a doc against its source | Judging a source | 750 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
