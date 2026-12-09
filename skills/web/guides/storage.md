---
id: storage
component: storage
domain: web
summary: Choose storage by who must read the value and how large it is, and treat every client store as evictable.
load_when: Deciding where to keep a token, a draft or a cache — "the login drops when the tab is closed" or "the draft vanished".
bends_when: the value must be readable on the server — `localStorage` is invisible to the request, and the choice is a cookie or a round trip
sources: [mdn, webdev, jake-archibald, css-tricks]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A value lives where its reader can reach it.** A cookie travels with the request; `localStorage` is invisible to the server, so a value the server needs cannot live there without a round trip. → Choose the store by who reads it rather than by which API is simplest.

**Client storage is evictable.** The browser clears it under pressure and Safari clears after seven days of inactivity, so anything the user would miss needs a request for persistence and a server copy. → Call `persist()` for important data and surface when it was not granted.

**IndexedDB is the only client store with indexes and transactions.** Records, blobs and megabyte-scale data cannot be squeezed into a synchronous string store without serialising on every keystroke. → Use IndexedDB for structured data and `localStorage` only for small key-values.

**A secret on the client is readable by every script on the origin.** An injected dependency can read what your code stored in `localStorage` or IndexedDB, which is why session identifiers belong in `HttpOnly` cookies. → Keep secrets off the client and treat any client-stored value as public.

## What good looks like

Each value lives where its reader can reach it: cookies for what the server must see, IndexedDB for anything structured or large, Cache API for request/response pairs. Nothing that matters assumes the store will still exist tomorrow.

## How to

1. Cookies for server-readable state. `HttpOnly` for session identifiers (unreadable from JS), `Secure`, and `SameSite=Lax` as the default — `None` requires `Secure` and invites CSRF.
2. `localStorage` for small, synchronous, string key-values: a theme choice, a dismissed banner. It blocks the main thread and is roughly 5MB per origin.
3. IndexedDB for records, blobs and anything queried. It is the only client store with indexes and transactions, and the only one that handles megabytes.
4. Cache API for `Request`/`Response` pairs — the service worker's store, and usable from the page.
5. Ask for the budget: `await navigator.storage.estimate()` reports usage and quota. Quota is per origin and shared across all stores.
6. Call `navigator.storage.persist()` before storing anything the user would miss. Without it, the browser evicts under pressure, and Safari evicts after seven days of no interaction.
7. Keep secrets off the client. Any value in `localStorage` or IndexedDB is readable by any script on the origin, including one injected through a dependency.

## Worked example

```js
const { usage, quota } = await navigator.storage.estimate();
if (usage / quota > 0.8) await pruneOldDrafts();

const persisted = await navigator.storage.persist();
if (!persisted) showBanner('Drafts may be cleared by the browser.');
```

The feature works either way; only the promise to the user changes.

## Variations

- **Session storage** is per tab and dies with it — right for a multi-step form, wrong for a preference.
- **Partitioned cookies** (`Partitioned`, CHIPS) are the surviving way to keep a third-party cookie; unpartitioned third-party cookies are being withdrawn.
- **`document.cookie`** cannot read `HttpOnly` cookies, which is the point — a token you can read from JS is a token an XSS can exfiltrate.
- **Storage in private windows** is memory-only and capped; quota errors are the normal path there, not an exception.

## Where this bends

Assumes the client reads it. A value the server needs cannot live in `localStorage`; the choice is a cookie
with its size limit or a round trip. `jake-archibald`

## Signals you got it wrong

- A JWT in `localStorage` on a site with any user-generated HTML.
- A 4MB JSON blob in `localStorage`, serialised on every keystroke.
- A draft that disappears in Safari after a week, with no `persist()` and no server copy.
- `SameSite=None` without `Secure`, so the cookie is dropped silently.
- Two tabs overwriting each other's `localStorage` key with no `storage` event listener.
