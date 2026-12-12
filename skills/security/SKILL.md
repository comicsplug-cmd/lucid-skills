---
name: security
lucid: domain
description: |
  Application security: authentication, authorization, sessions, cloud identity, cryptography, secrets, input validation and injection, output encoding, headers, dependency risk, security logging, threat modelling. Use when designing a trust boundary, reviewing how input and identity are handled, or assessing exposure. Not for: compliance paperwork, network perimeter design, or penetration-test logistics.
agent_created: true
---

# Security

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (12)

| Component | Principles | Knowledge |
|---|---|---|
| [Authentication](Authentication/Authentication.md) | 5 | 3 |
| [Authorization](Authorization/Authorization.md) | 5 | 4 |
| [Cloud Identity](Cloud Identity/Cloud Identity.md) | 5 | 2 |
| [Cryptography](Cryptography/Cryptography.md) | 6 | 4 |
| [Dependency Risk](Dependency Risk/Dependency Risk.md) | 5 | 4 |
| [Headers](Headers/Headers.md) | 5 | 3 |
| [Input Validation](Input Validation/Input Validation.md) | 5 | 4 |
| [Output Encoding](Output Encoding/Output Encoding.md) | 5 | 3 |
| [Secrets](Secrets/Secrets.md) | 5 | 2 |
| [Security Logging](Security Logging/Security Logging.md) | 5 | 3 |
| [Sessions](Sessions/Sessions.md) | 5 | 2 |
| [Threat Modelling](Threat Modelling/Threat Modelling.md) | 5 | 4 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: inspiration`. It is the only core principle in this domain and governs how the principles below are used: take it as inspiration for framing only; the principles below are floors it never overrides.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
