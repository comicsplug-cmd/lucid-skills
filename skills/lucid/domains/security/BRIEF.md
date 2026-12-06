---
name: security
scope: Identity, authorization, secrets, injection, and supply chain.
description: |
  How-to guidance for threat modelling, authentication and session design, authorization
  models, secrets handling, input validation and injection classes, and dependency
  supply-chain risk. Use when a feature touches identity, money, personal data, or a trust
  boundary — and when triaging a vulnerability report or an audit finding.
---

# Security

Six guides. Search, then read the one that matches.

```sh
lucid search "object level authorization" --domain security
lucid retrieve security/authorization
```

The guides state technique. For a verification checklist, cite **OWASP ASVS 5.0.0** by chapter rather
than paraphrasing it — a paraphrase of a standard drifts from the standard.

Error bodies and status codes belong to `backend`; schema and query safety belong partly to
`domains/backend/guides/errors.md` and `standards/security.md`.
