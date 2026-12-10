# lucid

Query, retrieve and validate the Lucid domain skills. The classifier routes at
runtime by reading its index; this CLI is the same index made executable, plus a
derived search index over the notes.

## Install

```bash
cp lucid ~/.local/bin/lucid && chmod +x ~/.local/bin/lucid
lucid index
```

Windows also needs the shim:

```bash
printf '@echo off\r\npython "%%~dp0lucid" %%*\r\n' > ~/.local/bin/lucid.cmd
```

No third-party dependencies; Python 3.9+ with SQLite FTS5 (the default in
CPython builds). If FTS5 is missing, every search command falls back to a
markdown scan and still works.

## Three layers, one direction

```
skills/         the corpus: domain / Component / {Principles, Knowledge}
   |            edited by people and agents, never generated
   v
tables/*.tsv    a portable projection, written by `lucid export`
   |
   v
index/lucid.db  the FTS5 search index, written by `lucid index`
```

The index is derived and disposable: delete it and rebuild in a second. The
corpus is the only source of truth, and nothing writes back into `skills/`.

## Commands

| Command | Purpose |
|---|---|
| `lucid domains` | every domain with component, principle and knowledge counts |
| `lucid components ui` | the components inside one domain |
| `lucid show ui/spacing` | one component in full: principles, knowledge, bend |
| `lucid search "contrast ratio"` | search notes; OR terms, BM25, rarity-weighted re-rank |
| `lucid symptoms "it charged my customer twice"` | components whose trigger text matches a situation |
| `lucid retrieve ui/spacing#principles` | one section, or one note, with a token estimate |
| `lucid index` | build `index/lucid.db` (FTS5) from the corpus |
| `lucid export --out tables` | write the TSV projection |
| `lucid route "the spacing feels cramped"` | rank domains for a request; a test harness |
| `lucid validate` | structural checks on the installed set; exit 2 on failure |
| `lucid doctor` | environment, counts, gaps, index state, trigger coverage |

Global flags: `--json`, `--root <path>`, `--db <path>`. Root defaults to
`~/.workbuddy-ai/skills`, then `LUCID_ROOT`. The index defaults to
`~/.workbuddy-ai/index/lucid.db`, then `LUCID_DB`.

## Retrieve, don't read whole notes

`retrieve` returns one component or one note, not the domain and not the
knowledge base:

```bash
lucid retrieve backend/Idempotency                 # component: bend, principles, knowledge
lucid retrieve backend/Idempotency#bend            # just where it bends
lucid retrieve backend/Idempotency#principles      # just the principles
lucid retrieve backend/Idempotency#knowledge       # just the citations
lucid retrieve backend/Idempotency/Key Reuse       # one principle note
```

Every result ends with an estimated token count, so a caller can budget the
context it spends.

## Search vs symptoms

`search` is for a technique you can name: "cursor pagination", "structured
output json schema". Terms are OR-ed with a prefix star, BM25 supplies
candidates, and a re-rank prefers the note whose best sentence is about the
query, weighting rare words over common ones. Facets: `--domain`, `--component`,
`--kind`, `--min-trust`.

`symptoms` is for a situation you can only describe: "the page jumps when images
load". It searches the trigger text — the corpus's `## Where this bends`
sentence plus principle actions, plus the curated sentences in
`retrieval/symptoms.tsv`. The conventions there are plain-language paraphrases;
they are additive and live outside `skills/`.

Trust tiers: `standard` and `rfc` = 3, `vendor`, `practitioner` and `example` = 2,
`opinion` and `draft` = 1. `--min-trust 2` drops opinion pieces.

## JSON policy

Every command takes `--json` and prints one object:

```json
{"ok": true, "command": "show", "data": { ... }}
```

Errors keep the same envelope and exit 1:

```json
{"ok": false, "error": {"code": "unknown_domain", "message": "no domain named 'uix'"}}
```

`validate` exits 2 when it finds problems, 0 otherwise. Warnings do not change the
exit code. `data.counts` is stable across commands; `data.problems` and
`data.warnings` are lists of strings.

## What validate enforces

- one router, and its index names exactly the installed domains
- the router contains no relative links
- `name` matches the folder, `agent_created: true`, description present
- descriptions are unique
- every relative link resolves and stays inside its own skill folder
- every component has a note

Warnings, not failures: components without principles (10) and without standards (45).
Those are known gaps in the corpus, not packaging defects.

## Routing

`lucid route` is lexical: it scores the request against domain ids, component
names, the positive half of each description and the note bodies, then collapses
the hits to one score per domain. It is a check on whether the vocabulary covers
how people actually phrase things — not the router the model uses. The model
routes by reading `classifier/SKILL.md`.

## Evaluation

Two harnesses live in `evals/`:

- `run_retrieval.py` scores `route`, `search` and `symptoms` against
  `evals/retrieval.tsv`. Rows are tagged `dev`, `test` or `holdout`; the runner
  prints each split separately so a tuned score is never mistaken for a
  general one. Exit 1 when a metric is below its threshold.
- `run_guidance.py` grades the *answer* an agent gives to a situation, not the
  search result. `--calibrate` proves the grader passes reference answers and
  fails anti-reference answers before any score is trusted.

Both are wired into CI together with `validate` and `index`.
