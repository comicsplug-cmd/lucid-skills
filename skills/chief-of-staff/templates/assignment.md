# Assignment

The brief the Chief of Staff writes for one domain agent. One file per assignment, at
`<project>/.cos/assignments/<task-id>.md`.

The spawn prompt is one line: **"Read `<path>` and execute."** Never paste the brief into a prompt —
a prompt evaporates, a file is auditable and survives compaction.

## Rules for the writer

1. **State the outcome, never the method.** What must be true when done, not how to do it.
2. **`acceptance_criteria` is required and must be falsifiable.** "Works well" cannot fail, so it
   cannot pass. Write "returns 409 with a `conflict` body field".
3. **`interface_contracts` is required.** Name the contract files. If none exist yet, that is a
   finding: `software-architecture` must define one before implementation starts.
4. **`forbidden` is the file-ownership boundary.** List paths this agent must not write. Two agents
   writing one file is a lost update, not a merge conflict.
5. **Never omit `acceptance_criteria` under time pressure.** An agent without criteria invents them,
   then grades its own homework.

## Template

```markdown
---
task_id: t-0000
agent: <domain-id>
project: <project-slug>
objective: "<one sentence: the outcome, not the method>"
acceptance_criteria:
  - "<falsifiable condition>"
  - "<falsifiable condition>"
interface_contracts:
  - contracts/<name>.yaml
workspace_paths:
  - <dir this agent may read>
write_paths:
  - <dir this agent may write>
forbidden:
  - <path another agent owns>
depends_on:
  - <task-id this task waits for>
priority: normal            # low | normal | high | blocking
deadline: null
assigned: 2026-12-06
---

## Context

What the agent needs to know that is not in a file it will read anyway. Project constraints,
prior decisions that bear on this task, and what has already been ruled out — so it does not
re-explore a dead end.

## Out of scope

What this assignment explicitly does not cover, and which agent owns it instead. Naming the owner
prevents the agent from either overreaching or silently dropping the requirement.

## Notes

Anything else. Keep it short; the agent will read the referenced files itself.
```

## What the writer must not do

- **Do not prescribe implementation steps.** Specifying constraints and interfaces is delegation;
  specifying the approach is interference.
- **Do not include domain knowledge.** If the agent needs a fact, point at the reference file that
  holds it. Pasting it into the brief means the brief becomes a second, drifting copy.
- **Do not leave `acceptance_criteria` empty.** If you cannot write one, the task is not understood
  well enough to delegate.
