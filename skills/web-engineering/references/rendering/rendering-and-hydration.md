# Rendering and Hydration

## Strategy per route

| Strategy | Use when | Cost |
|---|---|---|
| **Static (SSG)** | Content is the same for everyone and changes on a deploy | None at request time |
| **Incremental static** | Same, but content changes between deploys | Revalidation complexity |
| **Server-rendered (SSR)** | Personalised or authenticated, and must be indexable or fast on first paint | Server compute per request |
| **Streaming SSR** | Large page where early sections can paint before slow data resolves | Complexity in error handling |
| **Client-only** | Genuinely app-like, behind auth, no SEO need | Empty first paint, JS required |

Decide per route. An app that renders its marketing page client-side has chosen the worst option for
the only page that needs to be fast for strangers.

### The decision in one question

*Does this route need to work for someone who has never visited, on a slow connection, without
JavaScript?* If yes: server or static. If no: client-only is defensible.

## Hydration

Hydration attaches behavior to server-rendered HTML. It fails when the client's first render produces
different markup than the server's. React will then discard the server HTML and re-render — which
means the user sees a flash and the LCP benefit is gone.

### The three real causes

1. **Non-deterministic values.** `Date.now()`, `Math.random()`, `crypto.randomUUID()`, locale-dependent
   number and date formatting. Fix: compute on the server and pass as a prop, or render a stable
   placeholder and fill on mount.
2. **Browser-only state read during render.** `window.innerWidth`, `localStorage`, `navigator`,
   `matchMedia`. Fix: `useEffect` + state, or a CSS media query instead of JS.
3. **Invalid nesting.** A `<div>` inside `<p>`, a `<button>` inside `<a>`, a block inside `<p>`. The
   browser repairs the HTML while parsing, so the client's DOM no longer matches the server's string.
   Fix: correct the markup. This one is not a hydration bug, it is a validity bug.

Diagnostic order: check nesting first (it is free to check), then browser APIs, then randomness.

## Client/server boundary

- **Secrets never cross it.** A server component, loader, or route handler can read `process.env`
  secrets; a client component cannot. Any variable exposed to the client is public forever.
- **Server code imports must not leak.** A shared module that imports a database driver must never be
  reachable from a client component, or the bundler will try to ship it.
- **Data fetching belongs on the server** unless it needs client state (a live filter, an infinite
  scroll). Fetching in a client effect means a waterfall: HTML, then JS, then data.
- **Mutations**: server actions or route handlers, never a client-side call that skips validation.

## Islands and partial hydration

Render static HTML for everything, hydrate only the interactive regions. Rules:

- An island must be independently hydratable: no shared mutable module state with other islands.
- Props crossing into an island must be serialisable.
- An island's loading state is visible on a slow connection; design it.
- Do not make the whole page an island. That is client-side rendering with extra steps.

## Streaming

- Emit the shell first, then suspend sections independently.
- A suspended section needs a skeleton with the right height, or the stream causes layout shift.
- Errors inside a suspended boundary must be caught by an error boundary at that boundary, not at the
  page level, or one slow query blanks the page.
- Streaming trades TTFB for progressive paint. Measure both; do not assume it is faster.

## Caching and revalidation

- Static output is cheap; make as much of the site static as honestly possible.
- Tag cached data so it can be invalidated precisely rather than by time.
- A cache that is invalidated on every request is a cache with extra complexity and no benefit.
- Never cache a response containing personal data without a per-user key — that is a data leak, not a
  performance win.
