---
id: proposal
component: proposal
domain: current-affairs
summary: Propose the change with its evidence; never edit the guide you were asked to check.
load_when: A check found a change, and the update needs to reach the owning domain — "I found something wrong in the docs".
bends_when: the correction contradicts a cited standard — the proposal argues with the source, not with the guide
sources: [crossref, changelog, retraction-watch]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**The checker and the owner hold different kinds of authority.** One knows what is true, the other what the guide says and does. → Send evidence and a replacement sentence, not an edited guide.

**A proposal that says "update the version" hands the work back.** The owner must redo the reading that produced the finding. → Quote the old text and the exact new text.

**A correction that contradicts the cited standard is an argument with the source.** The guide was faithfully reporting something that has itself changed. → Address the source's status in the evidence, not the guide's wording.

## What good looks like

One proposal per finding, containing the old text, the new text, the evidence, and the verification
date. The owning domain accepts or rejects it; the checker does not.

## How to

1. **Keep the two roles separate.** The checker owns what is true, the owner owns what the guide says
   and how it behaves. A checker that edits directly both finds and grades its own work.
2. **Quote the old and new exactly.** A proposal that says "update the version" requires the owner to
   redo the work. Give the replacement sentence.
3. **Attach the evidence.** Source URL, the exact passage, and the access date. If the claim was
   retracted or the source moved, say which.
4. **State the scope.** One finding per proposal, even when three guides cite the same source. Bundling
   makes rejection impossible except wholesale.
5. **Name the confidence.** Confirmed, changed, unverifiable, or retracted. "Unverifiable" should
   usually propose removal rather than replacement.
6. **Record the outcome.** Accepted, rejected, or deferred, with the owner's reason. A proposal with no
   recorded outcome is a dangling decision.

## Worked example

```
Proposal CA-2026-12-07-03
guide      devops/platform
old        "...must target Android 15 (API 35)."
new        "...must target Android 16 (API 36) from 2026-08-31."
evidence   developer.android.com/google/play/requirements/target-sdk
           "Starting August 31 2026... target Android 16 (API level 36)"
           accessed 2026-12-07
scope      one guide; a separate proposal covers android/platform
confidence changed
outcome    pending owner
```

The separate proposal matters: a single accepted change should not silently update a guide whose owner
has not seen the evidence.

## Variations

- **Editorial changes** — wording improvements are a different proposal type from factual corrections.
  Mixing them makes the factual one arguable on stylistic grounds.
- **Multiple owners** — one proposal per owner, with the same evidence attached to each.
- **Urgent corrections** — a security advisory or retraction can be flagged, but still goes to the owner.
  Speed does not transfer ownership.
- **Rejected proposals** — keep them with the reason. A rejected claim revisited in six months needs the
  earlier argument.

## Where this bends

Assumes the correction is about the guide. Where it contradicts a cited standard, the proposal argues with the source. `crossref`

## Signals you got it wrong

- The checker edited the guide and called it a proposal.
- The proposal contains a summary rather than the exact replacement.
- Three unrelated changes in one proposal.
- No outcome recorded, so the same finding is proposed again next sweep.
