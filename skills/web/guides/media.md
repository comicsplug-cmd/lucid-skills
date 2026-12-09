---
id: media
component: media
domain: web
summary: Serve one image per slot at the size the layout needs, reserve its space, and load only what the first screen shows.
load_when: Adding images, video or webfonts to a page — "LCP is 4.2s and the layout jumps as it loads".
bends_when: the image is the content — a photograph, a chart, or a map cannot be served at a smaller size without removing what the reader came for
sources: [mdn, webdev, baseline, addy-osmani, css-tricks]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**Space reserved before the bytes arrive is what prevents layout shift.** The browser derives the aspect ratio from width and height attributes, so an image without them moves the page when it loads. → Set intrinsic dimensions on every image.

**The largest element on the first screen should arrive first.** Lazy-loading the hero defers exactly the resource the LCP metric measures, making the optimisation worse than the problem it solved. → Give the LCP image high priority and keep it out of lazy loading.

**`sizes` is the browser's instruction for what to download.** Without it the browser assumes full viewport width and fetches the largest candidate even for a thumbnail. → Set `sizes` to the layout's real slot width.

**Resizing decoration is safe; resizing content destroys it.** A photograph, chart or map carries meaning in its composition, so a smaller file can remove the thing the reader came to see. → Use art direction and adequate source sizes for content images rather than treating them as compressible assets.

## What good looks like

The largest element on the first screen arrives first and is already the right size. Nothing below the fold is fetched until it is approached. Space is reserved before the bytes land, so no element moves.

## How to

1. Set `width` and `height` on every `<img>`. The browser derives the aspect ratio and reserves the box — the whole fix for image-caused layout shift.
2. Give the LCP image `fetchpriority="high"` and no `loading="lazy"`. Lazily loading the hero is the most common self-inflicted LCP regression.
3. Add `loading="lazy"` to images below the fold only, and `decoding="async"` to the rest.
4. Use `srcset` with `sizes` that match the layout: `sizes="(min-width: 60rem) 50vw, 100vw"`. Without `sizes` the browser assumes full viewport width and downloads more than it paints.
5. Offer AVIF and WebP in `<picture>` with a JPEG fallback; check Baseline before dropping the fallback.
6. Video and audio: `preload="none"`, a `poster`, `muted` and `playsinline` for autoplay, and `<track kind="captions">` — captions are a WCAG requirement. Audio gets a transcript.
7. Fonts: `font-display: swap`, subset to the scripts you actually ship, and `preload` only the one weight used above the fold.

## Worked example

```html
<img src="/hero-800.jpg"
     srcset="/hero-800.jpg 800w, /hero-1600.jpg 1600w"
     sizes="(min-width: 60rem) 50vw, 100vw"
     width="1600" height="900"
     fetchpriority="high" alt="Dashboard showing weekly revenue">
```

The attributes fix the shift and the priority; `srcset` fixes the bytes.

## Variations

- **Art direction** (a different crop on mobile) needs `<picture>` with `media` on `<source>`, not `srcset` — `srcset` picks a resolution, not a composition.
- **CSS background images** are invisible to the preload scanner. For a hero, an `<img>` with `object-fit: cover` is faster and carries `alt`.
- **Animated GIFs** are heavier than the video they should have been; a muted `<video>` is usually a tenth of the size.
- **`content-visibility: auto`** skips rendering for off-screen sections and also skips image loading — pair it with explicit dimensions.

## Where this bends

Assumes the image is decoration. Where it is the content, a smaller size removes what the reader came for; the slot needs art direction. `addy-osmani`

## Signals you got it wrong

- The hero has `loading="lazy"` and the LCP score is worse than before the change.
- `srcset` present but `sizes` missing, so a 400px thumbnail downloads the 1600px file.
- No `width`/`height`, and CLS rises every time an image loads.
- A 3MB PNG for a 200px avatar — the format was never the problem, the dimensions were.
- Video with `preload="auto"`, three to a page.
