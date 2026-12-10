# Lucid Skills

A corpus of 23 domain skills for an AI assistant, plus a router that sends a request to the
right one. Each domain is standalone: it installs on its own and links only inside its own
folder.

## Shape

```
classifier/          the router: an index of domains and capabilities, no answers
<domain>/            one skill, installable alone
  SKILL.md           what the domain covers, its components, how to descend
  <Component>/
    <Component>.md   the component: principles, knowledge, where it bends
    Principles/      short named invariants: statement, action, source
    Knowledge/
      Standards/     what a formal standard says
      Practitioner/  what a practitioner does when the standard does not cover the case
```

23 domains, 238 components, 972 principles, 720 knowledge notes, 227 sources.

Two optional companions sit inside that shape without changing it: a
component note may end with a `## Support` section (platform and dependency
notes), and `Knowledge/Practitioner/` may hold `kind: example` notes with
worked code. Neither touches a principle's statement, rationale or action.

That shape is the whole core. Everything below is a projection over it: the
retrieval index and the tables are generated, and the corpus notes are never
edited by a tool.

## Retrieval

The CLI builds a search index over the corpus without changing it:

```
skills/         the corpus (source of truth, never generated)
retrieval/      optional plain-language trigger sentences, additive
tables/         TSV projection, written by `lucid export`
index/lucid.db  SQLite FTS5 index, written by `lucid index`
```

```bash
lucid index
lucid search "cursor pagination"          # a technique you can name
lucid symptoms "charged twice after retry" # a situation you can only describe
lucid retrieve backend/Idempotency#bend    # one section, with a token estimate
lucid export --out tables                  # portable TSV, one file per table
```

`index/` and `tables/` are derived and gitignored; delete and rebuild them at
any time. `retrieval/symptoms.tsv` is the only hand-written retrieval file —
one plain-language sentence per situation, merged into the index at build time.

## How routing works

`classifier/SKILL.md` holds the index: domain, capabilities, component and principle counts.
It routes by name and carries no content of its own.

Every domain description is also a routing spec — capabilities, `Use when`, and a `Not for`
naming the sibling that should take the request. A standalone skill has to be findable
without the router, so the description does that work too.

## Install

One command on macOS or Linux:

```bash
curl -fsSL https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python3 -
```

One command in PowerShell on Windows:

```powershell
irm https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python -
```

The installer fetches the `v3.0.1` corpus, puts 24 skills in `~/.workbuddy-ai/skills/` and the
`lucid` CLI in `~/.local/bin/`. It replaces only those 24 skill folders and leaves other skills
alone. Re-running it is safe. Requires Python 3.9+; no third-party packages.

If you would rather read the script before running it, download `install.py` from the same URL,
inspect it, then run `python3 install.py`.

The bootstrap reads `WORKBUDDY_CONFIG_DIR` if set, and accepts `LUCID_VERSION`, `--skills-root`,
`--bin-dir` and `--dry-run`. Restart the client afterwards so its skill index reloads.

## CLI

`cli/lucid` queries and validates the installed set. Python 3.9+, standard library only.

```bash
lucid domains
lucid show ui/spacing
lucid search "idempotency key"
lucid route "the spacing feels cramped"
lucid validate
lucid doctor
```

See `cli/README.md` for the JSON contract and what `validate` enforces.

## Evaluation

Two harnesses, both runnable without an API key or a model:

```bash
python3 evals/run_retrieval.py        # route / search / symptoms against a golden set
python3 evals/run_guidance.py --calibrate  # prove the behavioural grader is not a rubber stamp
```

`evals/retrieval.tsv` tags every query `dev`, `test` or `holdout`. The runner
reports each split separately, because a set you tuned against measures
regression, not quality. The holdout split is the honest number.

`evals/run_guidance.py` grades an answer's behaviour — the mechanisms it names,
the failure modes it avoids, and the note it cites. Reference and anti-reference
answers live in `evals/guidance/fixtures/`; `--calibrate` fails if the grader
cannot separate them. To grade a live agent, write its answers as
`evals/guidance/answers/<id>.md` or pass `--cmd`.

CI runs `validate`, `index`, the retrieval gates and the guidance calibration on
every push and pull request.

## Known gaps

- 10 components have no principles: nine in `reverse-engineering`, one in `current-affairs/consistency`.
- 45 components have no Standards, mostly domains where no formal standard exists.
- `current-affairs/consistency` has a bend with no practitioner resolution, by design.

These are recorded rather than padded. `lucid validate` reports them as warnings, not failures.

## License

MIT.
