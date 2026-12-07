---
id: performance
component: performance
domain: web
summary: Move the three metrics that users feel, measured in the field rather than the lab.
load_when: A page feels slow, a bundle grows, or a metric regresses after a release — "the site is slow".
sources: [webdev, mdn, baseline]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## What good looks like

Core Web Vitals at the 75th percentile of real users: LCP ≤ 2.5s, INP ≤ 200ms, CLS ≤ 0.1. Field data,
not a local Lighthouse score.

## How to

1. Measure the field first. Lab scores are a debugging aid; the metric that matters is the 75th
   percentile of real sessions, because that is what a slow device on a slow network experiences.
2. Fix in order of user impact:

   | Metric | Threshold | The usual cause | The usual fix |
   |---|---|---|---|
   | LCP | ≤ 2.5s | A hero image or a render-blocking font/script | Preload the image, `fetchpriority="high"`, self-host the font |
   | INP | ≤ 200ms | A long task on the main thread | Break work up, defer non-critical JS, yield to input |
   | CLS | ≤ 0.1 | Late-loading media without dimensions, injected banners | Set width/height, reserve space |

3. LCP is usually one element. Find it, then make it arrive sooner — preload, compress, serve at the
   right size, and stop it waiting behind JavaScript.
4. INP is usually one handler doing too much synchronously. Ship less JavaScript, and split what remains.
5. CLS is almost always reserved space: an `<img>` with no dimensions, an ad slot, a cookie banner
   inserted above content.
6. Set a budget and enforce it in CI — kilobytes per route, not "be careful".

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
- **Mobile-first measurement** because desktop lab numbers flatter everything. A 4× CPU throttle and a
  slow 4G profile are the honest baseline.

## Signals you got it wrong

- Lighthouse 98 locally, LCP 4.2s in the field — the lab measured a warm cache on a fast machine.
- A "performance release" with no before/after field data — the improvement is a hypothesis.
- CLS from a banner inserted above the fold — reserved space was never allocated for it.
- INP blamed on the network when the trace shows a 400ms synchronous handler.
- Every image lazy-loaded, including the LCP image — lazy loading the hero delays the metric it was
  meant to improve.
