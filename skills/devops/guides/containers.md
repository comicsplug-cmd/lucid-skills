---
id: containers
component: containers
domain: devops
summary: Build a small image that runs as a non-root user and carries no build tools.
load_when: Writing a Dockerfile, or an image is large, slow to pull, or flagged by a scanner — "my image is 2GB".
bends_when: the image needs a build tool at runtime — the multi-stage build still ships it, and the size argument loses to the feature
sources: [oci-image-spec, k8s-docs, learnk8s]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**A toolchain in the final image is a permanent attack surface.** Compilers and caches carry CVEs and shells even when the application never uses them. → Build in one stage and copy only the artifact into the runtime stage.

**Layer order decides what a code change invalidates.** Dependencies installed after the source copy are reinstalled on every edit. → Put dependency manifests and their install step before the source.

**A mutable tag is not a version.** A tag can resolve to different bytes tomorrow, so the same Dockerfile produces a different image. → Pin the base by digest and keep layers minimal.

**Root inside a container is root on the host if isolation fails.** The namespace boundary is the only thing standing between them. → Create and use a non-root user and prefer a runtime base with no shell.

**A process that ignores SIGTERM is killed mid-request.** The grace period ends with work in flight and the orchestrator sees a clean restart it did not earn. → Handle SIGTERM by stopping acceptance and draining, and publish a health check.

## What good looks like

The image contains the application and its runtime, nothing else. It runs as a non-root user, has a
pinned base, and its layers are ordered so a code change does not re-download the world.

## How to

1. Use a multi-stage build. The build stage carries compilers and caches; the final stage copies only the
   artifact — an image with a toolchain is an image with a toolchain's vulnerabilities.
2. Order layers by change frequency: dependencies before source. `COPY package.json` + install, then
   `COPY . .`. Reversing this reinstalls dependencies on every code change.
3. Pin the base image by digest, not by tag. `node:22` moves; `node:22@sha256:...` does not.
4. Run as a non-root user: create one in the Dockerfile and `USER` it. A container running as root is
   root on the host if the isolation fails.
5. Add a `.dockerignore` covering `.git`, `node_modules`, build output and secrets. Without it `COPY . .`
   sends all of it into a layer.
6. Set `HEALTHCHECK` or the platform's probe, and handle `SIGTERM` — stop accepting, drain,
   exit. A process that ignores `SIGTERM` is killed after the grace period with requests in flight.
7. Use a distroless or minimal runtime base where the language supports it: fewer packages means fewer
   CVEs, and no shell for an attacker.

## Worked example

```dockerfile
FROM node:22@sha256:... AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build && npm prune --omit=dev

FROM gcr.io/distroless/nodejs22-debian12@sha256:...
WORKDIR /app
COPY --from=build /app/node_modules ./node_modules
COPY --from=build /app/dist ./dist
USER nonroot
EXPOSE 3000
CMD ["dist/server.js"]
```

## Variations

- **Buildpacks** instead of a Dockerfile when the platform is standard. Less control, fewer hand-rolled
  mistakes.
- **Alpine** for a small base with a shell — smaller than Debian, larger than distroless, and it uses
  musl, which surprises native modules.
- **Single-stage** for a throwaway local image where size does not matter. In production it ships the
  build toolchain and every CVE in it.
- **Sidecar for a shell** during debugging rather than adding one to the image permanently.

## Where this bends

Assumes the build tool is not needed at runtime. Where it is, the multi-stage build still ships it. `oci-image-spec`

## Signals you got it wrong

- An image over 1 GB for a service with a 20 MB binary — build stage leaked into the final stage.
- Every code change reinstalls dependencies — layer order is wrong.
- The container runs as root — check with `id` inside it.
- Pods killed at the grace period with 502s — the app ignores `SIGTERM`.
- A scanner reporting hundreds of CVEs in packages never imported — the base is too fat.
