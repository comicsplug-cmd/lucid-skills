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

## Known gaps

- 10 components have no principles: nine in `reverse-engineering`, one in `current-affairs/consistency`.
- 45 components have no Standards, mostly domains where no formal standard exists.
- `current-affairs/consistency` has a bend with no practitioner resolution, by design.

These are recorded rather than padded. `lucid validate` reports them as warnings, not failures.

## License

MIT.
