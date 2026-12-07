---
name: backend
description: |
  Search tool for Backend practice. MANDATORY: run FIRST for any Backend task, before writing
  code or answering from memory. Trigger immediately for: REST, GraphQL, gRPC, endpoint, status code, error body, pagination, idempotency, versioning, retry, queue, timeout, observability. Do not trigger for:
  front-end rendering, schema internals, deployment, authentication policy.
---

# Backend

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "idempotent create retry" --domain backend
```

`components.tsv` lists what this domain covers, one row per component. Name the component the
task is in, and pass it with `--component`: a component is a filing cabinet inside this skill, not a
skill of its own, so the search still runs in the domain you already loaded. `lucid components
<domain>` prints which components have a guide and which are still empty.

Two to five words, naming the technique rather than the situation. The hits carry the guide in
the id, so the search routes as well as retrieves.

When the request arrived as a symptom rather than a technique — "it charged my customer twice" —
run `lucid symptoms "<the symptom>"` first. It matches only the guides' trigger conditions, so it
is precise, and it is the only search that works before the mechanism has a name.

### 2. Retrieve

```sh
lucid retrieve backend/idempotency#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

RFC 9457 (problem details) and RFC 9745 (Deprecation header) are published RFCs. `Idempotency-Key` is still an IETF draft, so cite it as one.

## Boundaries

Out of scope here: the schema is `database`; credentials and injection are `security`; deployment is `devops`.
