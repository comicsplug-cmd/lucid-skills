# Procedure — Escalate

Some findings are not proposals. Sending them through the proposal path wastes an agent's verdict and
hides the real problem.

## Escalate when

| Situation | Why it is not a proposal |
|---|---|
| `affects_behavior` would be `true` | A behaviour change is an amendment. It needs CoS and possibly the user |
| Two authoritative sources contradict | A proposal would pick one arbitrarily. The conflict is the finding |
| Three consecutive rejections of one claim | The disagreement is structural, not factual |
| No authoritative source exists for an area | A gap in the knowledge base, not a currency problem |
| The reference is wrong about *method*, not fact | Method belongs to the agent's `procedures/` |

## How

One message to `chief-of-staff`, containing:

```markdown
## Escalation — <date>

**Skill:** <domain-id>
**Area:** references/<area>/
**Type:** behaviour-change | source-conflict | repeated-rejection | missing-source | method-error

**Finding:** <what is true now, with sources>

**Why it cannot be a proposal:** <one sentence>

**Recommended action:** <amend the procedure / pick a source / build the area / accept the gap>

**Blocked until:** <what decision is needed>
```

## Do not

- Do not propose *and* escalate the same finding. Pick one path.
- Do not escalate without sources. An escalation is a claim like any other.
- Do not escalate to the user directly. CoS decides whether the user needs to be involved.
- Do not keep sweeping an area you have escalated. It will produce the same finding every run and
  bury the real worklist.

## The missing-source case

If an area has no authoritative source — a niche internal practice, an undocumented API — the honest
outcome is that the area cannot be maintained by CA at all. Say so, and let CoS decide whether to
mark it `frozen` in the manifest. A `frozen` area is excluded from sweeps and its staleness is not
counted against the skill.

Pretending to verify against a weak source is worse than declaring the gap.
