---
id: privacy
component: privacy
domain: web
summary: Load nothing that is not needed before consent, and treat the browser as an identifying surface you are narrowing.
load_when: Adding analytics, a chat widget or a cookie banner — "legal wants the tag to fire before the banner is answered".
bends_when: the consent is the legal basis and it is refused — the page then has to work with no analytics, no fonts, and no third-party script at all
sources: [mdn, webdev, smashing, ahmad-shadeed]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**The tag itself is the thing consent gates.** Loading the vendor and suppressing events still sends the request and the IP, so the choice was not actually withheld. → Gate the script element rather than only the data it emits.

**Refusal is a state the page must render.** Most paths are tested with consent granted, while the refused path removes analytics, fonts and scripts and is what users who decline actually see. → Make the page work with nothing loaded and test that path.

**A consent record without a policy version cannot answer what was agreed.** The choices people made under an older policy are otherwise indistinguishable from current consent. → Store the choice with a timestamp and the policy version.

**Withdrawal has to be as easy as giving.** A banner that appears once and cannot be reopened fails the symmetry that makes consent meaningful. → Put one-click withdrawal on every page.

## What good looks like

Before consent, the page sets no cookie that is not strictly necessary and loads no third-party tag. After consent, the choice is recorded per purpose and is as easy to withdraw as to give. The data collected is the minimum that answers the question.

## How to

1. Split storage into strictly necessary and everything else. Consent is required before the second category — analytics, ads, personalisation, session replay.
2. Gate the tag itself, not just the data. Loading GTM and suppressing events still sends the request and the IP.
3. Where a tag must load early, use Consent Mode with everything denied by default, and let the vendor model the gap rather than collect it.
4. Record the choice with a timestamp and a policy version. A consent record without a version cannot answer "what did they agree to".
5. Make withdrawal one click from every page. A banner that appears once and cannot be reopened fails the symmetry requirement.
6. Reduce the fingerprint: do not read canvas, WebGL renderer, installed fonts, or `navigator.plugins` unless a feature needs them. The combination identifies more users than a cookie would.
7. Set retention explicitly — client storage and server logs both. Data kept "in case" is the liability, not the asset.

## Worked example

```js
const state = JSON.parse(localStorage.getItem('consent') ?? 'null');
const allowed = purpose => state?.purposes?.includes(purpose);

if (allowed('analytics')) {
  const s = document.createElement('script');
  s.src = '/vendor/analytics.js';
  s.async = true;
  document.head.append(s);
}
```

The script tag itself is the thing consent gates; suppression alone leaves the network request.

## Variations

- **Server-side tagging** moves vendor calls behind your domain, which reduces third-party exposure but does not remove the consent requirement.
- **`SameSite` and partitioned cookies** shrink cross-site tracking without a banner change; they are a browser-level control, not a legal one.
- **Consent-free analytics** (aggregate, no cookies, no cross-site identifier) can legitimately sit outside the banner in some jurisdictions — the test is whether an individual is identifiable, not whether a cookie is set.
- **Do Not Track** is not honoured by most browsers or vendors; Global Privacy Control is the signal with legal weight in some regions.

## Where this bends

Assumes consent is granted. Where it is refused the page still has to work with no analytics, no third-party
font and no script at all, and that is the version that gets tested least. `smashing`

## Signals you got it wrong

- A preloaded tag that fires on `DOMContentLoaded` while the banner is still unread.
- A consent cookie with no expiry, so the choice outlives the policy it agreed to.
- Session replay recording form fields before consent, including a password typed into the wrong box.
- A "reject all" that takes two clicks and a scroll, next to a one-click accept.
- A fingerprinting library added for "fraud prevention" with no retention limit and no disclosure.
