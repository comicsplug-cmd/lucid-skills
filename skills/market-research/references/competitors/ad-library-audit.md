# Ad Library Audit

## What a public ad library can tell you

Platform ad libraries (Meta, Google, TikTok, LinkedIn) are public archives of **what is running**. They
are evidence of activity and message, never of performance.

| Can establish | Cannot establish |
|---|---|
| Who advertises, where, in what volume | Whether any ad is profitable |
| Format mix and production cadence | Budget or spend |
| How often the hook changes | Targeting |
| Which landing pages receive traffic | Conversion rates |
| Longevity of a specific creative | Why it was retired |

## Method

1. **Fix the window.** "Active ads, UK, last 30 days" — record the date and geography. A count without
   both is meaningless.
2. **Define the advertiser set.** Direct competitors, adjacent categories, and one category leader for
   contrast.
3. **Capture per advertiser:** active ad count, format mix, longest-running ad, distinct hooks, landing
   destinations.
4. **Screenshot the five most-repeated creatives.** A message repeated is a message they believe works.
5. **Note the rotation rate.** Compare this week's set with four weeks ago; a high rotation suggests
   fatigue or a testing culture.

## What to extract

| Signal | Read | Caution |
|---|---|---|
| Many active ads, many variants | Testing culture, budget confidence | Also produced by agencies billing by asset |
| One ad running for months | Their control | Longevity can mean neglect |
| Hooks repeating across formats | Their proven message | It may be proven only for their audience |
| Landing page changes | Funnel iteration | Seasonal promotions look like strategy |
| Testimonials and proof types | What their buyers doubt | Their doubts may differ from yours |
| Offer framing (trial, demo, discount) | Sales motion | Discounts can signal weakness |

## Positioning from the library

Build a grid: **what they claim** × **how they prove it**. Empty cells are candidates — and also the
places where a claim is hard to substantiate, which is why nobody occupies them.

## Compliance and ethics

- Use public libraries only; do not scrape logged-in surfaces or bypass access controls.
- Do not reuse a competitor's creative, music, or footage. Reference it, do not reproduce it.
- Do not present an inference ("they are scaling") as a fact.
- Record the access date; libraries expire old ads, so a finding cannot be re-verified later.

## Output

```markdown
### Ad library audit — [category], [geo], [date]
Advertisers: 6 · Active ads: 41 · Window: 30 days
| Advertiser | Ads | Formats | Longest running | Dominant hook | Destination |
|---|---|---|---|---|---|
| A | 14 | static, 9:16 | 62 days | "close in a day" | /pricing |
| B | 9 | static | 21 days | "free for 30 days" | /trial |
Unclaimed angles: audit trail, multi-entity close.
Caveat: activity, not performance. No spend or conversion data is observable.
```
