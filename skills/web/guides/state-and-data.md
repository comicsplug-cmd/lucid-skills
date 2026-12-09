---
id: state-and-data
component: state
domain: web
summary: Give each piece of state one owner, and fetch in parallel rather than in a chain.
load_when: Deciding where a value lives, or a page loads slowly in a staircase — "the page loads one thing at a time".
bends_when: two owners are correct — a server cache and a form draft legitimately hold the same field, and the reconciliation is the feature
sources: [mdn, mwg, tkdodo]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**Every value has one owner, visible from where it is read.** A value copied into two stores will disagree eventually, and the component reading the stale one wins the argument in production. → Assign ownership by who needs to read it and derive everything else.

**The URL is the owner of anything a user would share.** A filter held in component state vanishes on reload and cannot be sent to a colleague, so a shareable view that is not in the URL is not shareable. → Put filters, pagination and selected tabs in the URL.

**A server cache is a cache, not a store.** It is keyed by resource and invalidated on mutation; copying it into a global store creates a second truth that no invalidation reaches. → Read from the cache and refetch rather than mirroring it.

**Two owners can both be correct when they hold different facts.** A server cache holds the confirmed record and a form draft holds unconfirmed intent; reconciling them is the feature rather than a duplication bug. → Name each owner's fact and define the moment one supersedes the other.

## What good looks like

Every value has exactly one owner, and that ownership is visible from where it is read. No value is
copied into two stores that then disagree.

## How to

1. Assign an owner by asking who needs to read it:

   | Owner | Use for | Survives |
   |---|---|---|
   | URL | filters, pagination, selected tab, shareable view | reload, share, back button |
   | Server cache | remote data, keyed by resource | navigation, not reload |
   | Component | UI-only state (open/closed, hover) | nothing |
   | Global store | cross-cutting client state with no server truth | navigation |

2. Prefer the URL for anything a user would expect to share or bookmark. A filter in component state is
   a filter that vanishes on reload.
3. Treat the server cache as a cache, not a store: key it by resource, invalidate on mutation, and let it
   refetch. Copying server data into a global store creates a second source of truth.
4. Fetch in parallel. Independent requests start together; a chain of `await` produces a staircase where
   the page takes the sum of the latencies.
5. Hoist a request to the route when several children need it, rather than letting each child fetch and
   deduplicate by luck.
6. Derive rather than store. A value computable from existing state is a bug waiting to desynchronise.

## Worked example

```js
// staircase: 300 + 200 + 150 = 650ms before anything renders
const user = await getUser(id);
const org = await getOrg(user.orgId);
const plan = await getPlan(org.planId);

// parallel where the dependency allows it
const [user, plan] = await Promise.all([getUser(id), getPlan(id)]);
const org = await getOrg(user.orgId);   // genuinely depends on user
```

## Variations

- **Optimistic updates** for actions that almost always succeed: apply locally, roll back on failure.
  Needs a rollback path and a way to show the failure, or it becomes silent data loss.
- **Server state libraries** (TanStack Query and peers) when caching, retries, and invalidation are
  needed. They solve a real problem; a hand-rolled cache re-solves it badly.
- **URL as the only store** for a fully shareable view — no client state at all. The simplest correct
  design when it fits.
- **Local-first** with sync when offline editing is a requirement. Conflict resolution becomes the
  design problem, and it is not a small one.

## Where this bends

Assumes one owner is correct. A server cache and a form draft legitimately hold the same field, and reconciling
them is the feature rather than the bug. `tkdodo`

## Signals you got it wrong

- The same value in two stores, and a component reading the stale one.
- A filter that resets on reload — it was in component state, not the URL.
- A page whose load time equals the sum of its request times — a fetch chain.
- A `useEffect` that writes derived state back into state — an extra render and a desync.
- A cache with no invalidation, showing data from three mutations ago.
