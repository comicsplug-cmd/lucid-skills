# Containers and Orchestration

## Dockerfile

```dockerfile
# syntax=docker/dockerfile:1
FROM rust:1.83-slim AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /src/target/release/service /service
USER nonroot:nonroot
EXPOSE 8080
ENTRYPOINT ["/service"]
```

What each line is doing:

- **Pinned base** — a digest is better than a tag; a tag can move under you.
- **Dependency layer before source** — `Cargo.toml`/`Cargo.lock` copied first so the dependency build
  is cached when only source changes. The same idea applies to `package.json`, `go.mod`, `pom.xml`.
- **`--locked`** — the build fails if the lockfile is out of date, instead of silently resolving new
  versions.
- **Distroless runtime** — no shell, no package manager, no `curl` for an attacker to use. If you need
  a shell to debug, use a debug variant in staging, not in production.
- **`USER nonroot`** — the single highest-value line in the file.

## Kubernetes essentials

```yaml
spec:
  containers:
    - name: service
      image: registry/service@sha256:...
      securityContext:
        runAsNonRoot: true
        readOnlyRootFilesystem: true
        allowPrivilegeEscalation: false
        capabilities: { drop: ["ALL"] }
      resources:
        requests: { cpu: 100m, memory: 128Mi }
        limits:   { memory: 256Mi }        # no CPU limit: throttling hurts latency
      readinessProbe:
        httpGet: { path: /readyz, port: 8080 }
        periodSeconds: 5
      livenessProbe:
        httpGet: { path: /healthz, port: 8080 }
        periodSeconds: 20
        failureThreshold: 3
      startupProbe:
        httpGet: { path: /healthz, port: 8080 }
        failureThreshold: 30
```

### Probes

| Probe | Question | Wrong answer causes |
|---|---|---|
| **Startup** | Has it finished booting? | Slow starts killed before ready |
| **Readiness** | Should it receive traffic? | Traffic to an instance that cannot serve |
| **Liveness** | Is it wedged beyond recovery? | Restart loops that turn a partial outage into a total one |

Rules:

- Liveness must not check downstream dependencies. If the database is down, every pod restarting does
  not help — it removes the instances that could have served cached or degraded responses.
- Readiness may check dependencies, because removing an instance that cannot serve is correct.
- No `initialDelaySeconds` guesswork when a startup probe exists.

### Resources

- **Requests** determine scheduling. Too low: the node is oversubscribed and everything is slow.
- **Memory limits**: exceeding them is an OOM kill. Set them, and size the runtime's heap below the
  limit — a JVM or Node process that thinks it has the node's memory will be killed.
- **CPU limits**: throttling is invisible in CPU metrics and shows up as latency. Prefer requests plus
  no hard limit for latency-sensitive services.
- **PodDisruptionBudget** so a node drain cannot take the whole service down.

## Terraform

- **Remote state with locking.** Local state is one laptop away from a lost infrastructure.
- **One state per environment.** A shared state means a staging plan can propose a production change.
- **`plan` is a review artifact.** Read it; the diff is the change.
- **Pin provider versions**; an unpinned provider upgrades itself during an incident.
- **`prevent_destroy`** on stateful resources: databases, buckets, DNS zones.
- **Drift is a finding.** If `plan` shows changes nobody made, someone changed production by hand.

## IAM

```json
{
  "Effect": "Allow",
  "Action": ["s3:GetObject"],
  "Resource": "arn:aws:s3:::app-uploads/*"
}
```

- Scope to the resource ARN, never `"*"`.
- One role per workload, not one role per account.
- Prefer workload identity / IRSA over static keys baked into the environment.
- Grant `s3:PutObject` without `s3:DeleteObject` where deletion is not needed.
- Review permissions quarterly; unused grants are attack surface with a friendly name.

## Secrets

- Mounted from a secret manager at runtime, or injected as a file — never as a build argument, never in
  the image, never in a values file.
- Rotatable without a rebuild: the application re-reads on restart, and the rotation is a documented
  procedure.
- Encrypted at rest in the cluster (`Secret` is base64, not encryption).
- A leaked secret is rotated, not deleted — deletion does not un-leak it.
