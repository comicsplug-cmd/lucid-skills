---
id: resources
component: resources
domain: backend
summary: Name resources and operations so a client can guess the URL correctly.
load_when: Designing or reviewing URL paths, method choice, or operation names — "what should I call this URL".
bends_when: the operation is not a resource — `POST /approve` is honest, and forcing it into CRUD hides the intent
sources: [rfc9110, aip-122, husseinnasser, fowler-bliki]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A client predicts a URL from the nouns it has seen.** Consistency of naming is what makes an unread endpoint guessable. → Name the thing, keep it plural and lowercase, and let the method carry the verb.

**Containment is a relationship, not a hierarchy to exploit.** Nesting tells the reader the child cannot be addressed without the parent. → Nest one level and promote anything deeper to a top-level resource.

**A ruled transition is an action, not a field write.** The rules for voiding an invoice belong to the operation, not to whatever the form happens to send. → Expose the transition as an explicit action endpoint.

**An identifier that looks like a number becomes one to the client.** Clients do arithmetic on integers and assume the next one exists. → Keep ids opaque strings in the path regardless of the storage type.

## What good looks like

Nouns are resources, verbs are methods. A developer who has read one endpoint can guess the shape of the
next one without opening the docs.

## How to

1. Name the thing, not the action. `/invoices`, not `/getInvoices` or `/invoiceList`.
2. Let the method carry the verb. `POST /invoices` creates; `GET /invoices` lists.
3. Express containment by nesting: `GET /invoices/{id}/lines`. Two levels is the practical ceiling;
   deeper means the child deserves a top-level resource.
4. Use an explicit action when a state transition has rules: `POST /invoices/{id}/void` rather than
   `PATCH` with `{"status":"void"}`. The rules belong to the action, not to a field write.
5. Plural, lowercase, hyphens between words. `/payment-methods`, not `/paymentMethods`.
6. Let identifiers stay opaque strings in the path, even when they are integers internally.

## Worked example

| Good | Awkward | Why |
|---|---|---|
| `GET /invoices` | `GET /getInvoices` | The method already says get |
| `POST /invoices` | `POST /invoices/create` | Creation is the POST |
| `GET /invoices/{id}/lines` | `GET /invoiceLines?id=` | Containment belongs in the path |
| `POST /invoices/{id}/void` | `PATCH /invoices/{id}` | A ruled transition is an action |

## Variations

- **RPC-style actions** (`POST /v1/{resource}:verb`, as Google APIs do) when operations do not map to
  CRUD. Consistent, but a client cannot guess; it must read the docs.
- **Caller-scoped nouns** (`/me`, `/settings`) where identity lives in the token, so the path does not
  carry it.
- **Event-shaped endpoints** (webhooks, streaming) have no resource to name. Name the stream.
- **Versioned prefixes** (`/v1/`) are a contract boundary rather than decoration — see `versioning`.

## Where this bends

Assumes every operation is a resource. `POST /approve` is honest; forcing it into CRUD hides the intent. `aip-122`

## Signals you got it wrong

- A verb in a path where a method would do — `POST /invoices/{id}/update`.
- Nesting deeper than two levels — `/orgs/{o}/teams/{t}/projects/{p}/issues`.
- Pluralisation changing between collection and item — `/invoice/{id}` beside `/invoices`.
- Identifiers leaking type — `/invoices/12345` where the client starts doing arithmetic on the number.

## Not covered here

- Schema, indexes, transactions → `lucid search "schema and indexing"`
- Auth policy, threat models → `lucid search "authorization policy"`
- Rollout and scaling → `lucid search "pipeline rollout"`
