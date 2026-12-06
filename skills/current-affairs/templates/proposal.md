# Proposal and verdict

The contract between `current-affairs` (CA) and a domain agent. One file per proposal, at
`skills/<domain>/pending/<date>-<slug>.md`.

CA writes the proposal. The domain agent writes the verdict **into the same file**. Nothing reaches
`references/` until a verdict says `accepted`.

## The rule this enforces

> **CA owns what is true. The agent owns what it does.**

CA may propose changes to `references/`. CA must never touch `wiki/` (earned knowledge),
`procedures/` (chosen method), `SKILL.md`, or `manifest.yaml`. A finding that would change behaviour
is not a knowledge update — it is an amendment, and it routes to CoS.

## Proposal

```markdown
---
proposal: 2026-12-06-tokio-1.42
agent: <domain-id>
target: references/<area>/<file>.md
change: supersede           # add | supersede | deprecate
affects_behavior: false     # if true, this is NOT auto-acceptable — route to CoS
claims:
  - text: "<the claim, one sentence>"
    source: "<url>"
    retrieved: 2026-12-06
    confidence: high        # high | medium | low
  - text: "<second claim>"
    source: "<url>"
    retrieved: 2026-12-06
    confidence: high
supersedes: null            # the dated claim this replaces, if any
verdict: null
---

## Why this matters

What changes if the agent keeps the old claim. One or two sentences.

## Proposed text

The exact replacement, ready to paste. Not a description of a change — the change.
```

## Verdict

Written by the owning domain agent, appended to the same file.

```markdown
---
verdict: accepted           # accepted | rejected | amended
by: <domain-id>
at: 2026-12-06
reason: "<what was checked and what it showed>"
new_last_verified: 2026-12-06
---
```

## Verdict rules

1. **`accepted` requires a check, not a glance.** Confirm at least one citation resolves and says
   what the proposal claims. Record which one.
2. **`rejected` requires a reason and a counter-source.** "Not convinced" is not a verdict.
3. **`amended` means the agent changed the text before accepting** — write the final text into
   `references/` and record what changed.
4. **Only an `accepted` or `amended` verdict advances `last_verified`.** A rejection leaves the date
   untouched, so the agent keeps ageing and will be re-flagged.
5. **Three consecutive rejections of the same claim escalate to the user.** Otherwise an agent can
   reject everything forever and never be wrong.

## What acceptance changes

| File | Written by | When |
|---|---|---|
| `references/<file>.md` | the agent (applying the proposal) | on `accepted` / `amended` |
| `manifest.yaml` → `last_verified` | the agent | on `accepted` / `amended` |
| `CHANGELOG.md` | the agent | on any applied change |
| `pending/<file>.md` | CA writes proposal, agent writes verdict | always |

If CA writes to `wiki/`, `procedures/`, `SKILL.md`, or `manifest.yaml`, that is a violation — the
validator fails the build on it.
