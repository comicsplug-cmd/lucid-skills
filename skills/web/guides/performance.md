---
id: performance
component: performance
domain: web
summary: Move the three metrics that users feel, measured in the field rather than the lab.
load_when: A page feels slow, a bundle grows, or a metric regresses after a release — "the site is slow".
bends_when: the metric is already good and the page still feels slow — the field data is an average across devices, and the slow device is the complaint
sources: [webdev, mdn, baseline, addy-osmani, philip-walton]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**The metric is the 75th percentile of real sessions.** A local Lighthouse run on a warm cache measures a machine no visitor has, so it is a debugging aid rather than the thing being reported. → Measure the field first and treat lab scores as a way to reproduce, not to claim.

**Each of the three metrics usually has one cause.** LCP is one element arriving late, INP is one handler doing too much synchronously, CLS is one element with no reserved space; hunting "performance" broadly finds none of them. → Identify the specific element or handler before applying a fix.

**An aggregate can be healthy while a device in the tail is not.** A good p75 averages over devices and connections, so the slow device generating the complaint hides inside the remaining quarter. → Split field data by device class and connection before concluding the page is fast.

**A budget enforced in CI is the only one that holds.** A target in a wiki is renegotiated with every release, while a kilobyte limit that fails the build is enforced without a meeting. → Set a per-route budget and fail the build on regression.

## What good looks like

Core Web Vitals at the 75th percentile of real users: LCP ≤ 2.5s, INP ≤ 200ms, CLS ≤ 0.1. Field data,
not a local Lighthouse score.

## How to

1. Measure the field first. Lab scores are a debugging aid; the metric is the 75th percentile of real
   sessions.
2. Fix in order of user impact:

   | Metric | Threshold | The usual cause | The usual fix |
   |---|---|---|---|
   | LCP | ≤ 2.5s | A hero image or a render-blocking font/script | Preload the image, `fetchpriority="high"`, self-host the font |
   | INP | ≤ 200ms | A long task on the main thread | Break work up, defer non-critical JS, yield to input |
   | CLS | ≤ 0.1 | Late-loading media without dimensions, injected banners | Set width/height, reserve space |

3. LCP is usually one element. Find it, then make that one element arrive sooner — the table's fixes,
   applied to it.
4. INP is usually one handler doing too much synchronously: ship less JavaScript, split what remains.
5. CLS is almost always an element with no dimensions — see the table.
6. Set a budget and enforce it in CI — kilobytes per route.

## Worked example

```html
<!-- shifts: the browser learns the height only after the image arrives -->
<img src="hero.avif" alt="">

<!-- stable: space is reserved before the bytes arrive -->
<img src="hero.avif" alt="" width="1200" height="630" fetchpriority="high">
```

## Variations

- **A slow LCP that is not an image** — a client-rendered page where the LCP element only exists after
  hydration. The fix is the rendering strategy, not the image.
- **INP regressions from third parties** — tag managers and chat widgets own the main thread. Load them
  after interaction, or measure with them blocked to confirm the cause.
- **`content-visibility: auto`** for long pages with off-screen sections. Cheap win, and it can break
  find-in-page and scroll anchoring — test both.
- **Mobile-first measurement** — desktop lab numbers flatter everything; a 4× CPU throttle on slow 4G
  is the honest baseline.

## Where this bends

Assumes the metric reflects the experience. Field data averages across devices, so a good p75 with a slow
device in the tail is the complaint, and the aggregate is why it goes unfixed. `philip-walton`

## Signals you got it wrong

- Lighthouse 98 locally, LCP 4.2s in the field — the lab measured a warm cache on a fast machine.
- A "performance release" with no before/after field data — the improvement is a hypothesis.
- CLS from a banner inserted above the fold — reserved space was never allocated for it.
- INP blamed on the network when the trace shows a 400ms synchronous handler.
- Every image lazy-loaded, including the LCP image — lazy loading the hero delays the metric it was
  meant to improve.
