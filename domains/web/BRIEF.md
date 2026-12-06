---
name: web
scope: Rendering, hydration, client state, accessibility, front-end performance.
description: |
  How-to guidance for browser-side architecture: rendering strategy (SSR, SSG, ISR, CSR,
  streaming), hydration mismatches, state and data ownership, accessibility against WCAG
  2.2, and Core Web Vitals performance. Use when choosing how a route renders, debugging a
  hydration or layout-shift problem, or reviewing a page for accessibility.
---

# Web

Five guides on architecture. Search, then read the one that matches.

```sh
lucid search "hydration mismatch" --domain web
lucid retrieve web/rendering-strategy
```

**Feature-level platform detail lives elsewhere.** For a specific API — a dialog's light-dismiss
behaviour, container queries, view transitions, `content-visibility`, form autofill, Baseline support for
one attribute — use the installed `modern-web-guidance` skill:

```sh
npx -y modern-web-guidance@latest search "light dismiss dialog"
npx -y modern-web-guidance@latest retrieve "<id>"
```

That corpus has 213 use cases maintained by the Chrome, Edge, Firefox and MDN teams. Duplicating it here
would produce a second, staler copy. This domain covers the decisions *above* the API: where HTML is
produced, who owns a value, and what the user experiences when it goes wrong.
