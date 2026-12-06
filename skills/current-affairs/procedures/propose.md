# Procedure — Propose

Turn a verified finding into a proposal file. One area, one proposal.

## Steps

1. **Confirm the current text.** Read the target reference file. Quote the exact claim being replaced.
   A proposal against a claim that is not there is a bug.
2. **Verify the new claim.** Authoritative source first: official docs, changelog, release notes, the
   specification. Not a blog post, not a summary, not a model's memory.
3. **Decide `change`.**

   | Value | Use when |
   |---|---|
   | `add` | The reference is silent on something that now matters |
   | `supersede` | The reference states something that is no longer true |
   | `deprecate` | The reference recommends something now discouraged, but still works |

4. **Set `affects_behavior` honestly.** Ask: *if an agent read only this change, would it do
   something different?*
   - No → `false`. Normal proposal, agent verdict.
   - Yes → `true`. Routes to CoS, because that is an amendment, not a knowledge update.
5. **Write the file** from `../templates/proposal.md` to
   `skills/<domain>/pending/<date>-<slug>.md`.
6. **Write the proposed text in full.** Not a description of a change — the replacement, ready to
   paste. A verdict on a description is a verdict on nothing.

## Quality bar

| Field | Requirement |
|---|---|
| `claims[].source` | A URL that resolves. Not a search result page |
| `claims[].retrieved` | Today's date, the day you actually fetched it |
| `claims[].confidence` | `high` = primary source, direct statement. `low` = inference or single secondary source |
| `supersedes` | The dated claim being replaced, quoted, if any |
| Proposed text | Complete, paste-ready, in the reference file's own voice |

Two claims maximum per proposal. More than that and the verdict becomes a review of your research
rather than a check of one fact.

## Confidence discipline

`low` confidence is not a failure — it is information. A `low` proposal the agent can accept with a
caveat is better than a `high` proposal that turns out to be a guess. Never inflate to get accepted.

If you cannot reach `medium`, do not propose. Write it in the sweep report as an open question.

## After writing

The proposal sits in `pending/` until the agent writes a verdict. Do not chase it within the same
sweep; a verdict is a separate agent run with its own context.

If no verdict arrives within 14 days, the skill's status becomes `degraded` — that is
`aiskill stale`'s job, not yours.
