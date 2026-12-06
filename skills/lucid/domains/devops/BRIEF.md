---
name: devops
scope: Build, ship, run, respond: pipelines, images, rollout, incidents.
description: |
  How-to guidance for CI/CD pipeline structure, container image construction, deployment
  rollout strategies and rollback, runtime configuration and secrets injection, and incident
  response with SLO-based alerting. Use when writing a pipeline, writing a Dockerfile,
  choosing a rollout strategy, wiring config into a service, or responding to an outage.
---

# DevOps

Five guides. Search, then read the one that matches.

```sh
lucid search "canary abort signal" --domain devops
lucid retrieve devops/rollout
```

What runs where, and how it gets there. Application behaviour inside the process is `backend`;
credentials as a class are `security`; the schema is `database`.

Image tags are mutable and `latest` is not a version — pin by digest where the deploy actually reads it.
