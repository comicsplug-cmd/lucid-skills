---
id: headers
component: headers
domain: security
summary: Set the policy at the edge so every route inherits it, and keep CORS an allowlist rather than a wildcard.
load_when: Adding security headers, or a browser blocks a request between two of your own origins — "the API call is blocked by CORS".
bends_when: a route must be embeddable or load a third-party script — the global policy is what breaks it, and the exception is where the risk lives
sources: [owasp-cheatsheets, owasp-asvs, cloudseclist]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## What good looks like

Every response — HTML, JSON, error pages — carries the same policy, applied once at the proxy or middleware rather than per route. CORS names the origins that may call the API. A new endpoint inherits protection without anyone remembering to add it.

## How to

1. Apply at the edge. Headers added per route are forgotten on the route added next quarter, and error responses usually skip the middleware entirely.
2. CSP: `default-src 'self'`, `script-src 'self' 'nonce-…'`, `object-src 'none'`, `base-uri 'none'`, `frame-ancestors 'none'`. Ship it in report-only for a week, then enforce.
3. HSTS: `max-age=31536000; includeSubDomains; preload`, and only once every subdomain serves HTTPS. Preload is effectively irreversible.
4. `X-Content-Type-Options: nosniff` and `Referrer-Policy: strict-origin-when-cross-origin` cost nothing and close two classes of leak.
5. CORS: an explicit origin allowlist, `Access-Control-Allow-Credentials: true` only with a named origin, and `Vary: Origin` so a cache cannot serve one origin's response to another.
6. Preflight is a server-side decision: allow the methods and headers you actually use, and keep `max-age` short while the allowlist is still changing.
7. `Permissions-Policy` disables camera, microphone and geolocation on pages that never use them.

## Worked example

```http
Strict-Transport-Security: max-age=31536000; includeSubDomains; preload
Content-Security-Policy: default-src 'self'; script-src 'self' 'nonce-r4nd0m';
  object-src 'none'; base-uri 'none'; frame-ancestors 'none'
Access-Control-Allow-Origin: https://app.example.com
Vary: Origin
```

## Variations

- **A static host with no proxy** can only use a `<meta>` CSP, which cannot express `frame-ancestors` and applies after the first script has already run.
- **Tag managers** need `strict-dynamic`, which delegates script loading to the trusted loader and widens what an injected tag can do.
- **JSON APIs** need CORS and HSTS but not CSP — CSP protects a document, and an API returns no document.
- **Multiple environments** need the allowlist driven by configuration, or staging ends up permitting production origins.

## Where this bends

Assumes one policy fits every route. An embeddable widget needs a permissive `frame-ancestors` and a third-party
script needs a CSP exception; the exception is now the surface and needs its own review. `owasp-cheatsheets`

## Signals you got it wrong

- Headers present on `/` and absent on `/api/error`.
- `Access-Control-Allow-Origin: *` together with credentials, which the browser rejects and a proxy may not.
- HSTS with a one-day `max-age` because someone was afraid of locking themselves out.
- CSP left in report-only for a year, reporting into a dashboard nobody reads.
- `X-Frame-Options` and no `frame-ancestors`, on a page that can be framed by any origin.
