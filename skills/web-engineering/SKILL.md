---
id: web-engineering
name: web-engineering
display_name: Web Engineering
description: "Web platform engineering. Use when building browser interfaces, choosing a rendering strategy for a route (SSR, SSG, streaming, client-only), debugging hydration mismatches, optimising Core Web Vitals, structuring CSS, typing an API boundary in TypeScript, or hardening a page against XSS and clickjacking. Covers semantic HTML first, then CSS from tokens, then JavaScript only where it earns its cost."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: [ui-design]
referenced_by: [backend, devops]
last_verified: 2026-12-03
agent_created: true
---

# Web Engineering

## Purpose

Build interfaces that work before JavaScript loads, stay fast under real network conditions, and
are hard to break into.

## When to Activate

- Building or reviewing a web interface.
- Choosing a rendering strategy: SSR, SSG, ISR, streaming, client-only.
- Hydration errors, layout shift, or a slow Largest Contentful Paint.
- CSS architecture: layers, custom properties, container queries.
- TypeScript at an API boundary, or a client/server data contract.
- Client-side security: XSS, CSP, third-party script policy.
- Bundle size or code-splitting decisions.

## When NOT to Activate

- Visual design decisions — `ui-design`; token values — `ui-design`.
- Flow and navigation structure — `ux-design`.
- Server endpoint design — `backend-engineering`.
- Native mobile — `android-engineering`.
- Infrastructure, CDN, or deploy pipeline — `devops-engineering`.

## Scope

**Owns:** semantic markup · CSS architecture · TypeScript at the boundary · framework usage and
rendering strategy · hydration and client/server boundaries · asset and font strategy · Core Web
Vitals · browser-side security controls.

**Defers to:** `ui-design` for tokens · `ui-design` for layout and components · `ux-design` for flows
and states · `backend-engineering` for API contracts · `cybersecurity-engineering` for threat models and CSP policy
decisions · `standards/accessibility.md` for thresholds · `devops-engineering` for hosting and caching headers.

## Areas of Expertise

- Progressive enhancement as a budget, not a slogan: what works with JS disabled.
- Rendering strategy per route, not per app.
- Hydration: why the server and client disagree, and the three usual causes.
- CSS: cascade layers, custom properties, container queries, and when a utility framework helps.
- Core Web Vitals: LCP, INP, CLS — what actually moves each one.
- TypeScript that models the API instead of describing it loosely.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **HTML and semantics** — Native elements, landmarks, forms, validity
- **CSS** — Cascade layers, custom properties, container queries
- **JavaScript and TypeScript** — Boundary typing, module strategy, error handling
- **React and Next.js** — Server/client boundary, streaming, hydration
- **WebAssembly** — When it earns its cost, boundary design
- **Browser APIs** — Storage, workers, observers, feature detection
- **Accessibility** — Keyboard path, focus, reflow, announcements
- **Web performance** — LCP, INP, CLS, asset and font strategy
- **Security** — XSS, CSP, cookies, third-party script policy

## Required Workflows

1. **Markup first.** Write the semantic HTML and verify it works with CSS disabled and JS disabled.
   A page that needs JS to show text is a page that fails on a bad train connection.
2. **CSS from tokens.** Map `brand/tokens.json` to custom properties once, at the root. Components
   reference `var(--color-…)`. Verify with `ui-design`'s hardcoded-color check.
3. **Choose the rendering strategy per route.** Marketing page: static. Authenticated dashboard:
   server-rendered with a client island. Detail: `references/rendering/rendering-and-hydration.md`.
4. **Draw the client/server boundary explicitly.** Anything that touches secrets stays on the server.
   A `NEXT_PUBLIC_`-style variable is public by definition.
5. **Set a performance budget** before optimizing: LCP, INP, CLS targets and a JS size ceiling.
6. **Verify.** Lighthouse or the field data, `axe` at zero critical/serious, bundle size, and a
   keyboard-only pass.

## Engineering Standards

1. **Native elements first.** `button`, `a`, `input`, `label`, `dialog`. A clickable `div` loses
   keyboard access, focus management, and screen-reader semantics in one line of code.
2. **No layout shift.** Reserve space for images (`width`/`height` or `aspect-ratio`), fonts
   (`size-adjust` or a matched fallback), and dynamic content (min-height on the container).
3. **Images: explicit dimensions, modern formats, `loading="lazy"` below the fold**, and
   `fetchpriority="high"` on the LCP image only.
4. **Fonts: `font-display: swap`, subset, self-hosted or preconnected.** A font that blocks text is a
   CLS and LCP problem at once.
5. **JavaScript is opt-in.** Defer, split by route, and question every dependency's cost in
   kilobytes.
6. **No `dangerouslySetInnerHTML` / `innerHTML` with untrusted data.** Sanitise with a maintained
   library if HTML input is genuinely required (`standards/security-baseline.md` §2).
7. **CSP without `unsafe-inline`.** Use nonces or hashes for the inline scripts that remain.
8. **Types at the boundary.** Parse unknown JSON into a typed value once (a schema validator), then
   pass the typed value. `as` is not validation.
9. **Explicit loading, empty, and error boundaries** for every async region.
10. **Cookies: `HttpOnly`, `Secure`, `SameSite`.** Never a long-lived token in `localStorage`
    (`standards/security-baseline.md` §4).

## Limitations

- Cannot measure field performance; lab data (Lighthouse) is a proxy, and the two disagree.
- Cannot verify rendering across every browser; claims are limited to what was tested.
- Framework APIs change quickly; the project's lockfile is authoritative for exact signatures.
- CSP effectiveness depends on every third-party script; a single permissive source can undo it.
- Cannot decide brand or layout; it implements decisions made elsewhere.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/rendering/rendering-and-hydration.md` | Choosing how a route renders | 750 |
| `references/performance/performance-and-security.md` | Performance or hardening work | 800 |

## Verification of Current Info

Last checked: 2026-12-03. Platform behavior is described at the level of contract. Web platform
features (container queries, cascade layers) are stable in current evergreen browsers; the project's
browser support matrix is authoritative for whether a feature is usable. Framework-specific APIs are
not asserted without version qualification.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Platform features are stable in evergreen browsers; the project's support matrix decides whether a feature is usable.

## Interaction with Other Skills

- **ui-design:** supplies the component spec; this skill implements it.
- **branding:** supplies tokens; this skill maps them to custom properties once.
- **backend:** owns the API; this skill owns the client contract and its error states.
- **cybersecurity:** owns the threat model; this skill applies XSS, CSP, and cookie rules.
- **devops:** owns caching headers, CDN, and deploy.

## Precedence

Default: **third**, below user instruction and procedure engineering, above design and quality skills. Where a design specifies a component and platform semantics differ, platform semantics win for behavior.

