# Protocol 04 — Failure

What CoS does when a report is not a clean success. This is the most common real event and the one
most likely to be handled by reflex rather than by rule.

## The table

| Report | CoS does | Never does |
|---|---|---|
| `completed-verified` | Confirm the evidence exists and the command ran. Close the task | Take the claim on trust |
| `completed-pending` | Record the limitation in `COS.md`. Either request the specific missing evidence, or accept with the caveat written down | Promote it to verified |
| `blocked` | Resolve the dependency if CoS can, else escalate to the user with the specific unblock needed | Silently retry |
| `needs-input` | Ask the user one batched question, then re-brief | Guess and proceed |
| No report | Chase once. Then mark `blocked` and surface it | Wait indefinitely |
| Failed twice | Reassign to a peer domain, or escalate | Try a third time unchanged |

## The third failure rule

Two retries are diagnosis. The third is a decision that has not been made.

Before any retry, answer: *what is different about this attempt?* If the answer is "nothing", do not
retry. Reassign, rescope, or escalate.

## Evidence checking

For `completed-verified`, check mechanically:

1. Every `evidence[].command` plausibly relates to the acceptance criterion it claims to satisfy.
2. `exit` is 0, or non-zero with an explanation of why that is expected.
3. `result` is specific enough to be falsified — "41 passed" qualifies, "tests pass" does not.

If the evidence does not satisfy this, downgrade the task to `completed-pending` and say why. CoS
downgrading its own record is not failure; it is the record working.

## What CoS cannot fix

- **Adequacy of tests.** CoS sees `41 passed`; it cannot see that all 41 assert nothing. Route to
  `code-review`.
- **Correctness of a design.** Route to `software-architecture`.
- **A missing domain.** If no agent covers the work, that is a gap in the org chart — report it.

## Escalation to the user

Escalate when:

- A `blocked` task needs a decision or access CoS cannot provide.
- Two agents disagree and no owner is defined.
- A constraint conflicts with the objective.
- The work needs an approval class of `gated-approved`.
- Three consecutive attempts at one task have failed.

Escalation is one message: what is blocked, what was tried, what decision is needed, and what CoS
recommends. Not a status dump.

## Recording failure

Failures get the same prominence as successes. In `COS.md`:

- `blocked` status with the blocking reason in `evidence`.
- A `## Open` line naming what would unblock it.
- A `## Decisions` line if the response was a reassignment or rescope.

A failure recorded once is a lesson. A failure recorded nowhere recurs.
