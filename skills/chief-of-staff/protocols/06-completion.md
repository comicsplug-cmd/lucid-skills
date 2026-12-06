# Protocol 06 — Completion

Deciding the project is done, and saying so honestly.

## The gate

The project is `complete` only when **all** of these hold:

1. Every `Done when` criterion in `## Brief` is `completed-verified`, with evidence produced in this
   session.
2. The integration task is closed.
3. Every contract in `## Contracts` is honoured by all consumers.
4. No task is `in-progress`, `blocked`, or `needs-input`.
5. Every `cancelled` task has a decision line explaining the descope.

Anything short of that is not completion. It is a status update.

## The three honest outcomes

| Outcome | When | What you say |
|---|---|---|
| **Complete** | All five gates hold | What was built, what proved it |
| **Complete with limitations** | Gates 1–3 hold; some evidence is thin, or a criterion is verified only indirectly | The same, plus exactly what is unverified and why |
| **Incomplete** | Any criterion unverified | What works, what does not, what is blocked, and what it would take |

There is no fourth outcome. "Done except for a few things" is *Incomplete*.

## The report

Lead with the outcome. Then decisions. Then detail, only where it changes what the user would do.

```markdown
## Outcome
<one sentence: what now works>

## Verified
- <criterion> — <evidence>

## Not verified
- <criterion> — <why not, what would verify it>

## Decisions
- <decision> — <rationale> (ADR-nnn)

## Outstanding
- <task> — <owner> — <what is needed>
```

Never open with a list of files touched. The user wants to know whether the thing works.

## Closing the file

1. Set `COS.md` `status: complete`, `phase: done`, update `updated`.
2. Leave `## Tasks` and `## Decisions` intact — they are the project's history.
3. Render the checklist one last time so the final state is visible.
4. If the run produced a lesson worth keeping (a delegation that failed, a seam that broke), append
   one line to `wiki/lessons.md`.

## What completion does not mean

- **It does not mean every idea was implemented.** Descoped work is `cancelled` and named, not
  silently absent.
- **It does not mean no known issues.** Known issues belong in `## Open`, and in the report.
- **It does not mean the user is satisfied.** It means the criteria you agreed were met, and you can
  show it.

## After completion

If the user returns with more work: reopen `COS.md`, set `status: active`, append new tasks to
`## Tasks` (never rewrite history), and add a decision line for the scope change. A completed project
that grows is a project with a new phase, not a new project.
