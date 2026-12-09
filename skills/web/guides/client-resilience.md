---
id: client-resilience
component: resilience
domain: web
summary: Contain a failure to the region that failed, and degrade to something readable rather than to nothing.
load_when: A page goes blank when one request fails — "a single 500 takes down the whole screen".
bends_when: the failure is the data, not the code — a malformed response renders a broken region that no boundary can make readable
sources: [mdn, webdev, smashing, css-tricks]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A boundary contains a failure; it cannot repair the content.** An error boundary swaps a crashed region for a fallback, but a successful response with a malformed shape renders a broken region that no boundary recognises as failed. → Treat validation as the fallback for data failures.

**The region that can fail alone is the right boundary.** Wrapping the whole app in one catch turns every failure into the same blank screen, while a boundary around one widget lets the rest survive. → Draw boundaries at independently failing regions rather than at the app root.

**Retry is only safe where repeating is safe.** A retried GET with backoff converges; a retried POST without an idempotency key duplicates the write. → Retry only idempotent requests, with a cap and jitter.

**A request without a timeout is a spinner without an end.** The UI cannot distinguish slow from gone if the promise never settles. → Bound every request with a timeout and degrade in a stated order.

## What good looks like

One failed request costs one region. The rest of the page renders. A retry is bounded, backed off and only applied where repeating is safe. When the network is gone the reader sees the last good content with a plain statement of what is stale.

## How to

1. Draw the boundary around the smallest region that can fail independently — a widget, a panel, a route — not around the app.
2. In React, an error boundary per region with a fallback that keeps the surrounding layout. Elsewhere, a `try`/`catch` at the render seam plus a fallback node.
3. Catch what escapes: `window.onerror` and `unhandledrejection` report the failure with a component name. A blank screen with no report is the expensive outcome.
4. Retry only idempotent requests, with exponential backoff and jitter, capped at three attempts. A retried `POST` without an idempotency key duplicates the write.
5. Bound every request with `AbortSignal.timeout(8000)`. A request with no timeout is a spinner with no end.
6. Treat `navigator.onLine` as a hint. It reports the interface, not reachability — confirm with a cheap request before declaring the app offline.
7. Degrade in a stated order: cached content with a stale banner, then a compact fallback, then an explicit error with a retry. Empty is not a state a user can act on.

## Worked example

```js
async function getJSON(url, { attempts = 3 } = {}) {
  for (let i = 0; i < attempts; i++) {
    try {
      const res = await fetch(url, { signal: AbortSignal.timeout(8000) });
      if (res.status < 500) return res.json();   // 4xx will not improve
      throw new Error(res.status);
    } catch (err) {
      if (i === attempts - 1) throw err;
      await sleep(2 ** i * 200 + Math.random() * 100);
    }
  }
}
```

## Variations

- **Optimistic updates** need a rollback path. The rollback is the resilience, not the optimism.
- **`Retry-After`** on a 429 or 503 is the server telling you the backoff; honouring it beats guessing.
- **Error boundaries do not catch async errors** in React — a rejected promise in an effect goes to `unhandledrejection`, so wire that separately.
- **Offline-first reads** can serve IndexedDB content while revalidating; the banner then reports freshness rather than failure.

## Where this bends

Assumes the failure is in the code. Where the data is malformed, the region renders broken content that no
boundary can make readable — the fallback has to be a validation, not a boundary. `smashing`

## Signals you got it wrong

- One `try`/`catch` around the whole page, so every failure renders the same generic screen.
- A retry loop with no cap and no delay, turning an outage into a self-inflicted load spike.
- A spinner that never resolves because the request has no timeout.
- `POST` retried on timeout, so the order is created twice.
- An empty state rendered for a failed request — indistinguishable from "you have no data".
