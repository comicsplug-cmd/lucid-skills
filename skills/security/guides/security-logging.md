---
id: security-logging
component: security-logging
domain: security
summary: Record the decision — who, what, on which object, allowed or denied — in a store the application cannot rewrite.
load_when: Adding audit trails or investigating an incident — "we can see the request but not who made it or what they touched".
bends_when: the log ships to the application's own database or cloud account — whoever owns the app owns the record of what they did
sources: [owasp-cheatsheets, owasp-asvs, tldrsec]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**An access line is not an audit record.** A request log says a request happened but not who acted on which object or under which policy. → Log the decision with actor, action, object, outcome and time.

**A log the application can edit is not evidence.** If the same credentials that run the app can delete the record, an attacker who owns the app owns the history. → Write to a separate account with write-only credentials and no delete permission.

**Identifiers change; stable ids do not.** An email or display name in an audit record breaks the trail when the user renames themselves. → Record the actor by immutable id and correlate with a request id shared with application logs.

**Logging a secret turns the audit trail into a second breach.** A token or password value in a log line is copied into every downstream system. → Log a token id or hash prefix and the fact a field was submitted.

**Volume is a poor signal for an attacker's behaviour.** A single denied access to an unrelated object matters more than a thousand routine failures. → Alert on patterns: repeated failures for one account, privilege changes outside a window, access to objects with no relationship to the actor.

## What good looks like

Authentication, authorization and data access each leave a record naming the actor, the action, the object, the outcome and the time. The application writes but cannot edit or delete. A reviewer can reconstruct one user's session without access to the production database.

## How to

1. Log the decision, not the request. A line saying `GET /invoices/812 200` is access logging; an audit line says which user, which invoice, under which policy, allowed or denied.
2. Cover the events that matter: login success and failure, MFA challenge, token refresh, logout, password and permission change, export, deletion, and every denial.
3. Record the actor by stable id, never by email or display name — both change, and the audit must survive the change.
4. Keep secrets out. Log a token's id or a hash prefix, never the token; log that a password field was submitted, never its value.
5. Make the store append-only: a separate account or bucket, write-only credentials for the application, and no delete permission for anyone who deploys it.
6. Correlate with a request id present in both the application log and the audit record, so one investigation joins them.
7. Alert on patterns rather than volume: repeated failures for one account, a privilege change outside the change window, access to a record the actor has no relationship with.

## Worked example

```json
{
  "ts": "2026-12-08T09:14:02Z",
  "request_id": "req_7f3a",
  "actor": { "id": "u_812", "type": "user", "session": "s_19" },
  "action": "invoice.read",
  "target": { "type": "invoice", "id": "inv_4471", "owner": "u_204" },
  "decision": "deny",
  "policy": "invoice.owner_or_admin"
}
```

`owner` next to `actor` is what makes an anomalous access visible without a second query.

## Variations

- **Retention is a legal question**: 90 days hot for investigation, years cold for regulated data, and the schedule should name the obligation that set it.
- **Erasure requests** and audit retention conflict; the usual resolution is to keep the audit record and pseudonymise the actor, not to delete the trail.
- **Hash chaining** makes tampering detectable — each record carries the hash of the previous one — at the cost of write serialisation.
- **SIEM ingestion** is a consumer, not a substitute: ship the records, keep an authoritative copy you control.

## Where this bends

Assumes the store is out of reach. Where logs land in the application's own database or cloud account,
compromising the app compromises the evidence; the sink needs a different trust boundary. `tldrsec`

## Signals you got it wrong

- Only access logs, with no actor beyond an IP address.
- An audit table the application role can `UPDATE` and `DELETE`.
- Tokens or passwords appearing in log lines, usually via a request body dump.
- A retention policy of "forever" because nobody decided.
- Denials not logged, so an attacker's failed attempts are invisible while the successful one is recorded.
