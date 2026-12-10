# lucid

Query and validate the Lucid domain skills. The classifier routes at runtime by
reading its index; this CLI is the same index made executable.

## Install

```bash
cp lucid ~/.local/bin/lucid && chmod +x ~/.local/bin/lucid
```

Windows also needs the shim:

```bash
printf '@echo off\r\npython "%%~dp0lucid" %%*\r\n' > ~/.local/bin/lucid.cmd
```

No third-party dependencies; Python 3.9+.

## Commands

| Command | Purpose |
|---|---|
| `lucid domains` | every domain with component, principle and knowledge counts, plus each domain's core-principle tag |
| `lucid components ui` | the components inside one domain |
| `lucid show ui` | one domain: its tagged core principle, then its components |
| `lucid show ui/spacing` | one component in full: principles, knowledge, bend |
| `lucid search "contrast ratio"` | search principles, components and knowledge (sqlite FTS if indexed, else a scan) |
| `lucid symptoms "it charged my customer twice"` | match a request phrased as a symptom to components by their trigger sentences |
| `lucid retrieve ui/layout#how-to` | one section of one component, as markdown |
| `lucid route "the spacing feels cramped"` | rank domains for a request; a test harness, not the runtime router |
| `lucid index` | build the sqlite FTS5 index (`~/.workbuddy-ai/index/lucid.db`) from the corpus and `retrieval/` triggers |
| `lucid export [--out DIR]` | write the TSV tables: components, principles (with `priority`), knowledge, sources, edges, triggers |
| `lucid validate` | structural checks on the installed set; exit 2 on failure |
| `lucid doctor` | environment, counts, gaps, index state, and drift against the vault |

Global flags: `--json`, `--root <path>`, `--db <path>`. Root defaults to
`~/.workbuddy-ai/skills`, then `LUCID_ROOT`. The markdown corpus is the source; the
sqlite index and TSV tables are derived from it and from the curated tables in
`retrieval/` (symptom triggers, companions). Nothing derived is committed.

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
- every domain has exactly one core principle (`Default.md`) whose `priority:` tag
  matches its tier (`must-follow`, `consult`, or `inspiration`); component principles
  carry no `priority:` tag

Warnings, not failures: components without principles (10) and without standards (45).
Those are known gaps in the corpus, not packaging defects.

## Routing

`lucid route` is lexical: it scores the request against domain ids, component names and
the positive half of each description, ignoring the `Not for:` clause. It is a check on
whether the vocabulary covers how people actually phrase things — not the router the
model uses. The model routes by reading `classifier/SKILL.md`.
