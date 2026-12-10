# Lucid Skills

A corpus of 23 domain skills for an AI assistant, plus a router that sends a request to the
right one. Each domain is standalone: it installs on its own and links only inside its own
folder.

## Shape

```
classifier/          the router: an index of domains and capabilities, no answers
<domain>/            one skill, installable alone
  SKILL.md           what the domain covers, its components, how to descend
  Default.md         the core principle: tagged by tier (must-follow, consult, or
                     inspiration), it governs how the domain's principles are used
  <Component>/
    <Component>.md   the component: principles, knowledge, where it bends
    Principles/      short named invariants: statement, action, source
    Knowledge/
      Standards/     what a formal standard says
      Practitioner/  what a practitioner does when the standard does not cover the case
retrieval/           curated machine-readable inputs: symptom triggers and companions
cli/                 the lucid CLI: filesystem queries plus an sqlite FTS index and
                     TSV export built from the markdown corpus
```

23 domains, 238 components, 972 component principles plus 23 tagged core principles
(995 total), 720 knowledge notes, 227 sources.

## How routing works

`classifier/SKILL.md` holds the index: domain, capabilities, component and principle counts.
It routes by name to the three most relevant domains and carries no content of its own.
Routing stays active for the session: as the scope of the work changes, the top three are
re-ranked and the newly promoted domain's core principle is loaded with it.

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

The installer fetches the `v3.0.1` corpus, puts 24 skills in `~/.workbuddy-ai/skills/`, the
`retrieval/` tables beside them, and the `lucid` CLI in `~/.local/bin/`. It replaces only those
24 skill folders and leaves other skills alone. Re-running it is safe. Requires Python 3.9+; no
third-party packages. Run `lucid index` once after installing to build the sqlite search index
the CLI's `search`, `symptoms`, `retrieve` and `route` commands use; without it they fall back
to scanning the markdown directly.

If you would rather read the script before running it, download `install.py` from the same URL,
inspect it, then run `python3 install.py`.

The bootstrap reads `WORKBUDDY_CONFIG_DIR` if set, and accepts `LUCID_VERSION`, `--skills-root`,
`--bin-dir` and `--dry-run`. Restart the client afterwards so its skill index reloads.

## CLI

The `lucid` CLI (Rust, in `cli/`) queries and validates the installed set and
maintains the sqlite index and TSV tables. The installer downloads the release
binary for your platform; to build it yourself, `cargo build --release
--manifest-path cli/Cargo.toml`.

```bash
lucid domains
lucid show ui                 # the domain core principle, then its components
lucid show ui/spacing
lucid search "idempotency key"
lucid symptoms "it charged my customer twice"
lucid retrieve ui/layout#how-to
lucid route "the spacing feels cramped"
lucid index                   # build the sqlite FTS index
lucid export                  # write the TSV tables
lucid validate
lucid doctor
```

See `cli/README.md` for the JSON contract and what `validate` enforces.

## Known gaps

- 10 components have no principles: nine in `reverse-engineering`, one in `current-affairs/consistency`.
- 45 components have no Standards, mostly domains where no formal standard exists.
- `current-affairs/consistency` has a bend with no practitioner resolution, by design.

These are recorded rather than padded. `lucid validate` reports them as warnings, not failures.

## License

MIT.
