---
id: consent
component: consent
domain: analytics
summary: Block the tag rather than the event, record the choice per purpose, and make withdrawal as easy as consent.
load_when: Adding analytics to a product with EU or UK users — "legal says we need a banner, engineering says it breaks tracking".
bends_when: the tag runs server-side — the browser's consent check no longer sees the request it is meant to gate
sources: [ga4, simoahava]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**The request is the collection, not the event.** Loading a tag manager and suppressing events still sends IP and user agent to a vendor, so the observable act happens before the dashboard sees anything. → Gate the tag before it loads rather than filtering events after it runs.

**A consent state without a version cannot answer what was agreed.** The same user can accept different purposes under different policy text, and the choice is interpretable only against the version that was shown. → Store purpose, timestamp and policy version per user, and re-ask when the policy changes.

**Enforcement follows the request path.** A browser consent API sees only requests the browser makes; requests generated in a server container never pass through it. → Carry the consent state into the server container and enforce it there too.

**Withdrawal is the same decision as consent.** A user who can grant in one click but withdraw only after a scroll has not been offered the same choice twice. → Make revocation reachable from every page in the same number of steps as acceptance.

**A field collected just in case is a permanent liability.** Event properties persist in logs, exports and backups after the question that motivated them is gone. → Collect only what the measurement plan names and treat identifiability as the test for whether a banner applies.

## What good looks like

No non-essential tag loads before a choice is recorded. The consent state names each purpose, carries a timestamp and a policy version, and is queryable in the warehouse so analysis can be filtered by who agreed to what.

## How to

1. Split storage into strictly necessary and everything else. Session, security and load balancing need no consent; analytics, ads and personalisation do.
2. Block the tag, not the event. Loading the tag manager and suppressing events still sends a request with the IP and user agent — that is collection, whatever the dashboard shows.
3. Default every purpose to denied, then update on the user's choice. Consent Mode models the gap for unconsented users; it does not collect it.
4. Record purpose, timestamp and policy version per user. A consent record without a version cannot answer what the user actually agreed to.
5. Give withdrawal the same number of clicks as consent, from any page. A banner that appears once and cannot be reopened fails the symmetry requirement.
6. Minimise what is collected: truncated IP, no user id in event parameters, no cross-site identifiers. Every field is a liability with a retention cost attached.
7. Carry consent into the warehouse as a boolean per purpose per user, joined at analysis time. Filtering inside the tag manager hides the gap instead of measuring it.

## Worked example

```js
gtag('consent', 'default', { ad_storage: 'denied', analytics_storage: 'denied' });
// after an explicit choice
gtag('consent', 'update', { analytics_storage: 'granted' });
```

The default fires before any tag, which is the only ordering that satisfies the requirement.

## Variations

- **Server-side tagging** moves vendor calls behind your domain; it reduces third-party exposure and does not remove the consent requirement.
- **Aggregate, cookieless analytics** can sit outside the banner in some jurisdictions — the test is identifiability, not whether a cookie is set.
- **Global Privacy Control** is a browser signal with legal weight in some regions; honouring it is cheaper than a second banner.
- **Consent expiry** should track policy changes: re-ask when the policy version changes, not on a fixed timer alone.

## Where this bends

Assumes the browser gates the request. Where the tag runs server-side the consent check never sees it, and the gate has to move to the server with it. `simoahava`

## Signals you got it wrong

- A preloaded tag firing on `DOMContentLoaded` while the banner is still unread.
- Consent stored with no expiry and no policy version.
- "Reject all" behind a second click and a scroll, next to a one-click accept.
- Session replay recording form fields before consent.
- Analytics numbers that cannot be filtered by consent state, so nobody knows the size of the gap.
