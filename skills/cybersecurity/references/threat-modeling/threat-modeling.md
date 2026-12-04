# Threat Modeling

## The artifact

A threat model is one page: a data-flow diagram, a table of threats, and a table of decisions. Anything
longer is not read, and anything shorter has skipped the enumeration.

## Data-flow diagram

Four symbols only:

```
[ process ]      code that runs
(( datastore ))  where data rests
= external =     a user, or a system you do not control
---->            data flow, labelled with what it carries
- - -            trust boundary
```

Draw the boundaries **first**. A boundary is anywhere the trust level changes:

- Browser → server (the largest one, always).
- Service → service, when they have different permission levels.
- Application → database, when the app is less trusted than the DB's role allows.
- Your system → third-party API.
- Public network → private network.
- Tenant A's data → tenant B's data (a logical boundary, and the one most often forgotten).

Every flow that crosses a boundary must be authenticated, authorized, validated, and — if it carries
personal data — encrypted.

## STRIDE per boundary

For each boundary, ask the six questions. The point is completeness, not ceremony.

| Threat | Question | Typical control |
|---|---|---|
| **S**poofing | Can someone claim to be another identity? | Strong authentication, signed tokens, mTLS |
| **T**ampering | Can data be modified in transit or at rest? | Integrity checks, TLS, signatures, write authorization |
| **R**epudiation | Can an actor deny having done it? | Append-only audit log with correlation ids |
| **I**nformation disclosure | Can data be read by someone not entitled? | Encryption, authorization on read, minimal response fields |
| **D**enial of service | Can someone make it unavailable or expensive? | Rate limits, quotas, bounded work, timeouts |
| **E**levation of privilege | Can someone gain permissions they were not granted? | Server-side authorization on every request, least privilege |

Write "not applicable, because …" for the ones that do not apply. Silently skipping a letter is how a
threat model becomes a false assurance.

## Attack trees

For the one or two threats that scored highest, expand the path:

```
Goal: read another tenant's invoices
├── Guess an invoice id
│   ├── Ids are sequential          → mitigated: UUIDv7 + authorization check
│   └── Ids leak in a URL           → open: referrer policy, and ids in emails
├── Manipulate the tenant filter
│   ├── tenant_id from a header     → mitigated: derived from session
│   └── tenant_id from a query param→ OPEN — this is the finding
└── Abuse an admin endpoint
    └── Admin check client-side only → OPEN — critical
```

The tree's value is the branches marked OPEN. Those are the work.

## Ranking

Do not average scores. Ask, in order:

1. **What does the attacker gain?** Data, money, control, or nothing.
2. **How cheap is the attack?** Unauthenticated and scriptable is cheapest. Requires an insider is
   expensive.
3. **Who can reach it?** Internet, authenticated user, internal network, local only.
4. **Is it detectable?** Silent and repeatable is worse than loud and one-shot.

A practical ordering: unauthenticated + internet-reachable + silent + data-exposing is first, regardless
of what a score says.

## Control mapping

For each accepted threat, name:

| Field | Content |
|---|---|
| Control | The specific mechanism, not the category |
| Where | The component or line that implements it |
| Failure mode | What happens when the control fails — closed or open |
| Test | How you would prove it works |
| Owner | A person, not a team |

"The WAF" is not a control for "SQL injection"; parameterized queries are.

## Residual risk

End the model with the risks that remain, each with:

- What it is, in one sentence.
- Why it is being accepted (cost, likelihood, compensating control).
- Who accepted it.
- What would change the decision.

A threat model with no residual risk is either a trivial system or a dishonest document.

## Review cadence

Re-model when: a new trust boundary appears, a new data class is handled, an external integration is
added, or the authorization model changes. Otherwise annually. A threat model of last year's
architecture is a historical document.
