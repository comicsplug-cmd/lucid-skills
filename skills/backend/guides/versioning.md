---
id: versioning
component: versioning
domain: backend
summary: Change a contract without breaking clients you cannot see.
load_when: Removing a field, changing a type, or retiring an endpoint — "I need to remove a field nobody uses".
bends_when: the client is a mobile app you cannot force-update — the old version lives for years and the deprecation date is unenforceable
sources: [rfc9745, rfc8594, rfc9110, fowler-bliki]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A client you cannot see is a client you cannot migrate.** There is no forced upgrade for a binary already installed on a phone. → Keep the old contract serving until its traffic actually reaches zero, and watch that traffic.

**Compatibility is decided by the change, not by the diff.** Adding an optional field is safe; making it required is breaking even though the schema looks additive. → Classify the change by what it does to an existing caller before choosing a version.

**A deprecation without an end date schedules nothing.** Clients can plan a migration only if they know when the old contract stops. → Pair `Deprecation` with `Sunset` and a `successor-version` link.

**A changelog behind a blog post is invisible to the client that needs it.** The developer debugging a failure looks at the version root. → Publish the change where the contract is advertised.

## What good looks like

A client built a year ago still works, and one that reads your `Deprecation` and `Sunset` headers knows
exactly when it stops working.

## How to

1. Classify the change. Additive — a new optional field, a new endpoint, a new enum value the client
   tolerates — ships without a version. Removing a field, tightening validation, changing a type, or
   changing a default is breaking.
2. Breaking changes take a new version: a URL prefix (`/v2/`) for public APIs, or a media type
   (`Accept: application/vnd.example.v2+json`) when the URL must stay stable.
3. Mark the old version deprecated with `Deprecation` (RFC 9745) on every response.
4. Announce the removal date with `Sunset` (RFC 8594), as an HTTP-date.
5. Keep both versions live until traffic on the old one reaches zero, and watch that traffic rather than
   trusting the migration plan.
6. Publish the changelog where clients look: the version root, not a blog post.

## Worked example

```
HTTP/1.1 200 OK
Deprecation: @1782864000
Sunset: Tue, 01 Jun 2027 00:00:00 GMT
Link: </v2/invoices>; rel="successor-version"
```

The `Link` with `rel="successor-version"` is what lets a client find the replacement mechanically.

## Variations

- **Field-level evolution** for additive change only. A new optional field in an existing object needs
  no version; a new required field is breaking even though the schema diff looks additive.
- **`410 Gone`** after the sunset date, with a problem body pointing at the successor. `404` suggests
  the client mistyped; `410` says the resource existed and is gone.
- **Internal APIs** can skip versioning when producer and consumer deploy together — at which point the
  prefix is ceremony. Decide per boundary, not per company.
- **Additive changes** do not need `Deprecation`. Using the header for them trains clients to ignore it.

## Where this bends

Assumes you can force the upgrade. A mobile client you cannot update lives for years, and the deprecation date is unenforceable. `rfc9745`

## Signals you got it wrong

- Two versions drifting in behaviour, so `v1` quietly gains `v2` features — the prefix stops meaning
  anything and clients cannot reason about risk.
- `Deprecation` without `Sunset` — the client knows it is doomed but not when, so it schedules nothing.
- A sunset date that passes with the endpoint still serving — the header becomes noise.
- A field removed with no version bump because "nobody uses it" — you cannot see every client.
- Clients pinning a version they cannot migrate off — the deprecation had no successor link.
