# Reference Index — Android Engineering

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Compose | `references/compose/` | 1 | 800 |
| Persistence | `references/persistence/` | 1 | 800 |

Total: **~1600 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/compose/compose-and-state.md` | UDF contract, state hoisting, stability and recomposition, side effects, previews | Building or debugging Compose UI | 800 |
| `references/persistence/lifecycle-and-persistence.md` | Coroutine scopes, lifecycle collection, Room and migrations, WorkManager, startup | Persistence, background work, lifecycle bugs | 800 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
