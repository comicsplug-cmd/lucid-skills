---
name: lucid-cli
lucid: router
description: |
  Summon the lucid CLI router before choosing any domain skill: it ranks the domains for a request, returns the top three with the component and core principle to load, and diffs the working set when the aspect changes. Use FIRST at the start of every session and on every new task, again whenever the aspect of the work changes, and whenever you are about to load a lucid domain by guessing from its description. Symptom-shaped requests ("it charged my customer twice") go through `lucid symptoms` first. Not for: doing the routed domain's work, loading a domain the user named outright, or updating the corpus (lucid-updater).
agent_created: true
---

# Lucid CLI

This skill carries no principles and no components. Its only job is to put the
`lucid` CLI between you and the skill list, every time, before you guess.

## Why this exists

Each domain's description is a routing spec, but you only read it after loading
the domain — so picking a skill from the available list by description is
guessing the scope, and finishing in the wrong frame when it changes. The CLI
already does this job: it ranks domains against the request and remembers the
working top three per session. Route first; load only what the route returns.

## The loop

1. **Pick the session id once.** Any stable string (`work-1`, a date-word pair).
   Reuse it verbatim on every `route` call this session — that is what lets the
   CLI diff promotions and demotions instead of treating each call as cold.
2. **Route before loading anything:**
   `lucid route "<the request, in the user's words>" --session <id>`
   Keep consequence and symptom words; drop greetings and politeness.
3. **Load only what it returns.** The top domain's skill first, its `Default.md`
   core principle before its components, then the matched component. The other
   two domains in the top three load only if the task actually spans them.
   `lucid show <domain>/<component>` prints principles, knowledge and the bend
   without loading the whole domain.
4. **Re-route when the aspect changes**, same session id. If the output shows a
   promotion, a demotion or `primary_changed`, load the promoted domain's core
   principle and matched component before continuing — never silently finish in
   the old frame.
5. **Explicit naming overrides.** If the user names a domain or component
   outright, load that. Route only to find the component when they named just
   the domain.

## Disposition of principles

Component principles are advisory guides, not rules that bind: weigh each
seriously against the case, and break one deliberately when the case demands
it — with a one-sentence reason, as the Default asks. The domain's
`Default.md` core principle governs above them, at its tagged strength
(`must-follow`, `consult`, or `inspiration`). The CLI says so on every
`show` and `route` output; this skill asks it of you in the loop.

## Symptom-shaped requests

When the request describes a failure instead of naming a craft ("it charged my
customer twice", "the page feels heavy"), route by symptom first:

`lucid symptoms "<the symptom, in the user's words>"`

Then load the top component it returns, through its domain.

## Commands

| Command | Purpose |
|---|---|
| `lucid route "<request>" --session <id>` | rank domains; returns top three with component and core-principle tag to load |
| `lucid show <domain>` / `lucid show <domain>/<component>` | core principle + components, or one component in full |
| `lucid symptoms "<symptom>"` | match a failure description to components by trigger sentences |
| `lucid search "<terms>"` | search principles, components and knowledge |
| `lucid retrieve <domain>/<component>#<section>` | one section of one component, as markdown |
| `lucid domains` / `lucid components <domain>` | the map, with counts and tier tags |
| `lucid doctor` | index state and corpus counts; run this when routing looks empty or stale |

Global flags: `--json`, `--root <path>`, `--db <path>`. Root defaults to
`~/.workbuddy-ai/skills`, then `$LUCID_ROOT`.

## When routing fails

- **Empty or tied result:** rephrase with the user's consequence words, try
  `lucid symptoms`, then `lucid search`. Last resort: `lucid domains` and choose
  by description — and say routing failed rather than pretending it didn't.
- **Stale corpus:** if `lucid doctor` shows `db.ready: false`, run `lucid index`
  once, then route again.
- **CLI missing:** the corpus is not installed on this machine. Say so plainly
  and point at the install instructions in the repo README. Never invent a
  routing result or a principle because the CLI is unavailable.

## House rules

- Do not load all domains "to be safe". Do not re-route the identical request
  while the aspect hasn't changed.
- This skill never answers a domain question itself. It summons, the routed
  domain answers.
- Updating the corpus is `lucid-updater`'s job, not this skill's.
