# Platform Policy

## Policy is a live dependency

Ad policies, restricted categories, and creative specifications change without notice. A rule remembered
from last year is not a rule.

Before any build:

1. Open the platform's current policy page for the relevant category.
2. Record the URL and the date checked in the build sheet.
3. Check the specific format specification (dimensions, duration, text ratio, file limits).
4. Check the landing page against the same policy — the destination is reviewed too.

## Pre-check list

| Area | Check | Typical rejection |
|---|---|---|
| Claims | Every claim substantiated and current | "Best", "#1", "guaranteed" without evidence |
| Before/after | Not used for health, beauty, or weight | Implied transformation |
| Personal attributes | No implication about a person's condition | "Are you overweight?" |
| Price and offer | Real, current, conditions stated | Struck-through price never charged |
| Urgency | Deadline is real | Permanent countdown |
| Imagery | No shocking, violent, or sexualised content | Graphic medical imagery |
| Text in image | Within the format's limit, if one applies | Text-heavy creative |
| Landing match | Destination delivers the ad's promise | Bait-and-switch |
| Tracking | Event fires once, on the correct action | Duplicate pixel |
| Data | No sensitive-attribute targeting | Health or ethnicity inference |

## Restricted categories

Health, finance, employment, housing, credit, alcohol, gambling, politics, and children's products carry
additional requirements that vary by country and platform.

For these:

- confirm the advertiser is authorised for the category where the platform requires it;
- state the jurisdictions;
- mark creative `REQUIRES LEGAL REVIEW` before publication;
- expect manual review delays, and plan the launch date accordingly.

An agent may draft. It does not clear a regulated ad.

## Rejection handling

| Step | Action |
|---|---|
| 1 | Read the stated reason, not the summary |
| 2 | Identify whether it is content, destination, account, or category |
| 3 | Fix the cause, not the wording that triggered detection |
| 4 | Resubmit once, with the change documented |
| 5 | If rejected again, escalate to the platform's review channel; do not iterate blindly |

Repeated resubmission of unchanged creative damages the account's standing.

## Disclosure requirements

- Paid partnership labels on creator content, set through the platform's own tool where one exists.
- Sponsored content marked as such where the format allows.
- Synthetic media disclosed where required by platform rules or law.
- Affiliate or referral relationships disclosed before the click.

See `standards/claims-and-disclosure.md` §4. Platform tools do not replace the legal obligation.

## Account and access hygiene

| Risk | Control |
|---|---|
| Shared logins | Named users, role-based access, MFA |
| Agency access left after contract end | Quarterly access review |
| Payment method on a personal card | Business payment method, with a documented owner |
| Bulk edits by script | Dry run, then a capped change, then read-back |
| Test accounts in production | Separate account or a clearly named campaign |

Credentials belong in the platform's own access system, never in a document, a prompt, or a repository.
See `standards/security-baseline.md`.

## When policy and performance conflict

They will. A creative that performs well may sit close to a policy line.

The resolution is not "test whether it gets approved". It is: if the claim cannot be substantiated, it
does not run, regardless of its return. Approval is not permission.
