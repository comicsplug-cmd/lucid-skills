# Reference Index — Language Engineering

The index is `SKILL.md`. This file is the map. Nothing here is loaded automatically.

## Substrates

A substrate is one language. Load it only when the task enters that language — loading two because
the project "might" use both defeats the split.

| Substrate | Directory | Files | Status | ~Tokens |
|---|---|---|---|---|
| rust | `references/languages/rust/` | 9 | full | ~4,000 |
| python | `references/languages/python/` | 0 | unbuilt | — |
| go | `references/languages/go/` | 0 | unbuilt | — |
| typescript | `references/languages/typescript/` | 0 | unbuilt | — |
| kotlin | `references/languages/kotlin/` | 0 | unbuilt | — |
| swift | `references/languages/swift/` | 0 | unbuilt | — |
| c / cpp | `references/languages/c/` | 0 | unbuilt | — |

An **unbuilt** substrate is a declared gap, not an invitation to improvise. Say the substrate is
unbuilt and either build it or proceed with the language-agnostic discipline only, stating which
language-specific claims are unverified.

## Per-substrate layout

```
references/languages/<lang>/
├── README.md        the language's discipline document (what it is good at, how to write it well)
├── index.md         subdomain -> file -> ~tokens
└── <subdomain>/     deep material, one file per unit
```

## Cross-language material

Not yet written. Planned areas, each a directory under `references/`:

| Area | Covers |
|---|---|
| `selection/` | comparison matrix, constraint elicitation, cost of switching |
| `porting/` | behaviour-preservation method, test-first porting, FFI boundaries |
| `dependencies/` | evaluation criteria, supply-chain cost, vendoring policy |

## Adding a language

1. Create `references/languages/<lang>/` with `README.md` and `index.md`.
2. Add the substrate to `substrates:` and `depth:` in `manifest.yaml`.
3. Re-run `aiskill validate` — it recomputes depth from the files present.
4. No new agent, no new registry entry, no new wiki.
