# Planning Approval

## Classification matrix

| Class | Test | Behavior |
|---|---|---|
| **Trivial** | No file edits, or a single reversible edit, and correctness is self-evident | Skip formal planning. Do it, then state what changed. |
| **Routine** | Reversible, bounded, no data loss risk, within the stated scope | Present the plan and checklist, then **proceed** without waiting. |
| **Gated** | Destructive, irreversible, financial, security-sensitive, or scope-changing | **Wait for explicit approval.** Do not start the first task. |

## What makes a task gated

Any one of these is sufficient:

- **Destructive** — deletes or overwrites data, files, records, branches, or infrastructure.
- **Irreversible** — a schema migration without a tested rollback, a history rewrite, a published
  release, a sent message, a payment.
- **Financial** — provisions paid resources, changes billing, or moves money.
- **Security-sensitive** — touches authentication, authorization, secrets, cryptography, PII
  handling, or an exposed trust boundary.
- **Scope-changing** — adds or removes a requirement, changes the architecture, or alters a public
  interface that others depend on.
- **External** — sends anything to a third party or a human outside the session.

Reversibility is the deciding axis. "Can I undo this in under a minute with a command I have
already run?" If no, it is gated.

## Approval request template

Ask once, with the consequence stated in plain terms. Four parts:

1. **What will happen** — the concrete action, not the category.
2. **What it affects** — files, data, systems, users, cost.
3. **Whether it can be undone** — and how, or that it cannot.
4. **The alternative** — the reversible version of the same goal, if one exists.

> **Needs approval — irreversible.**
> I will drop and recreate the `events` table to change its primary key.
> This deletes all existing event rows (approx. 1.2M) and cannot be undone without restoring the
> last backup, which is 6 hours old.
> Alternative: add a new table and backfill, keeping the old one readable for two releases. Slower,
> fully reversible.

## What counts as approval

An unambiguous go-ahead to *this* action: "yes", "go ahead", "approved", "do it". Not silence, not
"ok" attached to a different point, not an earlier approval of a different plan.

If the plan changes materially after approval, the approval is void and must be re-obtained.

## Asking once

Batch the decisions into a single question with options, rather than a sequence of small
confirmations. One well-formed question with the trade-offs named is faster and less annoying than
four sequential ones.
