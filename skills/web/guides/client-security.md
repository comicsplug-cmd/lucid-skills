---
id: client-security
component: client-security
domain: web
summary: Make the browser refuse injected script, rather than hoping every sink is escaped.
load_when: Adding a script tag, rendering user HTML, or setting a security header — "we need to allow an inline snippet from the marketing tool".
bends_when: the policy must allow inline script — a legacy template or a third-party tag needs `unsafe-inline`, and the protection is gone for every sink
sources: [mdn, webdev, baseline, portswigger, css-tricks]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A policy that permits inline script permits every inline script.** A nonce distinguishes the one snippet you meant to allow; `unsafe-inline` removes the distinction for all sinks on the page at once. → Use a per-response nonce or a hash even when a legacy template makes it inconvenient.

**Rendering user content as text removes the sink.** Interpolation and `textContent` cannot produce executable markup, while `innerHTML` and `insertAdjacentHTML` are the places an injection becomes code. → Reserve HTML rendering for content that has been sanitised against an allowlist.

**A message listener accepts any origin until told otherwise.** `postMessage` carries no proof of sender, so a framed page can send commands that look local. → Check `event.origin` on every listener.

**A header is a policy; a meta tag is a hint.** CSP in markup arrives after scripts have begun and cannot express directives such as `frame-ancestors`. → Send the policy as a response header.

## What good looks like

A successful injection still executes nothing, because the page never allowed it. The policy is in a header, not a meta tag, names a nonce per response, and third-party script is a short list with integrity.

## How to

1. Send CSP as a response header. `default-src 'self'` plus a per-response `nonce-…` on the one inline script you actually need. `'unsafe-inline'` undoes the policy for every script on the page.
2. Add `require-trusted-types-for 'script'` and a Trusted Types policy for the few places that build HTML. Assignments to `innerHTML` then throw unless they passed through the policy.
3. Render user content as text. `textContent` and framework interpolation escape by construction; `innerHTML`, `insertAdjacentHTML`, `document.write` and `eval` are the sinks that do not.
4. Sanitise with a maintained library (DOMPurify) when you genuinely need user HTML, and allowlist elements rather than blocking known-bad ones.
5. Verify origin on every `message` listener: `if (e.origin !== 'https://app.example.com') return;`. `postMessage` accepts any origin by default.
6. Sandbox embeds: `<iframe sandbox="allow-scripts">` without `allow-same-origin`, which together would defeat the sandbox.
7. Constrain third parties: `script-src` allowlist, `async`/`defer`, and SRI (`integrity="sha384-…"`) where the vendor publishes a stable hash.

## Worked example

```http
Content-Security-Policy: default-src 'self';
  script-src 'self' 'nonce-r4nd0m' https://cdn.vendor.example;
  object-src 'none'; base-uri 'none'; frame-ancestors 'none'
```

```html
<script nonce="r4nd0m" src="/app.js"></script>
```

The nonce changes per response, so an injected `<script>` cannot guess it.

## Variations

- **Hashes instead of nonces** (`'sha256-…'`) suit static pages with a fixed inline snippet; a nonce is better as soon as the page is dynamic.
- **`strict-dynamic`** lets a trusted script load further scripts, which is what tag managers need, and it widens the blast radius to whatever that script loads.
- **Report-only mode** (`Content-Security-Policy-Report-Only`) is how a policy gets rolled out without breaking the page; watch reports for a week before enforcing.

## Where this bends

Assumes the policy can forbid inline script. A legacy template needs `unsafe-inline`, and every sink loses protection at once. `portswigger`

## Signals you got it wrong

- CSP with `'unsafe-inline'` and `'unsafe-eval'` because a widget broke — the policy now blocks nothing.
- A `postMessage` listener with no origin check, accepting commands from any framed page.
- Sanitising on input and then rendering the stored value with `innerHTML`.
- An `iframe` with `allow-scripts allow-same-origin`, which is the same as no sandbox at all.
- A CSP in a `<meta>` tag, which cannot express `frame-ancestors` and arrives after the first script.
