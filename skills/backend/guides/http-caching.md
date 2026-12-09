---
id: http-caching
component: caching
domain: backend
summary: Let the response say how long it is fresh, and make invalidation a cache-key decision rather than a purge.
load_when: Adding a cache in front of an endpoint — "we cached it and now users see last week's prices".
bends_when: the response depends on the user — `public` caches it once and serves it to everyone
sources: [rfc9111, husseinnasser, bytebytego]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A shared cache assumes the answer is the same for everyone.** It stores one representation under one key and hands it to the next caller. → Mark anything derived from the caller `private` before it reaches a shared cache.

**A cache key must contain every input the response depends on.** A header that changes the representation but not the key produces the wrong representation under the right URL. → Declare each such header in `Vary` and check the key against the real dependencies.

**A validator turns a revalidation into a few bytes.** An ETag lets the cache ask whether anything changed instead of fetching the body again. → Emit a validator and honour `If-None-Match` with a 304.

**Purging races every request in flight.** A purge is a point-in-time edit to a distributed store whose readers already hold the old key. → Version the key in the URL and let the old entry expire on its own.

## What good looks like

Each response states its own freshness, and a shared cache in between behaves predictably because the headers say what to do. A change to the data reaches the reader within the freshness window that was promised, and nobody is paged to purge a CDN.

## How to

1. Start with `Cache-Control: public, max-age=60` on anything safe to share, and `private` on anything user-specific. A cache that stores a personalised response serves it to the next user.
2. Add `stale-while-revalidate=30` so a stale copy can be served while one request refreshes it — the latency win without a thundering herd.
3. Use validators for cheap revalidation: `ETag` plus `If-None-Match`, and `304` when unchanged. This turns a revalidation into a few hundred bytes.
4. Derive the cache key from everything the response depends on: path, query, `Accept-Encoding`, and `Vary` for the headers that matter (`Accept`, `Authorization` when relevant). A missing `Vary` is a cross-user leak.
5. Invalidate by versioning the key, not by purging: `/v3/prices` or a build hash in the URL. A purge is a race with every in-flight request.
6. Keep `s-maxage` for shared caches separate from `max-age` for browsers when the two should differ.
7. A response carrying `Set-Cookie` belongs outside a shared cache, unless every user is meant to receive it.

## Worked example

```http
Cache-Control: public, max-age=60, s-maxage=300, stale-while-revalidate=30
ETag: "prices-2026-12-08-a"
Vary: Accept-Encoding
```

The browser holds it for a minute, the CDN for five, and a revalidation costs one conditional request.

## Variations

- **`no-store`** for anything with a token in the body; `no-cache` means "revalidate before use", which is a different instruction and a common confusion.
- **Immutable hashed assets** get `max-age=31536000, immutable` and never need invalidation, because the filename changes.
- **Application-level caches** (Redis) need the same discipline: a key that includes every input, and a TTL that matches the promise.
- **Negative caching** of a 404 saves a lookup and extends the life of a mistake — keep it short.

## Where this bends

Assumes the response is the same for every caller. The moment it depends on the user, `public` becomes a leak:
one cache entry, served to whoever asks next. `Vary` does not fix a per-user response; `private` does. `rfc9111`

## Signals you got it wrong

- A personalised dashboard cached with `public`, and one user's name in another's page.
- No `Vary` on a response negotiated by `Accept`, so JSON is served to a browser expecting HTML.
- A purge button in the deploy pipeline as the invalidation strategy.
- `no-cache` used where `no-store` was meant, leaving the token in a shared cache.
- A cache TTL longer than the business can tolerate staleness, discovered by a support ticket.
