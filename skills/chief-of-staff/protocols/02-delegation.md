# Protocol 02 — Delegation

Writing one brief per task, and handing it over.

## Step 0 — Permission

No agent is summoned until the user has approved delegation for this project. Check `COS.md`
`## Permissions`; if there is no record, ask before writing a single brief.

One question, batched with the plan:

> This needs `<agent-a>`, `<agent-b>`, and `<agent-c>`. This harness supports `<mode>`. Proceed?

Modes, and what each costs:

| Mode | Consequence |
|---|---|
| `spawn` | Firewall intact. Preferred |
| `handoff` | Firewall intact. Slower, resumable, needs a runner |
| `inline` | **Firewall broken.** CoS does the work itself; every such task is forced to `completed-pending` and needs peer review |

If the user picks `inline`, restate the consequence and get an explicit yes. Record the mode and the
date under `## Permissions`. A mode the user did not approve is a protocol violation, not a
convenience.

## Steps

1. **Check the manifest's `requires_input`.** If it lists `interface_contracts`, and no contract file
   exists, stop: `software-architecture` must define one first. Briefing without it produces an agent
   that invents an interface.
2. **Write the assignment** from `../templates/assignment.md` to
   `<project>/.cos/assignments/<task-id>.md`.
3. **Set `write_paths` and `forbidden`.** These are the file-ownership boundary. Check against every
   other open assignment — overlapping write paths must be serialised, not hoped away.
4. **Hand over.** Spawn with the one-line prompt: `Read .cos/assignments/<task-id>.md and execute.`
   On a harness without subagents, mark the task `not-started` and hand off per `AGENTS.md`.
5. **Update `COS.md`** — task status `in-progress`, and the assignment path in the evidence column so
   the brief is findable later.

## What goes in the brief

| Field | Rule |
|---|---|
| `objective` | The outcome, never the method. "Add a retrying webhook sender", not "use a backoff crate" |
| `acceptance_criteria` | Falsifiable. At least one per deliverable. Never empty |
| `interface_contracts` | Paths, not descriptions. If none apply, say so explicitly |
| `write_paths` | Where it may write. Narrow |
| `forbidden` | Paths another agent owns |
| `depends_on` | Task ids that must finish first |
| Context | Only what it cannot read itself. Pointers, not pastes |

## What must not go in the brief

- **Implementation steps.** Constraints and interfaces are delegation; a prescribed approach is
  interference, and it makes the agent's judgement unverifiable.
- **Domain facts.** If the agent needs the Tokio cancellation rule, it reads
  `references/languages/rust/async/`. A pasted fact is a second copy that will drift.
- **The whole project brief.** Give it its slice. An agent briefed on everything optimises for
  everything.
- **Vague scope hedges.** "Improve the API" is not an outcome. If you cannot specify, the task is not
  ready to delegate.

## Depth caveat

If `manifest.depth` for the needed area is `partial`, `index-only`, or `unbuilt`, write it into the
brief:

> Coverage for `<area>` is `index-only`. State explicitly in your report which claims are unverified
> and what you could not check.

This converts a hidden weakness into a recorded one. An agent told about its own gap reports
honestly; an agent that assumes it is complete does not.

## Handoff checklist

- [ ] `acceptance_criteria` present and falsifiable
- [ ] `interface_contracts` resolved, or explicitly marked none
- [ ] `write_paths` do not overlap another open assignment
- [ ] `depends_on` reflects real blocking edges
- [ ] Depth caveat included where coverage is thin
- [ ] `COS.md` updated to `in-progress` with the assignment path
