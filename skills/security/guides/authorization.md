---
id: authorization
component: authorization
domain: security
summary: Decide what an authenticated caller may do, on the object, every time.
load_when: Adding a role, a permission, a shared resource, or a multi-tenant boundary — "a user can see someone else's data".
bends_when: the check runs per item in a list — the loop is the vulnerability and the performance problem at once, and the answer is a scoped query
sources: [owasp-asvs, owasp-top10, owasp-cheatsheets, portswigger]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A route is not an object.** A role check on the invoice endpoint lets any member read any invoice, because the id was never part of the decision. → Include the object in the check and verify the caller's relationship to it.

**A client-side guard is a suggestion sent to the attacker.** The request can be replayed without the browser that was supposed to enforce it. → Decide at the server against the authenticated principal on every request.

**Absence of a rule is a grant unless it is defined otherwise.** A new endpoint added without a check inherits whatever the framework defaults to. → Make denial the default state and test that an unlisted action is refused.

**Duplicated checks drift silently.** Five copies of an admin test will disagree after the third policy change. → Centralize the decision in one policy function or engine called by every route.

**A per-item check on a list turns one decision into N.** The loop is both the leak and the latency, and filtering in code after fetching is the same bug. → Push the scope into the query so the database returns only the objects the caller may see.

## What good looks like

Every request that touches an object checks that *this* caller may act on *that* object. A new endpoint
with no explicit rule is unreachable, not open.

## How to

1. Enforce at the server, per request, against the authenticated principal. Three substitutes that are
   not checks: a hidden form field, a client-side route guard, and an `is_admin` flag the client sends.
2. Check the **object**, not only the route. `GET /invoices/{id}` must verify the caller may see that
   invoice. A role check on the endpoint authorizes the wrong thing — the IDOR class, CWE-639.
3. Deny by default. The absence of a rule is a denial, and a test asserts it.
4. Centralize the decision. Scattered `if user.role == "admin"` calls drift, and the drift stays
   invisible until an audit. One policy function or engine, called by every route.
5. Choose the model by the shape of the question:

   | Question | Model |
   |---|---|
   | Does this role permit this action? | RBAC |
   | Do these attributes satisfy a rule? | ABAC |
   | Is this user related to this object? | ReBAC (relationships) |
   | Is this the caller's tenant? | Row-level scoping |

6. Log the decision, not only the denial: who, what, on which object, allowed or not.

## Worked example

```
# wrong: the route is protected, the object is not
require_role("member")
invoice = db.invoice(id)
return invoice            # any member reads any invoice

# right: the object is part of the check
invoice = db.invoice(id, tenant=principal.tenant)
if not policy.can(principal, "read", invoice):
    raise Forbidden()
```

## Variations

- **Row-level security in the database** when one scoping rule applies to every query. Removes the
  chance of a forgotten `WHERE tenant_id = ?`, at the cost of debugging policy in SQL.
- **Capability tokens** (signed, scoped, short-lived) for delegated access — a share link, a third-party
  integration. The capability *is* the authorization; verify the signature and the scope.
- **Policy-as-code** (OPA, Cedar) when rules change without a deploy. Worth the infrastructure once the
  rule set outgrows a single function.
- **No rule needed** for public data with no per-user variation. A check there is theatre.

## Where this bends

Assumes the check can run per request. Per-item on a list is N queries, and the tempting fix — check once, filter in code — is the bug. `owasp-asvs`

## Signals you got it wrong

- An endpoint that lists objects filtered by tenant but fetches one by id without the tenant — the
  asymmetric check.
- Admin checks duplicated in five handlers, four of which agree.
- `403` where existence should stay hidden — see `domains/backend/guides/status-codes.md`.
- Authorization decided in the client and re-checked on the server with the same bug.
- A new endpoint reachable because nobody added a rule — deny-by-default was a slogan, not a default.
