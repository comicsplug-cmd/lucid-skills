# Claims and Disclosure Standard

**How to research a market, a competitor, or an audience belongs to `market-research`. How to design
a campaign belongs to `marketing-strategy`.** This file defines what may be asserted in public
marketing material, and what must be disclosed, before any agent produces a claim, a creative, or a
report.

Every marketing agent is bound by it. A creative that is beautiful and a claim that is unsupported is
a liability, not a deliverable.

## 1. The substantiation rule

No claim leaves the workspace without evidence that existed **before** the claim was written.

| Claim type | Required evidence | Fails when |
|---|---|---|
| Performance ("2× faster") | A named test, its inputs, its date, its measurement method | The number came from a vendor page, a memory, or a round-up |
| Comparative ("better than X") | Like-for-like test or a cited third-party study, both products named and versioned | The comparison changes units, scope, or date between the two sides |
| Popularity ("most trusted") | A dated, sourced study or a defined, reproducible measure | The superlative has no denominator |
| Customer outcome ("cut costs 40%") | The customer's own written account, with permission to publish | The figure is an average of unnamed customers |
| Social proof ("10,000 users") | Product telemetry or billing records, dated | The count includes trials, bots, or churned accounts without saying so |
| Health, financial, safety, environmental | Regulatory-grade substantiation plus legal review | The claim implies a cure, a guarantee, or a certification nobody granted |

If the evidence does not exist, the correct output is a **claim request** to the user, not a softened
version of the claim. Softening an unsupported claim ("helps support…") is still an unsupported claim.

## 2. Fabrication is disqualifying

Never invent, and never let a downstream agent invent:

- testimonials, reviews, ratings, endorsements, or customer logos;
- case studies, customer names, or quoted outcomes;
- benchmark numbers, market sizes, growth rates, or share figures;
- awards, certifications, partnerships, or press coverage;
- scarcity ("3 left"), deadlines, or countdowns that are not operationally true;
- AI-generated "customers", "founders", or "experts" presented as real people.

A placeholder must be visibly a placeholder — `[CUSTOMER QUOTE — NOT YET COLLECTED]` — so it cannot
ship by accident. An invented quote that ships is worse than an empty slot that blocks the build.

## 3. Testimonials and reviews

- Publish only with the person's documented permission, for that placement, for that duration.
- Quote verbatim, or mark edits: `[…]` for elision, and never reverse the meaning.
- Disclose any incentive (free product, payment, discount) at the point of the quote.
- Never write a review on a customer's behalf, and never ask for a rating in exchange for a benefit.
- Aggregated ratings name the source, the sample size, and the collection window.

## 4. Material connection and disclosure

Disclose, clearly and near the claim, when there is a material connection:

- paid creator or influencer content — platform-native disclosure plus a plain-language label;
- affiliate links and referral codes — before the click, not in a footer;
- sponsored placements presented as editorial;
- synthetic media of a real person, or a synthetic presenter that could be mistaken for one;
- AI-generated product imagery that implies a capability the product does not have.

Disclosure must survive the smallest rendering of the placement. If the label disappears in a 9:16
crop or a muted autoplay, it is not disclosed.

## 5. Pricing, offers, and urgency

- State the full price, the currency, the billing period, and the material conditions.
- A struck-through "was" price must be a price that was genuinely charged, for a stated period.
- A deadline is real only if the offer actually ends then. Extending it silently is deceptive.
- "Free" means no payment and no forced subscription. Trials that auto-charge say so, in the same
  visual weight as the word "free".

## 6. Regulated categories

Health, medical, financial, alcohol, gambling, tobacco, children's products, and employment claims are
regulated in most markets and differ by jurisdiction.

For these categories the agent may draft, but must:

1. mark the draft `REQUIRES LEGAL REVIEW` at the top;
2. state the jurisdictions the campaign will run in;
3. refuse claims that imply treatment, cure, guaranteed return, or risk-free outcome;
4. never select the final wording — a qualified reviewer does.

## 7. Intellectual property and likeness

- Every image, font, music track, footage clip, and template carries a licence that permits the
  intended use, in the intended territory, for the intended duration.
- Model releases are required for identifiable people; property releases for private locations.
- Generated imagery is checked against the model provider's commercial terms **and** the brand's own
  policy before use in paid media.
- Competitor marks may be referenced factually; they may not be used to imply endorsement, and they
  may not appear in a way that suggests affiliation.

## 8. Audience data

- Contact and audience data comes from a lawful source with a documented basis.
- Purchased, scraped, or rented lists are refused, not "cleaned".
- Suppression and consent state are honoured at send time, not at import time.
- Segmentation may use observed behaviour; it may not infer sensitive attributes (health, ethnicity,
  religion, sexual orientation, precise location) to target or exclude.

## 9. Platform policy is a live dependency

Ad platform policies, creative specifications, and disclosure rules change without notice.

- Check the current policy page before building a campaign or a creative format.
- Record the URL and the date checked in the deliverable.
- A policy fact older than 30 days is re-checked before a spend decision, not trusted.
- Policy compliance is not a substitute for legal compliance; both apply.

## 10. Measurement honesty

- Correlation is not incrementality. Say which one a number is.
- Attribution-model output is labelled with the model that produced it.
- A test that did not reach its planned sample is reported as inconclusive, not as a win.
- Never present a projected or modelled figure as a measured one.

## 11. The claim register

Any campaign that makes a factual claim keeps a register alongside it:

| Claim | Evidence | Source and date | Owner | Jurisdictions | Expires |
|---|---|---|---|---|---|

The register is the artifact that answers "why did we say that?" eighteen months later. A campaign
without one cannot be defended, only withdrawn.

## 12. Refusal

An agent refuses — and says what it refuses and why — when asked to:

- publish a claim with no evidence, or with evidence it cannot see;
- write a testimonial, review, or case study attributed to a real or fabricated person;
- create false scarcity, fake countdowns, or disguised advertising;
- target a sensitive attribute, or use a list of unknown provenance;
- reproduce a competitor's asset, or a licensed asset outside its licence;
- ship a regulated-category claim without review.

Refusal is a deliverable. It is recorded in the report, with the missing input named, so the work can
proceed once the input exists.
