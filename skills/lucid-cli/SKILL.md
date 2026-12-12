---
name: lucid-cli
lucid: router
description: |
  Summon the lucid CLI router before choosing any domain skill: one `lucid brief` call ranks the domains for the whole request and returns each top domain's core principle, matched component principles, bend, and knowledge titles. Use FIRST at the start of every session and on every new task, again only when the aspect genuinely changes mid-task. Failure-shaped requests go through `lucid symptoms`. Not for: doing the routed domain's work, loading a domain the user named outright, or updating the corpus (lucid-updater).
agent_created: true
---

# Lucid CLI

This skill carries no principles and no components. Its only job is to put the
`lucid` CLI between you and the skill list — once, cheaply, before you guess.

## The loop

1. **Session id once.** Any stable string; reuse verbatim all session.
2. **One compound brief for the whole task:**
   `lucid brief "<every aspect in one sentence>" --session <id>`
   Name all aspects together ("poll widget layout, idempotent vote backend,
   accessible buttons") — the top three span them in a single call. Do not
   route sub-aspects separately up front; that multiplies calls for nothing.
   The brief returns, per top domain: core principle (statement + action),
   matched component's principles, its bend, and knowledge titles with paths — the top two domains in full, the third named for escalation via `lucid show` if the task spans it.
3. **Work from the brief.** Escalate to a full load only when it is
   insufficient: a knowledge note is needed (open it by the brief's path), an
   aspect is missing from the brief, or a choice is genuinely open and needs
   the full `Default.md` table (`lucid show <domain>`, the skill tool).
4. **Re-brief only on a genuine aspect change** the first brief did not cover
   (same session id; watch promoted/demoted/`primary_changed`). A subtask
   phrased as a failure goes to `lucid symptoms "<symptom>"`, not more routes.
   Explicit user naming of a domain/component overrides brief results.

## When the brief misses

Empty/tied/off-domain brief → `lucid symptoms` → `lucid search` → `lucid domains`
(last resort; say routing failed). `lucid doctor` showing `db.ready: false` →
run `lucid index` once. CLI not found → say the corpus is not installed here
and point at the repo README install; never invent a routing result.

## Disposition of principles

Component principles are advisory guides, not rules that bind: weigh each
seriously against the case, and break one deliberately when the case demands
it — with a one-sentence reason. The domain's `Default.md` governs above
them, at its tagged strength. The CLI repeats this on every output.

## Commands

| Command | Purpose |
|---|---|
| `lucid brief "<task>" --session <id>` | one-shot: top domains + core + component principles + bend + knowledge titles |
| `lucid route "<request>" --session <id>` | rank only (session diffs, no content) |
| `lucid show <domain>` / `lucid show <domain>/<component>` | full domain core, or one component in full |
| `lucid symptoms "<symptom>"` | failure phrasing → components by trigger sentences |
| `lucid search "<terms>"` / `lucid retrieve <domain>/<component>#<section>` | find / fetch one section |
| `lucid domains` / `lucid doctor` | the map / index health |
| `lucid update [--check]` | self-update skills + index + binary from the latest release |

Global flags: `--json`, `--root`, `--db`. Root defaults to
`~/.workbuddy-ai/skills`, then `$LUCID_ROOT`.
