# Performance and Security

## Core Web Vitals

| Metric | Measures | Good | What actually moves it |
|---|---|---|---|
| **LCP** | When the main content is visible | ≤ 2.5s | Server response, render-blocking resources, image size and priority |
| **INP** | Responsiveness to interaction | ≤ 200ms | Long tasks on the main thread, oversized JS, heavy event handlers |
| **CLS** | Visual stability | ≤ 0.1 | Unsized images, late-injected banners, font swap, ads |

### LCP

1. Find the element. Usually the hero image or the H1 — measure, do not guess.
2. Give it `fetchpriority="high"` and remove `loading="lazy"` from it. Lazy-loading the LCP image is
   the most common self-inflicted LCP regression.
3. Serve it at the right size, in a modern format, with `srcset`.
4. Remove render-blocking CSS and JS from the critical path; inline the critical CSS if the page is
   small.
5. Check TTFB. A 1.5s server response cannot produce a 2.5s LCP.

### INP

1. Break long tasks: yield to the main thread between chunks of work.
2. Ship less JavaScript. This is the lever with the largest effect and the least glamour.
3. Move work off the main thread: Web Workers for parsing and computation.
4. Avoid layout thrash: batch reads, then writes.
5. Debounce input handlers, but never so much that the UI feels dead.

### CLS

1. `width`/`height` or `aspect-ratio` on every image and video.
2. Reserve space for anything injected after load: banners, cookie bars, ad slots.
3. Fonts: `font-display: swap` plus a metric-matched fallback (`size-adjust`, `ascent-override`) so
   the swap does not reflow.
4. Never insert content above existing content. Append below, or overlay.

## Assets

- **Images**: AVIF or WebP with a JPEG fallback; `srcset` and `sizes` matched to real layout widths;
  lazy below the fold; `decoding="async"`.
- **Fonts**: subset to the characters used; self-host to avoid a third-party connection; preload only
  the one face used above the fold.
- **JS**: route-level splitting; check the bundle for a library imported for one function; prefer
  platform APIs over a dependency for trivial work.
- **CSS**: keep it small enough to be inlined for the first paint; use cascade layers for predictable
  precedence rather than specificity wars.

## XSS

The only reliable defense is contextual output encoding, applied by default.

| Sink | Rule |
|---|---|
| HTML text | Framework auto-escaping; never disable it |
| Attribute | Quote the value; escape quotes |
| URL (`href`, `src`) | Allowlist schemes: `http`, `https`, `mailto`. `javascript:` is executable |
| Inline script | JSON-encode and escape `<`; or pass via a data attribute |
| `innerHTML` / `dangerouslySetInnerHTML` | Sanitise with a maintained library, or do not |

Never build HTML by string concatenation with user data. Never trust `textContent` to save you if the
data is later read as HTML somewhere else.

## CSP

```
default-src 'self';
script-src 'self' 'nonce-<random-per-response>';
style-src 'self' 'nonce-<random-per-response>';
img-src 'self' data: https://cdn.example.com;
connect-src 'self' https://api.example.com;
object-src 'none';
base-uri 'none';
frame-ancestors 'none';
```

- A nonce must be random per response and must not be reused.
- `unsafe-inline` in `script-src` disables most of the protection. If a framework needs it, that is a
  finding, not a configuration.
- Roll out with `Content-Security-Policy-Report-Only` first and read the reports.
- `frame-ancestors 'none'` is the modern replacement for `X-Frame-Options`.

## Cookies and sessions

`HttpOnly` (not readable by JS), `Secure` (TLS only), `SameSite=Lax` or `Strict`. A session token in
`localStorage` is readable by any script that achieves XSS, which converts a scripting bug into an
account takeover. Prefer cookies for sessions and a CSRF token for state-changing requests.
