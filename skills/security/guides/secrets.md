---
id: secrets
component: secrets
domain: security
summary: Keep credentials out of logs, history, and client bundles, and rotate when they escape.
load_when: A service needs a key, token, certificate, or connection string — "where do I put the API key".
bends_when: the secret is embedded in something you cannot update — firmware or a partner's config — and rotation is a recall, not a deploy
sources: [owasp-asvs, owasp-cheatsheets]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A credential in a URL becomes a public record.** Access logs, proxy traces, browser history and referrers capture the query string. → Put the secret in a header and log the credential id rather than the value.

**Git history is not undone by a later commit.** Removing a file from the repository leaves the old value in every clone and fork. → Treat a committed secret as an incident and rotate it rather than as a lint failure to clean up.

**A credential shared across environments makes them one environment.** A staging key that opens production turns a staging compromise into a production incident. → Scope per service and environment and grant the minimum the workload needs.

**Rotation that needs a deploy will be deferred during an incident.** A single valid credential forces a cutover with no overlap. → Keep two credentials valid at once, cut over, then retire the old one.

**A publishable key is not a secret.** Treating identifiers as secrets adds awkward architecture without reducing exposure. → Separate the secret from the identifier and make rotation routine, with short-lived tokens where the platform supports them.

## What good looks like

A secret exists in a secret manager or an environment variable, is readable only by the workloads that
need it, and can be rotated without a code change or a deploy.

## How to

1. Store it in a secret manager or an injected environment variable. Three places make it public almost
   immediately: a URL, a query string, and a committed file. Access logs and browser history capture the
   first two; git history captures the third permanently.
2. Scope per environment and per service. A staging key that also opens production is one leak away from
   being a production incident.
3. Grant the minimum the workload needs. A read-only reporting job does not get a write credential.
4. Make rotation routine rather than exceptional: two valid credentials at once, cut over, retire the
   old one. If rotation needs a deploy, it will not happen during an incident.
5. Separate the *secret* from the *identifier*. A publishable key, a client id, and a public certificate
   are not secrets; treating them as such produces awkward architecture for no gain.
6. Enable secret scanning on the repository, and treat a hit as an incident rather than a lint failure.

## Worked example

```
# leaked: the key is in the URL, so it is in every access log and proxy trace
GET /api/items?api_key=sk_live_51H...

# scoped: the key travels in a header, and the server logs the credential id, not the value
GET /api/items
Authorization: Bearer sk_live_51H...
```

## Variations

- **Workload identity** (instance role, service account, OIDC federation) instead of a long-lived key
  where the platform supports it. There is no secret to leak.
- **Envelope encryption** for data at rest: a data key per record, wrapped by a master key in the KMS.
  Rotation then touches the master key only.
- **Short-lived tokens** from a vault, refreshed by the workload. A credential valid for 15 minutes is
  worth far less on the dark web than one valid for a year.
- **Local development** uses a distinct credential with no production access. Sharing the production key
  with the team for convenience is how it ends up in a screenshot.

## Where this bends

Assumes rotation is a deploy. A key in shipped firmware or a partner's configuration can only be rotated by
getting them to update, so the response time is months and the design assumes exposure. `owasp-asvs`

## Signals you got it wrong

- A key in a URL — it is now in logs, referrers, and browser history.
- A `.env` in git history — removing it in a later commit does not remove it from the clone.
- One credential shared across staging and production — a staging compromise is a production compromise.
- A rotation runbook that begins "deploy the new value" — rotation will be deferred indefinitely.
- Secret scanning disabled because it produced noise — the noise was the finding.
