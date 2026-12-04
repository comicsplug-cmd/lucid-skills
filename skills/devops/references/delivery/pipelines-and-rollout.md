# Pipelines and Rollout

## Pipeline stages

```
lint → unit test → build artifact → scan → integration test → deploy staging → smoke → promote → production
```

Rules that make a pipeline a gate rather than theatre:

1. **Build once, promote the artifact.** Rebuilding for production means the tested artifact is not the
   deployed artifact.
2. **Fail fast, cheaply.** Lint and unit tests before the ten-minute build.
3. **Cache dependencies, not artifacts.** A cached build output is a stale artifact waiting to ship.
4. **Every stage is reproducible locally.** A stage that only works in CI is a stage nobody can debug.
5. **No manual approval on the routine path.** Approval fatigue turns gates into clicks. Reserve
   approval for genuinely irreversible steps.
6. **The pipeline owns the version.** A version derived from a human's memory is wrong eventually.

## Artifact identity

- Tag with the commit SHA, plus a semantic version for humans.
- Pin by digest in the deployment manifest.
- Sign the artifact and store provenance (SBOM + build attestation) alongside it.
- An artifact you cannot identify cannot be rolled back to.

## Rollout strategies

| Strategy | How | Use when | Cost |
|---|---|---|---|
| **Rolling** | Replace instances gradually | Default; backward-compatible changes | Two versions run simultaneously |
| **Blue-green** | Full parallel environment, switch traffic | Instant rollback matters more than cost | Double capacity briefly |
| **Canary** | Small traffic slice, observe, expand | Risk is real and metrics are trustworthy | Requires good metrics and automated analysis |
| **Feature flag** | Deploy dark, enable for a subset | The change is user-visible and separable | Flag debt; must be removed |

The cheapest rollback is a feature flag: turning it off takes seconds and does not require a deploy. Use
flags for user-visible behavior changes, and delete them once the change is permanent — a flag left for a
year is a second code path nobody tests.

### Backward compatibility during rollout

Two versions run at once during any rolling deploy. Therefore:

- **Additive schema changes only** (`database`'s expand-contract).
- **API changes must be readable by the old version** for the rollout window.
- **Never remove a field in the same deploy that stops writing it.**

## Rollback

Before the rollout, write down:

- The exact command or button.
- The artifact or flag state to return to.
- Whether the change is data-mutating, and therefore not rollback-able by code alone.
- The signal that triggers a rollback, and who decides.

A rollback that has not been executed once is a hypothesis. Execute it in staging.

## Health and smoke checks

- **Smoke test after deploy**: one authenticated request through the real path, not just a health
  endpoint. A service can be healthy and broken.
- **Watch the error rate and latency for one full traffic cycle** before declaring success.
- **Automatic rollback** on a defined threshold is better than a human noticing — but only if the
  threshold does not fire on normal variance.

## Runbooks

Every alert links to a runbook containing:

1. **What this alert means**, in one sentence a tired person can read.
2. **The first three things to check**, in order, with the exact command.
3. **The decision**: what makes this an incident, and who to escalate to.
4. **The mitigation**, including the rollback command.
5. **What not to do** — the tempting action that makes it worse.

A runbook is tested by someone who did not write it, during business hours, before it is needed at 3am.

## Post-incident

- Timeline from the logs, not from memory.
- One primary cause, and the contributing factors that let it reach production.
- Actions with owners and dates. An action without an owner is a wish.
- Blameless: the question is what made the mistake possible, not who made it.
