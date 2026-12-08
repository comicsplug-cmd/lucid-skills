---
id: pipelines
component: pipelines
domain: devops
summary: Make the pipeline the only path to production, and make it fast enough to trust.
load_when: Setting up CI, or a pipeline that is slow, flaky, or bypassed — "the build fails randomly".
bends_when: the pipeline is the bottleneck — a forty-minute build gets bypassed and the bypass becomes the path to production
sources: [slsa, sre-book]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## What good looks like

One pipeline produces the artifact, tests it, and deploys it. Nothing reaches production by any other
route, and the whole thing finishes fast enough that people wait for it rather than working around it.

## How to

1. Order stages by cost, cheapest first: lint → unit → build → integration → deploy. A two-minute lint
   failure should not wait behind a twenty-minute integration suite.
2. Build the artifact **once** and promote it. Rebuilding per environment means the thing you tested is
   not the thing you shipped.
3. Cache what is deterministic — dependency downloads keyed by lockfile hash, build layers keyed by
   inputs. Cache nothing that could change without a key change.
4. Fail fast and loudly. A pipeline that reports success with skipped tests is worse than no pipeline,
   because it manufactures confidence.
5. Emit provenance: which commit, which builder, which inputs, and a digest of the artifact. SLSA
   describes the levels; even the first one — a signed statement of what was built — catches a
   surprising amount.
6. Keep secrets out of the pipeline definition, and scope tokens to the job that needs them.
7. Make the pipeline reproducible locally for the common cases. If the only way to run the tests is to
   push and wait, people push and wait instead of running them.

## Worked example

```
stages: lint → unit → build → integration → deploy
                          ↓
                    artifact:sha256 + provenance
                          ↓
        deploy(staging) → smoke → deploy(prod, same digest)
```

The digest is the identity. Staging and production run the same bytes, so a passing smoke test in staging
is evidence about production.

## Variations

- **Trunk-based with feature flags** instead of long-lived branches: the pipeline runs on every merge and
  the risk lives in the flag, not the merge.
- **Nightly full suite** for the slow tests, with a fast subset on every commit. Keeps the feedback loop
  short without dropping coverage.
- **Monorepo affected-only builds** when the repository is large. Building everything on every change is
  the usual reason pipelines get slow and then get bypassed.
- **Manual approval gate** for production on a small team. A gate is a decision point; it stops being one
  when it is clicked without reading.

## Where this bends

Assumes the pipeline is fast enough to keep. A forty-minute build gets bypassed, and the bypass becomes the path to production. `slsa`

## Signals you got it wrong

- A pipeline green for weeks while production breaks — the tests do not cover what ships.
- Different artifact per environment — staging tested one build, production got another.
- Median pipeline time over 15 minutes — people will start merging without waiting.
- Tests marked flaky and skipped rather than quarantined — coverage quietly shrinks.
- Secrets in the pipeline YAML, visible to anyone who can read the repository.
