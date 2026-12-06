# Measurement Plan

## Start from the decision

| Question | Metric | Decision it changes |
|---|---|---|
| Is paid search worth its budget? | Cost per qualified lead, incremental | Reallocate budget |
| Does content create pipeline? | Assisted conversions per cluster | Continue, change, or stop |
| Did the launch reach the audience? | Reach, brand search lift | Adjust channel mix |
| Is the funnel leaking? | Step conversion rates | Fix a specific step |

A metric that changes no decision is a dashboard ornament.

## Metric definition

Write definitions so two analysts compute the same number.

```markdown
### Metric: qualified lead
Numerator:    contacts created in CRM with lifecycle stage = MQL or SQL
Denominator:  — (count)
Window:       attributed to the campaign start date through 90 days after
Exclusions:   internal domains, agency IPs, existing customers, duplicates
Source:       CRM, not the ad platform
Owner:        [name]
Caveat:       qualification is a human judgement; audit 20 records monthly
```

Rules:

- Name the source system. "Analytics" is not a source.
- State exclusions. Most disagreements between teams are exclusion disagreements.
- State the window. A 7-day window and a 90-day window produce different winners.
- State who owns the definition, because definitions drift.

## Event taxonomy

Events outlive campaigns, so name them for the action, not the campaign.

| Pattern | Example | Avoid |
|---|---|---|
| `object_action` | `trial_started`, `invoice_exported` | `campaign_a_click` |
| Snake case, lower case | `checkout_completed` | `CheckoutCompleted` |
| No version numbers in the name | `signup_completed` | `signup_v2` |
| One event per meaningful action | `demo_requested` | `click` |

| Field | Purpose |
|---|---|
| `event_name` | What happened |
| `occurred_at` | When, in UTC |
| `user_id` / `anonymous_id` | Who, respecting consent |
| `source`, `medium`, `campaign` | UTM, normalised at capture |
| `value`, `currency` | Revenue where applicable |
| `plan`, `tier` | Segmentation without a join |

## UTM conventions

```
utm_source      platform or publication      google, linkedin, newsletter
utm_medium      channel type                 cpc, social, email, referral
utm_campaign    campaign name                launch-q1-2027
utm_content     creative variant             proof-hook-v2
utm_term        keyword, for paid search     invoice-reconciliation
```

Rules:

- Lower case, hyphenated. `LinkedIn` and `linkedin` are two sources.
- Never put PII in a parameter. It ends up in referrers and logs.
- One owner for the convention, documented where campaign builders can see it.
- Renaming a source breaks historical comparison; add, do not rename.

## Tracking QA

Run before launch and after any site change.

| Check | Method | Fail looks like |
|---|---|---|
| Event fires once | Debug view, one conversion | Two hits per action |
| Correct value | Compare a test purchase with the order total | Value is 0 or doubled |
| Correct attribution source | Click a tagged link, inspect the session | `(direct)` instead of the campaign |
| Consent respected | Reject consent, verify no marketing cookies | Tags fire regardless |
| Cross-domain | Complete a flow across two domains | Session splits, source lost |
| Mobile and desktop | Test both | Mobile events missing |

## Data quality

| Issue | Effect | Response |
|---|---|---|
| Duplicate events | Reported conversions inflated | Deduplicate by event ID |
| Bot traffic | CTR and sessions inflated | Filter known bots, verify with a sample |
| Missing consent state | Non-compliant tracking | Fix at capture, not in reporting |
| Timezone mismatch | Daily reports disagree | Standardise on UTC |
| Currency mixing | ROAS meaningless | Convert at a stated rate and date |

## The plan document

```markdown
### Measurement plan — [campaign]
Decision:      [what this changes]
Primary:       [metric, definition, source]
Guardrail:     [metric that must not degrade]
Diagnostics:   [funnel steps, segments]
Events:        [list with owners]
Attribution:   [model, window, why]
Reconciliation:[platform vs analytics vs CRM, expected gap]
Cadence:       [daily / weekly / post-campaign]
Owner:         [name]
Known limits:  [consent, identity, sample]
```
