# Verification and Comments

## The evidence gate

Before approving, you need a command result from **this session**:

```
✓ build passes          <command> → exit 0
✓ tests pass            <command> → N passed, 0 failed
✓ lint clean            <command> → exit 0
✓ the specific behavior <command or manual step> → observed
```

If you cannot run them, say exactly that: "I reviewed the logic but did not run the tests." That is an
honest partial review. Approving while implying verification is the defect this gate exists to prevent.

## Comment templates

Structure: **observation → consequence → suggestion (optional)**.

| Situation | Template |
|---|---|
| Defect | "When `retries` exceeds 3 this loop never exits, so the worker hangs. Add a cap." |
| Security | "This endpoint checks the role but not ownership, so any admin can read another tenant's invoice. Needs a resource-level check." |
| Missing case | "What happens when the list is empty? The UI renders a blank region, which reads as a bug." |
| Design concern | "This puts retry logic in three handlers. If the policy changes, all three drift. Consider one wrapper." |
| Question | "Why `>=` here rather than `>`? I may be missing a boundary case." |
| Nit | "nit: `data` shadows the outer variable — optional." |
| Praise | "The idempotency key handling here is the right call; it saves us the double-submit case." |

Praise is not decoration. It tells the author which decisions to keep making, and it makes the
blockers easier to receive.

## Phrasing that gets acted on

| Instead of | Say |
|---|---|
| "This is wrong." | "This returns the wrong total when a discount applies twice: 100 → 180, expected 90." |
| "You should use a transaction." | "Two writes here without a transaction leave an order with no line items if the second fails." |
| "Bad naming." | "`data` holds the parsed invoice; `invoice` would save the next reader a lookup." |
| "Why did you do this?" | "I don't see why this copies the list — is it to avoid mutation upstream?" |
| "LGTM" (with 6 comments) | "Approving; the two majors are follow-ups I'm fine with." |

## Handling disagreement

1. **Separate fact from preference, out loud.** "This is a correctness issue" versus "this is my
   preference" changes the conversation entirely.
2. **State the cost of each option.** Disagreements usually dissolve when the trade-off is named.
3. **Defer on preference, hold on correctness.** If it is a style call and the author has context you do
   not, let it go.
4. **Escalate on blockers only.** A blocker that the author rejects needs a third opinion, not a longer
   thread.
5. **Never re-raise a resolved comment** without new information.

## Approval criteria

Approve when all hold:

- [ ] The change does what the description says, and nothing unrelated.
- [ ] Build, tests, and lint pass — observed, not assumed.
- [ ] No blocker remains open.
- [ ] Majors are either fixed or explicitly accepted as follow-ups with an owner.
- [ ] Security-sensitive paths got the `cybersecurity` checklist, or an escalation.
- [ ] The parts you did not review are named.

Request changes when a blocker or an unaddressed major remains. Comment without a decision only when you
genuinely cannot judge — and say what you would need.

## Reviewing your own work

Before requesting review:

1. Read your own diff as if it were someone else's. You will find at least one thing.
2. Remove debug output, commented-out code, and unrelated formatting.
3. Confirm the description states what and why, and how you verified it.
4. Check the diff size. If it is over ~400 lines, split it.
