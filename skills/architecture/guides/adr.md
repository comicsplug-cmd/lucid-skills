---
id: adr
component: adr
domain: architecture
summary: One decision per record, dated and immutable, with the options that lost.
load_when: A choice is hard to reverse, surprising, or about to be re-argued — "we keep arguing about the same choice".
bends_when: the decision is reversed — the record stays, and the reversal needs its own entry or the file becomes a history of intentions
sources: [adr-github, iso42010]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**An ADR records forces, not code.** Its value is what was true at the time and what the alternatives cost; a record that restates the implementation is noise. → Capture context, decision, consequences and the options that lost.

**A decision that cannot be dated cannot be judged.** Its reasoning is valid only against the constraints that existed when it was made. → Number and date each record and keep the text immutable.

**Reversal is a new decision, not an edit.** Rewriting the old record destroys the evidence of what the team once believed and why. → Supersede with a new entry and change only the old record's status.

**A record of obvious choices crowds out the ones that matter.** If every commit gets one, the surprising and hard-to-reverse decisions become invisible in the pile. → Record only choices that are costly to reverse, surprising to a newcomer, or likely to be re-argued.

**A status word with many meanings stops carrying information.** When every record says accepted, the vocabulary no longer tells a reader what is current. → Keep a small vocabulary including superseded-by and a revisit condition.

## What good looks like

Every significant decision has a short dated record: the forces at the time, the choice, and what it cost.
The rejected options are written down with the reason they lost.

## How to

1. One decision per record. Numbered, dated, immutable — a later decision supersedes it rather than editing
   it. The history is the whole value.
2. Use five sections: Title, Status, Context (the forces, in plain language), Decision, Consequences.
   Consequences include the bad ones; a record with only benefits is marketing.
3. Write the options that lost and why. That is the section a future reader needs most, and the one that
   stops the same argument recurring every eighteen months.
4. Record the decisions that are hard to reverse, surprising to a newcomer, or that someone will otherwise
   re-litigate. Skip the ones the code already makes obvious — a record that restates the code is noise.
5. Keep the status vocabulary small: proposed, accepted, deprecated, superseded by NNNN. An `accepted`
   record that was never implemented is a lie worth fixing.

## Worked example

```
# 0007 Use a single Postgres instance, not a service per domain

Status: accepted, 2026-03-11
Context: three domains, one team of five, write volume ~40/s. Operating three
  databases costs three backup paths and three upgrade windows, which we do not
  have people for. Cross-domain reporting is a real requirement this quarter.
Decision: one instance, one schema per domain, no cross-schema joins outside
  the reporting role.
Consequences: reporting stays simple; per-domain scaling is unavailable, so a
  domain exceeding the instance is a migration project rather than a config
  change. Revisit if any domain passes ~2k writes/s.
Rejected: database per domain — operational cost exceeded the isolation benefit
  at this team size; the isolation we needed was schema-level, not host-level.
```

The `Revisit if` clause is what turns a record into a decision rather than a preference.

## Variations

- **Lightweight ADR** — a paragraph in the pull request for a reversible choice, promoted to a record only
  when someone asks why.
- **Superseding chain** where a decision is reversed: the new record links back, and the old one keeps its
  original text with a status change only.
- **Architecture log** for a project with many small decisions and no appetite for one file each.

## Where this bends

Assumes the decision holds. A reversal leaves the record standing, and without its own entry the file becomes a history of intentions. `adr-github`

## Signals you got it wrong

- Records that describe the code rather than the choice.
- A decision nobody can date, or one edited after the fact to match what was built.
- The same argument about the database recurring with no record of why it was settled.
- Every record `accepted`, none ever superseded — the log is not being maintained.
