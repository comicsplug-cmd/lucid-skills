---
id: retargeting
component: retargeting
domain: paid-ads
summary: Keep pools small and recent, exclude converters on the day they convert, and cap frequency before the audience tires.
load_when: Retargeting is a large share of spend, or ROAS is falling — "we retarget everyone who ever visited".
bends_when: traffic is too low to keep a pool both small and recent — frequency climbs because the audience cannot refresh, and the cap spends the budget
sources: [meta-ads, google-ads, meta-auction, theperformers, foxwell]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A pool without a stage has no message.** A year of all visitors puts someone who browsed and someone who abandoned checkout in the same ad, so neither gets the argument they need. → Define pools by recency and intent.

**A converter in the pool is spend against a decision already made.** The purchase happened, so further impressions can only annoy or confuse. → Exclude converters on the day they convert.

**The first impressions do the work; the rest buy patience.** Marginal return falls with frequency, so an uncapped pool spends the budget repeating the message to people who already declined. → Cap frequency and check the marginal return.

**Saturation appears before ROAS does.** Frequency rises and click-through falls while conversions hold flat, so the signal is available earlier than the revenue number. → Watch frequency as the leading indicator.

## What good looks like

Audiences are small, recent and defined by intent. Anyone who converts leaves the pool immediately. Frequency is capped per person per week, and the message matches the stage that put them in the pool.

## How to

1. Build pools by recency and intent: viewed a product in 7 days, started checkout in 3 days, visited pricing in 14 days. A 180-day "all visitors" pool is a budget with no message attached.
2. Exclude converters immediately and permanently. Retargeting someone who already bought is the most visible waste in an account and the easiest to remove.
3. Cap frequency per user per week and check the marginal return. The first few impressions do the work; the next thirty cost money and patience.
4. Match message to stage: the viewed product for browsers, a comparison for cart abandoners, proof and objection handling for pricing-page visitors.
5. Feed dynamic creative from the same catalogue as the shopping feed, so the price in the ad matches the price on the landing page.
6. Watch for saturation: frequency rising, CTR falling, conversions flat. That is the signal to widen the pool or stop, and it arrives before ROAS does.
7. Respect consent and category restrictions. Health, finance and employment have their own rules, and a lookalike built on a restricted pool inherits the problem.

## Worked example

```
pool              window   message
product view      7d       same product, price, reviews
cart abandon      3d       comparison + shipping promise
pricing page      14d      case study + guarantee
converters        excluded permanently
```

## Variations

- **Lookalikes from a purchaser pool** usually outperform broad targeting; they need a pool of at least a few hundred to be stable.
- **Dynamic product ads** need the catalogue feed and a working pixel; without both they show the wrong item at the wrong price.
- **Sequential retargeting** (three messages in a fixed order) needs a frequency cap and a defined end, or it becomes nagging.
- **First-party data** retargeting is more durable than cookie-based pools as third-party cookies are withdrawn.

## Where this bends

Assumes the pool refreshes. On a low-traffic site it cannot be both small and recent, so frequency climbs and
the cap that protects the audience spends the whole budget. `meta-auction`

## Signals you got it wrong

- Everyone who visited in the last year, in one pool.
- Converters still in the audience a week after purchase.
- Frequency above ten per week, and a rising cost per acquisition nobody attributes to it.
- The same creative for a browser and a cart abandoner.
- Retargeting spend larger than prospecting, with no incremental lift measured.
