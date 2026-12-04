# Research and Citation Standard

**Research method — how to search, triangulate, and assess sources — belongs to
`research-verification`.** This file defines the evidentiary bar that any skill must meet before
stating a technical claim.

## 1. Source hierarchy

| Tier | Source | Use |
|---|---|---|
| 1 | The artifact itself — source code, spec, RFC, official API reference, `--help` output | Authoritative. Cite with file path and line, or URL and section. |
| 2 | Maintainer-authored docs, release notes, migration guides | Authoritative for intent; may lag the code |
| 3 | Standards bodies (W3C, IETF, ISO), vendor security advisories | Authoritative for requirements |
| 4 | Maintainer blog posts, conference talks, tracked issues | Directional; verify against tier 1–2 |
| 5 | Community answers, tutorials, LLM recall | **Hypothesis only.** Never a citation. |

A tier-5 claim that cannot be raised to tier 1–3 is not stated as fact.

## 2. Citation format

Inline, immediately after the claim:

- Web: `[source title](https://url) — accessed YYYY-MM-DD`
- Local: `` `path/to/file.ext:120-134` ``
- Command output: the command in a code block plus the relevant lines

Every reference file in this repository begins with a provenance block: `source`, `url`, `license`,
`last-checked`, `applies-to`.

## 3. Recency

- Version-specific claims name the version.
- A claim older than 12 months about a fast-moving ecosystem is re-verified before use.
- "Latest" is never asserted without a version number and a date.

## 4. Uncertainty

- **UNKNOWN** is a valid, required answer. It is recorded as UNKNOWN with what would resolve it.
- No invented API names, no invented flag names, no invented benchmark numbers.
- Estimated numbers are labeled as estimates with their basis.
- If two authoritative sources conflict, both are reported with the conflict named — not silently
  resolved in favor of the more convenient one.

## 5. Verification before assertion

Before stating that a tool, flag, endpoint, or behavior exists:

1. Prefer executing it (`--help`, a probe request) over recalling it.
2. Otherwise cite tier 1–3.
3. Otherwise say UNKNOWN.

This applies to claims about the platform itself: see `docs/platform-findings.md`, where every
capability is backed by an observation or marked UNKNOWN.
