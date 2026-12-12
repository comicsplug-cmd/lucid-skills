# Lucid Skills

A corpus of 23 domain skills for an AI assistant, routed by the `lucid` CLI itself.
Each domain is standalone: it installs on its own and links only inside its own folder.

## Shape

```
lucid-updater/       not a domain: the loop that researches one domain at a time, finds what
                     is published, verifies it against the live page, and cites it. Ships as
                     a skill; its gate rejects a claim with no reachable source
<domain>/            one skill, installable alone
  SKILL.md           what the domain covers, its components, how to descend
  Default.md         the disruptor: the one principle in the domain that is tagged, and
                     the only one that changes what the rest of them mean
  <Component>/
    <Component>.md   the component: principles, knowledge, where it bends
    Principles/      short named rules of the craft: the rule as a fact, the failure it
                     prevents, the action, and the source
    Knowledge/
      Standards/     what a formal standard says
      Practitioner/  what a practitioner does when the standard does not cover the case
retrieval/           curated machine-readable inputs: symptom triggers and companions
cli/                 the lucid CLI: a Rust binary, not a script. Filesystem queries, an
                     sqlite FTS5 index, TSV export, and structural validation over the
                     markdown corpus. Downloaded from the release, or built with cargo
```

35 domains, 326 components, 1,288 component principles plus 35 tagged core principles
(1,323 total), 926 knowledge notes, 373 sources. These drift as the updater runs; `lucid doctor`
prints the current counts.

## The disruptor

Every domain has exactly one tagged principle, its `Default.md`, and it sits above the
domain's other principles rather than beside them. It works in three moves, not one:

1. **Name the average answer.** The first thing that comes to mind for this craft, stated in
   one line before acting.
2. **Name its opposite.** The reflexive contrarian answer. It is not the escape — it is the
   second default, and it fails the same way: it could belong to any project in the craft.
3. **Only then move to the third answer**, which has to come from a fact of this case — its
   project, audience, constraints, or odd details.

The first two moves exist to make the third possible. A disruptor that only refuses the
average leaves the opposite standing, and the opposite is just the average wearing a
different coat. `lucid validate` fails if a domain has zero or more than one `Default.md`, or
if the tag disagrees with the tier.

The tag sets how binding it is:

| Tier | Domains | What the disruptor obliges |
|---|---|---|
| `must-follow` | 9 | The move is required. A default answer is a defect, not a style choice. |
| `consult` | 22 | Apply it where a choice is genuinely open; where the standard answer is correct, it passes silently. |
| `inspiration` | 4 | Read it as the stance behind the domain, not a step to execute. |

`lucid domains` prints each domain's tier in its last column.

## How routing works

The CLI is the router; the `lucid-cli` skill summons it and is not a domain. `lucid route "<request>"` ranks the
domains by capability and returns the three most relevant with the component and core
principle to load. Routing stays active for the session: pass `--session <id>` (one stable
id per session) and the CLI remembers the working top three in its state file, reporting
which domains the new aspect promoted or demoted — so a scope change mid-work loads the
new domain instead of silently finishing in the wrong frame.

Every domain description is also a routing spec — capabilities, `Use when`, and a `Not for`
naming the sibling that should take the request. A standalone skill has to be findable on
its own, so the description does that work too; each domain's "How to use" section tells
the model to re-route through the CLI when the aspect of the work changes.

## Install

One command on Linux x86_64 or Windows x64:

```bash
curl -fsSL https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python3 -
```

```powershell
irm https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python -
```

The installer resolves the **latest published release** through the GitHub API at run time, so
the one-liner never installs a corpus older than the newest release. It puts the skill folders
in `~/.workbuddy-ai/skills/`, the `retrieval/` tables beside them, and the `lucid` binary in
`~/.local/bin/`, replacing only the folders it owns. Re-running it is safe. Requires Python 3.9+;
no third-party packages. Run `lucid index` once after installing to build the sqlite search
index the CLI's `search`, `symptoms`, `retrieve` and `route` commands use; without it they fall
back to scanning the markdown directly.

Version resolution, highest priority first: `--version TAG`, then `LUCID_VERSION`, then the
GitHub API, then a pinned fallback used only when the API is unreachable. A downgrade is refused
unless `--force` is given, and the archive's top-level directory must match the requested tag
before anything is written.

Assets published for every release:

| Asset | Platform | Notes |
|---|---|---|
| `lucid-x86_64-linux` | Linux x86_64 | statically linked, no glibc floor |
| `lucid-x86_64-windows.exe` | Windows x64 | no shim, no interpreter |

macOS (`x86_64`, `aarch64`) and `aarch64-linux` have no asset yet. The installer stops with a
build instruction before writing anything, so install by hand there:

```bash
git clone --depth 1 https://github.com/comicsplug-cmd/lucid-skills
mkdir -p ~/.workbuddy-ai
cp -R lucid-skills/skills/. ~/.workbuddy-ai/skills/
cp -R lucid-skills/retrieval ~/.workbuddy-ai/retrieval
cargo build --release --manifest-path lucid-skills/cli/Cargo.toml
cp lucid-skills/cli/target/release/lucid ~/.local/bin/
lucid index
```

If you would rather read the script before running it, download `install.py` from the same URL,
inspect it, then run `python3 install.py`.

The bootstrap reads `WORKBUDDY_CONFIG_DIR` if set, and accepts `LUCID_VERSION`, `--version`,
`--skills-root`, `--bin-dir`, `--force` and `--dry-run`. Restart the client afterwards so its
skill index reloads.

Already-installed CLIs can self-update with `lucid update` (add `--check` to only report): it resolves the latest release,
refuses downgrades, verifies the prebuilt index fingerprint against the installed skills, and swaps
the binary last. `lucid doctor` shows `db.fresh` when the index matches the corpus on disk.

## Release

A tag is the only way to publish. Pushing `v*` runs `.github/workflows/release.yml`, which builds
the Linux (static) and Windows binaries, creates the release if it does not exist, attaches both
assets, and then runs the audit. `scripts/check-release.py` fails the build when:

- `releases/latest` is not the highest published tag
- the latest release is missing a binary the installer downloads
- any published release has no assets and is not in the legacy allowlist
- an asset is zero bytes
- `install.py` pins a version ahead of the latest release, or no longer resolves `releases/latest`

`main` is guarded by `.github/workflows/verify.yml`: the CLI is built, `lucid validate` runs, the
corpus gate runs, and the release audit runs. Run the audit locally any time:

```bash
python3 scripts/check-release.py
```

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
lucid brief "spacing feels cramped, and the button should be obvious" --session work-1  # one-shot routed brief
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
