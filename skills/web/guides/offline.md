---
id: offline
component: offline
domain: web
summary: Pick a caching strategy per request type, version the cache by build, and keep an offline path that says so.
load_when: Adding a service worker or making an app work without a connection — "the app is blank when the wifi drops".
bends_when: the data must be current — a cached read is a wrong answer, and the offline path has to refuse rather than serve yesterday's price
sources: [mdn, webdev, baseline, jake-archibald]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**Each request type has its own freshness contract.** Hashed assets never change and can be cache-first; HTML and current data cannot, so one strategy for all of them is wrong for at least one. → Choose the caching strategy per request type from how stale the answer may be.

**A cached read of a current value is a wrong answer, not a slow one.** A price or balance shown from yesterday's cache looks authoritative and produces a decision on false data, so the offline path has to refuse. → Treat freshness-sensitive reads as network-only and show a stale value only with its timestamp.

**A cache name tied to the build is what makes deletion possible.** Without versioning, old chunks accumulate across deploys and eventually consume the quota. → Version the cache by build and purge every other name in activate.

**A worker that updates without telling the page can strand an open tab.** New HTML with old JS, or the reverse, fails in ways that look unrelated to the deploy. → Activate deliberately with a reload prompt rather than silent skipWaiting.

## What good looks like

A repeat visit renders without the network. A failed navigation shows a page that says the connection is down, not a browser error. A deploy reaches users on the next load rather than after a hard refresh nobody performs.

## How to

1. Match the strategy to the asset. Cache-first for hashed build output (`app.7f3a.js`), network-first for HTML, stale-while-revalidate for API reads that tolerate a stale second.
2. Version the cache name with the build (`v3-2026-12-08`). In `activate`, delete every cache whose name is not current — otherwise old chunks accumulate forever.
3. Precache the shell only: HTML entry, CSS, the entry bundle, the offline page. Precaching everything makes the first load download the whole app.
4. Handle navigation failures with `event.respondWith(fetch(req).catch(() => caches.match('/offline')))`.
5. Register with `{ updateViaCache: 'none' }` so the worker itself is not served from HTTP cache.
6. Update deliberately: `skipWaiting()` plus `clients.claim()` activates immediately but can strand an open tab on mixed assets. The safer shape is a "new version, reload" prompt.
7. Use Background Sync for queued writes where supported, and queue in IndexedDB regardless — the API is Chromium-only, the queue is not.

## Worked example

```js
self.addEventListener('fetch', e => {
  const { request } = e;
  if (request.mode === 'navigate') {
    e.respondWith(fetch(request).catch(() => caches.match('/offline')));
    return;
  }
  if (new URL(request.url).pathname.startsWith('/assets/')) {
    e.respondWith(caches.match(request).then(hit => hit ?? fetch(request)));
  }
});
```

Navigation gets freshness; hashed assets get speed and never change.

## Variations

- **Installability** needs a manifest with `name`, `start_url`, `display` and 192px/512px icons, served over HTTPS. The install prompt is a browser decision, not something a button can force.
- **`network-first` with a timeout** (`Promise.race` against a 3s timer) suits dashboards: fresh when the network is good, cached when it is not.
- **Periodic Background Sync** exists in Chromium only and requires an installed PWA; treat it as an enhancement.
- **Unregistering** a broken worker needs `registration.unregister()` plus a cache purge — a bad worker survives a normal reload.

## Where this bends

Assumes stale is acceptable. Where the value must be current — a price, a balance — a cached read is a wrong
answer, and the offline path has to refuse rather than serve yesterday. `jake-archibald`

## Signals you got it wrong

- The service worker caches `index.html` cache-first, so every deploy is invisible until the user clears site data.
- Cache names never change and the cache grows past quota, so writes start failing silently.
- A blank screen offline because the HTML was cached but the JS chunk it references was not.
- `skipWaiting()` with no reload prompt, leaving a tab running old JS against new HTML.
- A service worker registered on localhost and left on in production with a `console.log` cache strategy.
