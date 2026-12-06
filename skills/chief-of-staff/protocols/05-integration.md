# Protocol 05 — Integration

Deliverables that each pass their own criteria can still fail together. This protocol checks the
combination, which no single agent is positioned to do.

## Steps

1. **Check every contract was honoured.** For each row in `## Contracts`, confirm each consumer built
   against the version the owner actually shipped. A consumer built against v1 and an owner shipping
   v3 is a silent break.
2. **Check the seams.** The integration points are exactly the contract boundaries. For each: does
   the producer's output match what the consumer expects, including error and empty cases?
3. **Run the combined check.** Build, start, exercise. Whatever "the whole thing" means for this
   project — a test suite, a manual run, a smoke script. A claim of integration without running it is
   a claim, not a check.
4. **Re-check the project criteria.** `## Brief` → `Done when`. Each criterion, verified or not.
5. **Record.** Integration task in `COS.md` with its evidence; failures reopen the owning task.

## What integration is not

- **Not a re-review of each deliverable.** That already happened. Integration checks the *joints*.
- **Not CoS judging quality.** If a deliverable is wrong, the owning agent fixes it. CoS only proves
  the joints do not fit.
- **Not a formality.** Most multi-agent failures appear here and nowhere else, because each agent's
  own tests passed.

## Common joint failures

| Failure | Cause | Fix |
|---|---|---|
| Types match, semantics differ | Contract stated shape but not guarantees | Amend the contract; rebuild the consumer |
| Works alone, fails combined | Shared mutable state or ordering assumption | Serialise, or make the dependency explicit |
| Empty/error path untested | Each agent tested the happy path only | Add the case to `qa-testing-engineering`'s brief |
| Version skew | Consumer built against an older contract | Pin the version in `## Contracts` |
| Duplicate implementation | Two agents both built the seam | Assign one owner; delete the other |

## Integration task

Create it as a normal task in `COS.md`, owned by `cos`, with its own acceptance criteria:

> Every `Done when` criterion in `## Brief` verified, and every contract in `## Contracts` confirmed
> honoured by all consumers.

If it cannot be verified — no way to run the combination — that is a finding, not a pass. Say so and
leave it `completed-pending`.

## Output

- Integration task closed with evidence, or `completed-pending` with the gap named.
- Any reopened task returned to its owner with a specific, falsifiable defect.
- `COS.md` `phase: verify` once integration is done, then `06-completion.md`.
