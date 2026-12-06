# Security baseline

Facts and thresholds. Cite the section; do not restate it in a guide.

## 1. Secrets

- A secret lives in an environment variable or a secret manager. The three places it becomes public
  almost immediately: a URL, a query string, and a committed file. Access logs and browser history
  capture the first two; git history captures the third permanently.
- A leaked key is compromised even if nobody appears to have used it. Rotate on exposure, and rotate
  the credential that protected it.
- Distinguish a *secret* from an *identifier*. A publishable key is not a secret; treating it as one
  leads to awkward architecture for no security gain.

## 2. Authorization

- The check happens server-side, per request, against the authenticated principal. Three common
  substitutes that are not checks: a hidden form field, a client-side route guard, and an `is_admin`
  flag the client sends.
- Authorization is checked on the *object*, not only the route. `GET /invoices/{id}` must verify the
  caller may see **that** invoice; a role check on the endpoint authorizes the wrong thing.
- Deny by default. A new endpoint with no explicit rule is reachable, not safe.

## 3. Input boundaries

- Validate at the boundary where data enters: request bodies, headers, query parameters, file uploads,
  webhook payloads. Validation deeper in the stack runs after the value has already been used.
- Prefer an allow-list of shape and value over a deny-list of known-bad input. Deny-lists fail on the
  next encoding.
- Parameterized queries, always. String interpolation into SQL is the single most reproduced
  vulnerability class and it has no legitimate modern use.

## 4. Error leakage

- A response body carries what the caller can act on, not what the server knows. Stack traces, SQL,
  file paths, internal hostnames, and library versions all belong in the server log with a correlation
  id, not in the response — see `domains/backend/guides/errors.md`.
- The distinction matters for `403` versus `404`: if revealing that a resource exists is itself a leak,
  return `404`. The status code becomes a privacy control.

## 5. Dependencies

- Pin versions; commit the lockfile. An unpinned dependency is an unreviewed code change on every
  install.
- Triage audit findings by reachability, not by severity label. A high-severity flaw in a code path
  that never executes is not urgent; a medium one in the request path is.
