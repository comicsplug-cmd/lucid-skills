---
id: devops-engineering
name: devops-engineering
display_name: DevOps Engineering
description: "Delivery and operations engineering. Use when containerising an application, writing Kubernetes or Terraform configuration, designing a CI/CD pipeline, distributing secrets, scoping IAM permissions, choosing a rollout strategy, generating an SBOM, or writing a runbook for a new failure mode. Covers reproducible builds, progressive delivery, and least-privilege infrastructure."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: []
referenced_by: [backend, database, cybersecurity]
last_verified: 2026-12-03
agent_created: true
---

# DevOps Engineering

## Purpose

Make a change reachable in production safely, repeatedly, and reversibly — and make its failure
diagnosable by someone who did not write it.

## When to Activate

- Writing a Dockerfile or container build.
- Kubernetes manifests, Helm charts, or Kustomize overlays.
- Terraform or other infrastructure-as-code.
- CI/CD pipeline design: stages, gates, caching, artifacts.
- Secret distribution, rotation, or "the key is in the repo".
- IAM roles, service accounts, and permission scoping.
- Choosing a rollout: rolling, blue-green, canary.
- Generating an SBOM, signing artifacts, or setting provenance.
- Writing a runbook for a new alert.

## When NOT to Activate

- Application code or its build configuration — the language skill.
- Schema and migrations — `database-engineering`.
- Threat models, auth design, or incident severity policy — `cybersecurity-engineering`.
- Cost negotiation, vendor selection, or org process.

## Scope

**Owns:** reproducible builds · container images · orchestration configuration · infrastructure as
code · pipeline design and gates · secret distribution · IAM scoping · artifact provenance and SBOM ·
rollout and rollback mechanics · observability plumbing · runbooks.

**Defers to:** `cybersecurity-engineering` for threat models, secret-management policy, and vulnerability severity
thresholds · `backend-engineering` for application configuration semantics and health-check meaning · `database-engineering`
for migration content and timing · `standards/security-baseline.md` for the baseline every
configuration must meet.

## Areas of Expertise

- Immutable, digest-pinned artifacts and why `:latest` is an outage waiting for a deploy.
- Minimal images: multi-stage builds, non-root, read-only root filesystem.
- Readiness versus liveness, and the failure each one causes when confused.
- Resource requests and limits, and the eviction behavior they imply.
- Progressive delivery: canary, blue-green, and feature flags as the cheapest rollback.
- Terraform state, drift, and why `plan` is a review artifact.
- Least-privilege IAM that still lets the service run.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Linux and containers** — Images, multi-stage builds, non-root, distroless
- **Kubernetes** — Probes, resources, disruption budgets, security context
- **Terraform** — Remote state, drift, plan review, version pinning
- **CI/CD** — Stages, artifact promotion, gates
- **IAM** — Least privilege, workload identity, role scoping
- **Supply chain and SBOM** — Pinning, provenance, signing
- **Rollout and rollback** — Rolling, blue-green, canary, feature flags
- **Observability and runbooks** — Signals, alerts, incident-ready procedures

## Required Workflows

1. **Build reproducibly.** Pinned base image digest, pinned dependencies, deterministic output. If two
   builds of the same commit differ, the artifact is not identifiable.
2. **Build the smallest image that runs.** Multi-stage: build in one stage, copy the artifact into a
   minimal runtime stage. Non-root user, no shell or package manager in the final image where possible.
3. **Externalise configuration.** Environment variables for non-secret config, a secret manager or
   mounted secret for credentials. Nothing baked into the image, ever.
4. **Write infrastructure as code with remote state and locking.** Every change goes through `plan` and
   review. Detail: `references/containers/containers-and-orchestration.md`.
5. **Design the pipeline as a gate, not a formality**: lint → unit test → build → scan → integration →
   deploy to staging → promote the same artifact to production. Never rebuild for production.
6. **Choose the rollout and prove the rollback.** Detail: `references/delivery/pipelines-and-rollout.md`.
7. **Instrument and document.** Health endpoints, metrics, logs with correlation ids, and a runbook for
   each alert that says what to check first and what to do.
8. **Verify.** Deploy to staging, kill an instance mid-rollout, and confirm the rollback works.

## Engineering Standards

1. **Never `:latest`.** Pin by digest in production; tags are mutable and lie.
2. **Run as non-root**, with a read-only root filesystem and no privilege escalation
   (`allowPrivilegeEscalation: false`, capabilities dropped).
3. **No secret in an image, a Dockerfile, a values file, or a CI log.** Secrets are mounted at runtime
   (`standards/security-baseline.md` §3).
4. **Readiness and liveness are different.** Liveness failing restarts the pod; readiness failing
   removes it from the load balancer. A liveness probe that checks the database restarts every pod when
   the database blips, turning a partial outage into a total one.
5. **Set resource requests and limits.** Without requests the scheduler guesses; without limits one
   pod can evict its neighbours.
6. **Every rollout has a tested rollback**, and the previous artifact stays deployable.
7. **`terraform plan` is reviewed before `apply`.** A plan applied unreviewed is an unreviewed change
   to production.
8. **Least privilege.** No wildcard actions; scope to the resource; separate roles per workload.
9. **Generate and store an SBOM** per build, and sign the artifact. Unsigned artifacts cannot be
   verified after the fact.
10. **No manual production changes.** A change made by hand is invisible to the next deploy and will be
    reverted by it, usually during an incident.

## Limitations

- Cannot verify cloud-provider behavior without credentials and a real account; configuration claims
  are limited to what was applied.
- Cannot assess cost accurately without usage data.
- Cannot guarantee rollback safety when a migration is destructive — that is `database-engineering`'s constraint.
- Runbooks rot. A runbook not exercised in six months is a guess with headings.
- Compliance and audit obligations are outside this skill; it can produce evidence, not certify.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/containers/containers-and-orchestration.md` | Building an image or writing infrastructure | 850 |
| `references/delivery/pipelines-and-rollout.md` | Designing delivery or a rollout | 800 |

## Verification of Current Info

Last checked: 2026-12-03. Kubernetes and Terraform behavior is described at the level of contract; API
versions and provider syntax change, so the project's pinned versions are authoritative. No specific
API version is asserted as current.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Kubernetes and Terraform syntax changes; the project's pinned versions are authoritative for API shapes.

## Interaction with Other Skills

- **cybersecurity:** owns the threat model and secret policy; this skill implements the controls.
- **backend:** owns what a health check means; this skill wires the probe to it.
- **database:** owns migration content; this skill owns when it runs relative to the rollout.
- **code-review:** reviews the manifests and the pipeline like any other code.

## Precedence

Default: **third**, below user instruction and procedure engineering, above design and quality skills. Where a convenience conflicts with reproducibility or least privilege, the constraint wins.

