---
id: config
component: config
domain: devops
summary: Keep configuration in the environment, so the same artifact runs anywhere.
load_when: Adding a setting, an endpoint, a credential, or a per-environment difference — "it works on my machine but not on the server".
bends_when: the configuration is a secret — the environment becomes a leak path and the artifact stops being portable
sources: [12factor, k8s-docs]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**One artifact deployed everywhere is what makes a deploy reproducible.** A branch or file per environment means the thing tested is not the thing shipped. → Keep differences as runtime values and rebuild nothing between environments.

**A value with one possible value is indirection, not configuration.** A variable that never varies adds a place to set it wrong. → Keep it in code as a default and reserve environment overrides for real differences.

**When a required value is discovered, the failure has already moved.** A missing variable read on the first request becomes a confusing outage instead of a clear boot failure. → Validate required values at startup with types and fail with a list.

**A secret in the environment turns the process table and logs into leak paths.** Environment values are readable by more of the system than a scoped secret store. → Keep secrets in a secret manager and give them different lifetimes from ordinary config.

**A console edit has no history and no reviewer.** Configuration changed outside the pipeline drifts from the repository and nobody can say when. → Route config changes through the same reviewable pipeline as code and namespace names consistently.

## What good looks like

One artifact deploys to every environment. The differences are values supplied at runtime, not branches
in the code or files baked into the image.

## How to

1. Put configuration in environment variables, not files committed per environment — Twelve-Factor's
   third factor: config is what varies between deploys.
2. Validate configuration at startup and fail loudly. A missing variable discovered on the first request
   is an outage with a confusing error; discovered at boot it is a crash loop with a clear message.
3. Separate the three kinds of value, because they have different lifetimes and audiences:

   | Kind | Example | Where |
   |---|---|---|
   | Config | `PORT`, `LOG_LEVEL`, feature defaults | env var, in the repo as a default |
   | Secret | API key, DB password | secret manager, never in the repo |
   | Build identity | version, commit sha | baked into the image at build |

4. Keep defaults in the code and overrides in the environment. A default in code is documented and
   testable; a default in a deployment manifest is invisible to the developer running locally.
5. Name consistently and namespace: `APP_DB_HOST` not `DBHOST` beside `db_host`. A typo in an
   unvalidated variable is a silent fallback to a default.
6. Change config through the same pipeline that changes code, where it is reviewable. A value edited in
   a console at 2am has no history.

## Worked example

```python
REQUIRED = {
    "DATABASE_URL": str,
    "PORT": int,
    "LOG_LEVEL": str,
}

def load_config(env):
    missing = [k for k in REQUIRED if not env.get(k)]
    if missing:
        raise SystemExit(f"missing required config: {', '.join(missing)}")
    return {k: t(env[k]) for k, t in REQUIRED.items()}
```

Called before the server binds. A typo becomes a startup failure with a list, not a 500 an hour later.

## Variations

- **Config files** for genuinely large structured settings (a routing table, a policy bundle) — mounted
  read-only and versioned. Not for a single string that differs per environment.
- **Feature flags as config** when the value is per-tenant and changes without a deploy. Different
  lifetime from a connection string; different tool.
- **`ConfigMap` + `Secret`** in Kubernetes, mounted as env or files. Env is simpler; files suit large
  values and rotation without a restart.
- **No config** when a value never varies. A variable with one possible value is indirection for its own
  sake.

## Where this bends

Assumes configuration is not a secret. Where it is, the environment becomes a leak path and the artifact stops being portable. `12factor`

## Signals you got it wrong

- `if ENV == "production"` in application code — the artifact is not environment-agnostic.
- A `.env.production` committed to the repository, secrets included.
- A service that starts fine and fails on first use — config was read lazily and never validated.
- Two variables differing by case or underscore, one of them always empty.
- A console change nobody can find later — config drifted from the repository.
