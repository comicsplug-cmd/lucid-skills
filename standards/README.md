# Standards

Read when a guide cites one. **Not a gate.** Nothing here blocks work; these are the facts and
thresholds a guide would otherwise have to restate in every domain.

Cited by relative path from a guide, e.g. `` `standards/security.md` §2 ``. `lucid check` verifies that
every backticked `standards/…` path resolves, because a citation to a file that no longer exists is
how the previous version of this repository ended up ranking every skill below a missing document.

| Standard | Covers |
|---|---|
| `security.md` | Secrets, authorization checks, input boundaries, error leakage |

## Why a shared directory

Fourteen domains each restating the same secret-handling rule produces fourteen versions that drift.
One file, cited fourteen times, cannot drift from itself.
