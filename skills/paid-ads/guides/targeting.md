---
id: targeting
component: targeting
domain: paid-ads
summary: Give the platform a clear signal and enough room to find the people who act.
load_when: Choosing audiences, or a campaign is not spending and not delivering — "my ads go to the wrong people".
bends_when: there is no conversion history yet — broad targeting has nothing to lookalike from and spends the learning budget on the wrong people
sources: [meta-ads, meta-auction, foxwell]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**Targeting is a hypothesis until buyers prove it.** A persona document describes who you imagined, not who converted, so it is a guess with the authority of a spec. → Justify the audience from the people who actually bought.

**The optimiser needs room to find the signal.** Over-constraining the audience removes the variation it uses to learn who acts. → Start broad with automated placements before narrowing.

**An audience with no seed has nothing to expand from.** A new account has no conversions, so a lookalike or broad strategy learns from an empty signal. → Spend the first budget buying the seed audience.

**Exclusions protect the meaning of the result.** Existing customers and recent converters appear as conversions the campaign did not create, flattering the channel. → Exclude them deliberately.

## What good looks like

Audience definition follows the economics of the offer, not a guess about who the buyer looks like.
Broad targeting with good creative is tested before narrow targeting, and exclusions are explicit.

## How to

1. **Start broad with automated placements.** Meta's own guidance recommends Advantage+ placements and
   notes that most ads perform best with an audience in the 2–10 million range. The platform's auction
   optimises delivery; over-constraining it removes the information it needs.
2. **Target the problem, not the persona.** A customer list and a job-based interest beat a demographic
   guess. If the targeting list cannot be justified from who bought, it is a hypothesis.
3. **Exclude deliberately.** Existing customers, employees, and people who just converted. Without
   exclusions, the campaign reports conversions it did not create.
4. **Separate intent from reach.** Search captures someone already looking; social creates the memory
   that makes them look later. Using one audience definition for both wastes one of them.
5. **Give it seven days.** Meta's guidance is that an ad needs about seven days and enough budget for
   the system to optimise. Checking after twelve hours and replacing the ad resets the learning.
6. **Test one targeting change at a time.** Broad versus customer list is a test. Broad plus new
   creative plus a new bid strategy is a story with no answer.

## Worked example

```
Offer    B2B close-management tool, £600/year
Test     A: broad, Advantage+ placements, job-title-free
         B: customer list + 1% lookalike, same creative

After 7 days
  A  £41 CPA, 2.1% conversion rate
  B  £29 CPA, 3.0% conversion rate

Conclusion: the customer signal helps. Keep B; keep the broad set
running at a smaller budget, since it finds new segments that a
lookalike cannot.
```

Both sets kept the creative fixed, so the difference is attributable to the audience.

## Variations

- **Search** — intent is expressed by the query, not the demographic. Match types and negative keywords
  are the targeting surface.
- **Retargeting** — a small, high-intent audience; frequency matters more than reach. Cap it and watch
  the complaint rate.
- **Regulated categories** — platform restrictions can forbid targeting by health, finance status, or
  age. Check the policy before designing the test.
- **Small markets** — the 2–10 million guidance cannot be met. Broaden geography rather than shrinking
  the creative set, or accept a noisier signal.

## Where this bends

Assumes a signal to hand over. A new account has no conversions, so broad targeting learns from nothing; the
first spend has to buy the seed audience the algorithm later expands from. `meta-ads`

## Signals you got it wrong

- The audience was built from a persona document nobody validated.
- Existing customers are in the prospecting audience.
- Campaigns were replaced before seven days.
- The test changed audience and creative together.
