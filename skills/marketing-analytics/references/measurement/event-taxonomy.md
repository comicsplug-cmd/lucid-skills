# Event Taxonomy

## Events outlive campaigns

A campaign name in an event name is a bug with a launch date. Name the action.

| Pattern | Example | Avoid |
|---|---|---|
| `object_action` | `trial_started`, `invoice_exported` | `campaign_q1_click` |
| snake_case | `checkout_completed` | `CheckoutCompleted` |
| No versions | `signup_completed` | `signup_v2` |
| One event per action | `demo_requested` | `click` |

## The core set

Every funnel needs roughly these, and little else.

| Stage | Event | Properties |
|---|---|---|
| Acquisition | `page_viewed` | `path`, `referrer`, `utm_*` |
| | `signup_started` | `method` |
| | `signup_completed` | `method`, `plan` |
| Activation | `first_value_reached` | `minutes_since_signup` |
| | `integration_connected` | `provider` |
| Engagement | `feature_used` | `feature`, `surface` |
| Conversion | `trial_started` | `plan`, `trial_days` |
| | `subscription_started` | `plan`, `mrr`, `currency` |
| Retention | `subscription_renewed` | `plan`, `period` |
| | `subscription_cancelled` | `reason`, `tenure_days` |

`first_value_reached` is the one most teams omit, and the one that predicts retention.

## Properties

| Property | Type | Rule |
|---|---|---|
| `event_id` | uuid | Required for deduplication |
| `occurred_at` | ISO 8601 UTC | Never local time |
| `user_id` | string | Required when known |
| `anonymous_id` | string | Required before login |
| `source` / `medium` / `campaign` | string | Normalised at capture |
| `value` / `currency` | number / ISO 4217 | Required for revenue events |
| `plan` / `tier` | string | Avoids a join for segmentation |

Never put PII in properties. Email addresses end up in logs, referrers, and ad platforms.

## Naming governance

| Rule | Reason |
|---|---|
| One registry file, versioned | Two definitions of `signup` produce two numbers |
| Owner per event | An event nobody owns drifts |
| Deprecate, do not rename | Renaming breaks history |
| Additive changes only | Consumers ignore unknown properties |
| Review quarterly | Events accumulate; unused ones cost money |

## Common mistakes

| Mistake | Effect |
|---|---|
| Tracking clicks instead of outcomes | Optimises for noise |
| Duplicate firing | Doubles reported conversions |
| Client-side only for revenue | Ad blockers and consent remove 10–30% |
| One event for many actions | Cannot segment later |
| No `event_id` | Cannot deduplicate retries |
| Timestamps in local time | Daily reports disagree |

## The registry

```yaml
signup_completed:
  owner: backend-engineering
  description: Account created and email verified.
  properties: [method, plan]
  deprecated: false
  since: 2026-11-01
```

If it is not in the registry, it does not exist — and a dashboard built on it is a guess with a chart.
