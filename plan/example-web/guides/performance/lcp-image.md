---
id: performance/lcp-image
title: Make the largest element arrive first
description: Give the LCP image priority, the right bytes, and reserved space.
category: performance
principles: [Largest Element, Reserved Space, Sizes Attribute, Thresholds]
baseline: "fetchpriority Baseline 2023 · srcset/sizes and width/height Widely available"
updated: 2026-12-15
---

# Make the largest element arrive first

Largest Contentful Paint is the render time of the largest image, text block, or video visible
in the viewport. When that element is an image, most of the delay comes from four places: the
server (TTFB), discovery (when the preload scanner finds it), download, and render. Fix them
in that order.

## When to use

- The page has a hero, product, or lead image that is the LCP element.
- Field p75 LCP is above 2.5 s, or the image causes layout shift.
- Not for: images below the fold — those should be `loading="lazy"` and `decoding="async"`.

## Do this

1. **Find the LCP element** before changing anything. DevTools → Performance: the LCP marker
   names the element. Lighthouse: "Largest Contentful Paint element". If field data exists,
   trust the field.
2. **Render it as `<img>` in the HTML**, not as a CSS `background-image` and not injected by
   JavaScript — the preload scanner only sees HTML.
3. **Give it `fetchpriority="high"`** and never `loading="lazy"`.
4. **Serve the right bytes**: AVIF or WebP with `srcset` + `sizes` describing the real layout
   slot. A wrong `sizes` makes the browser choose the wrong candidate.
5. **Reserve its space**: `width` and `height` (or `aspect-ratio`) so nothing shifts when it
   lands.

```html
<img
  src="/hero-800.avif"
  srcset="/hero-480.avif 480w, /hero-800.avif 800w, /hero-1200.avif 1200w"
  sizes="(min-width: 60rem) 60rem, 100vw"
  width="1200" height="675"
  fetchpriority="high"
  alt="Team reviewing the launch dashboard">
```

6. **If the image is discovered late** (CSS background, injected by a script), preload it. Do
   not also preload an image that is already an `<img>` in the HTML — that fetches it twice.

```html
<link rel="preload" as="image"
      imagesrcset="/hero-480.avif 480w, /hero-800.avif 800w, /hero-1200.avif 1200w"
      imagesizes="(min-width: 60rem) 60rem, 100vw"
      fetchpriority="high">
```

7. **If the LCP element is a heading**, the font is the LCP resource: preload the exact weight
   and subset, `font-display: swap`, and match the fallback metrics (`size-adjust`,
   `ascent-override`) so the swap does not shift layout.

```html
<link rel="preload" href="/fonts/brand-700.woff2" as="font" type="font/woff2" crossorigin>
```

## Pitfalls

- `loading="lazy"` on the LCP image delays discovery until layout — a classic LCP regression.
- A CSS background hero is invisible to the preload scanner.
- Preloading an image that is already in the HTML double-fetches it.
- Omitting `sizes` (or lying in it) makes `srcset` pick the wrong candidate.
- No `width`/`height` on the image is a CLS bug even when LCP is fine.
- Optimizing the image while TTFB or render-blocking CSS is the real delay — read the LCP
  breakdown first.

## Verify

- [ ] DevTools Performance: the LCP marker is the intended image, not a heading or a background.
- [ ] Network panel: the image is High priority and is not lazy-loaded.
- [ ] Lighthouse mobile: LCP under 2.5 s; no "LCP image was lazily loaded" or preload warnings.
- [ ] Throttled to Slow 4G: the image box does not move when the image lands (CLS 0).
- [ ] `srcset` picks a sensible candidate at 360 px, 768 px, and 1440 px viewport widths.
- [ ] Field: p75 LCP under 2.5 s in CrUX/PSI — lab runs reproduce, field data is the claim.

## Sources

- [web.dev: Optimize LCP](../../sources/standards/webdev-lcp.md)
- [web.dev: Largest Contentful Paint](https://web.dev/articles/lcp)
- [MDN: `fetchpriority`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/fetchpriority)
