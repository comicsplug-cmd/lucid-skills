# v3 → v4 domain converter

Mechanical conversion of a domain from the v3 corpus (`github.com/comicsplug-cmd/lucid-skills`,
35 domains with locator-quoted knowledge notes) into a v4 JSONL store under `corpus/<domain>/`.

## Prerequisites

- Clone the v3 corpus to `$TEMP/lucid-v3` (Windows) or `/tmp/lucid-v3`:

  ```sh
  git clone --depth 1 https://github.com/comicsplug-cmd/lucid-skills /tmp/lucid-v3
  ```

- `tiktoken` installed for the pre-flight budget report (same as `plan/format/compile.py`).

## Usage

```sh
# 1. Inspect what the v3 corpus holds for a domain: laws, why/do text, locator notes.
python plan/tools/convert/lucid_extract.py statistics --summary

# 2. Author the content file (see below), then build the store.
python plan/tools/convert/lucid_build.py statistics plan/tools/convert/content/statistics.py

# 3. Gate, compile, and run the code snippets.
python plan/format/gate.py --store corpus --domain statistics
cargo run --release -- gate corpus --domain statistics
cargo run --release -- compile corpus --out out
```

`lucid_build.py` reads the law map (`plan/PRINCIPLES.md`) for component and law names, pulls
`law` / `why` / `do` text and the locator-quoted source notes from the v3 domain, applies the
content file, writes `meta.json`, `components.jsonl`, `laws.jsonl`, `guides.jsonl`,
`sources.jsonl`, and prints the token-budget report before you run the gate.

## Content file shape

```python
META = {"description": "..."}           # must contain MANDATORY, Trigger immediately for:, DO NOT trigger for:
OVERRIDES = {                           # optional; required for map laws that do not exist in v3
    "Law Name": {"law": ..., "why": ..., "do": ..., "break": ..., "src": ["note-id"]},
}
BREAKS = {"Law Name": "Breaking it, on purpose clause ..."}   # every law in the map
GUIDES = [                              # one per component minimum (gate: every component >= 1 guide)
    {"id": "<component-slug>/<slug>", "component": "...", "title": "...", "description": "...",
     "when": [...], "do": [...], "code": [("python", "...")], "pitfalls": [...],
     "verify": [...], "sources": ["note-id", ...]},
]
```

Rules the builder enforces: every law has a `BREAKS` (or override) clause, resolves to a
locator-quoted note, and is cited by at least one guide; every guide's principles are laws of
the domain; law ↔ guide backlinks are computed both ways.

Duplicate law names across components (`Proximity`, `Rank`, `Scale`, `Elevation` in `ui`) can be
overridden per component with the key `"<Component>/<Law Name>"`; the unqualified key supplies
defaults and the qualified key wins per field.

## Conventions used on the converted domains

- Sources are the v3 notes with `## Locator` quotes; ids are the note file stems.
- Python snippets use the standard library only so they run in any Python 3.11+ environment
  (no pandas / numpy / scipy).
- `code` snippets are executed before committing: run each `python` block and confirm output.
- Guide `updated` is `2026-12-15`; `meta.updated` is `2026-12-15`.

## Converted so far (22 of 34)

`cli`, `rust`, `statistics`, `learning`, `networking`, `media`, `graphics`,
`machine-learning`, `data-engineering`, `open-source`, `ios`, `programming`, `web`, `backend`,
`ui`, `database`, `security`, `architecture`, `devops`, `code-review`, `qa-testing`,
`ai-engineering` — content files live in `content/`.

Not yet converted: Wave 2 (4 remaining: `analytics`, `seo`, `ux`, `android`); Wave 3 (8
domains: `copywriting`, `marketing`, `paid-ads`, `product-management`,
`technical-documentation`, `technical-research`, `reverse-engineering`, `language`). They are
grade B/C/D in `plan/AUDIT.md`: their evidence is mostly ungrounded stubs and needs fresh locator
research rather than a mechanical rewrite from v3 notes.

## Evidence backfill (grade B/C domains)

`web`, `backend`, `ui`, `database`, `security`, `qa-testing` and `ai-engineering` are the pattern. Backfilled notes are vendored under `evidence/<domain>/` with the same
relative layout as the v3 domain (`<Component>/Knowledge/<Standards|Practitioner>/<id>.md`), each
with frontmatter `kind`/`url` and a `## Locator` section of `> quote` + `> — attribution` pairs.
Every quote was verified verbatim against the live page on 2026-12-15 (whitespace-insensitive
match). `lucid_extract.extract()` copies these files over a fresh v3 checkout before reading, so
the build is reproducible without the backfill session. Laws whose v3 principle has no
`Sourced from` note get their `src` from the content file's `OVERRIDES`.
