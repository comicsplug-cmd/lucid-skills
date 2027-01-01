# Lucid Skills — invariant-structure frameworks that guide AI models

[![CI](https://github.com/comicsplug-cmd/lucid-skills/actions/workflows/ci.yml/badge.svg)](https://github.com/comicsplug-cmd/lucid-skills/actions/workflows/ci.yml)

Lucid Skills gives an AI coding agent a compact, verifiable body of **43 invariant-structure frameworks** and a **capability-index router** that selects the right ones for the task at hand. Everything is machine-readable proto3 (text or deterministic binary wire), delivered by a zero-dependency, pure-safe-Rust CLI.

The core idea: a model does not need more prose skills. It needs the **structural constraints** that govern its inputs, tools, and reasoning — stated conditionally, with the forbidden cases made explicit, plus a convention/handle that has a binary verification criterion. Delivery and discovery are already solved; this repo is the content engine.

## How it helps a model, exactly

1. **Discovery by capability, not by keyword hunt.** The installed `lucid-router` skill holds only a 43-entry capability index (`framework_id` + one-line capability). At each tool boundary the harness invokes the router; it selects at most 3 relevant framework IDs. No signals, guides, or knowledge live in the router.
2. **Complete, unfiltered delivery.** `lucid deliver <framework-id>...` loads the router-selected packs and emits full `LoadPayload`s to the model: conditional core, primitives, composition rules, forbidden set, contingent scope marker, instantiations, and all guides. The model never self-serves or hunts for guides.
3. **Core + constraint bite + falsifiable handle.** Each framework states an invariant core ("Relative to ..."), its primitives and composition rules, and what the structure **forbids**. Each guide is a convention that cites a specific `Core.forbidden` entry, states the violation and consequence, and declares a `verify` criterion with a limit. The model gets a testable handle, not vague advice.
4. **Conventions separated from structure.** A three-layer split — invariant core, contingent instantiation (scope marker), convention layer — keeps biology, hardware, notation, units, and standards from being mistaken for universal law. Guides bind a convention to the core constraint it operationalizes.
5. **Verbatim, sourced evidence.** Knowledge records carry verbatim quotes (≥40 chars) with locators and retrieval dates from authoritative sources (WCAG, ISO, IPA, BIPM SI, IASB, Nash, Shannon, Kolmogorov, Pearl, Turing, Strang, Munkres, Boyd, Pierce, Herlihy & Wing, Gilbert & Lynch, Parnas, Moggi, Plotkin & Pretnar, Necula, Bazel, and textbooks).

Concrete failure modes this prevents: assuming perceived intensity is linear in physical intensity; treating IPA symbols as fixed waveforms; parsing nested syntax with regular expressions; conditioning on a collider and calling the association causal; treating a high hit rate as sensitivity; adding retries to a delayed feedback loop without gain margin; exceeding rank through a bottleneck; combining incompatible units or naive timestamps as global instants; assuming a flat map preserves area, shape, distance, and direction at once; assuming a well-typed program cannot get stuck while an unchecked escape hatch exists; reusing a cached build artifact whose declared inputs are incomplete; expecting error correction beyond the code's minimum distance; treating a projective transform as preserving metric ratios.

## The cover set (43 frameworks, 6 tiers)

| Tier | Role | Frameworks |
|---|---|---|
| 1 — Perceptual anchors | Grounding for sensory input (one per sense) | color-theory, harmonic-acoustic-theory, phonetics-phonology, psychophysics |
| 2 — Language & symbolic competence | Parsing, verifying, inferring in a workspace | formal-language-theory, formal-logic, number-theory, information-theory, coding-theory, type-theory, program-semantics, program-verification |
| 3 — Structural | Shapes of data and systems | graph-theory, order-lattice-theory, linear-algebra-vector-spaces, topology, group-symmetry-theory, representation-theory, projective-geometry, concurrency-and-distribution, software-composition |
| 4 — Reasoning & uncertainty | Inference, causality, limits of computation | probability-theory, causal-inference, computability-complexity-theory, program-analysis |
| 5 — Change & action | Evolution, closed-loop action, tradeoffs | dynamical-systems-chaos, control-theory, optimization-constraint-theory, decision-theory, state-and-effects |
| 6 — Domain (as needed) | Engaged only in the matching domain | mechanics-statics-load, thermodynamics, fluid-dynamics-transport, optics-wave-propagation, biomechanics-kinematics, evolutionary-dynamics, game-theory, metrology, accounting-conservation-of-value, timekeeping, cartography, radiative-transfer, build-systems |

Categories are build-time classifiers only — no routing weight, no runtime dependencies, never a routing key.

## Install (Linux / macOS)

```sh
curl -fsSL https://codeberg.org/comicsplug-cmd/lucid-skills/raw/branch/main/distribution/install.sh | sh
```

## Install (Windows PowerShell)

```powershell
irm https://codeberg.org/comicsplug-cmd/lucid-skills/raw/branch/main/distribution/install.ps1 | iex
```

Installs the `lucid` binary (`~/.local/bin` on Linux/macOS, `%LOCALAPPDATA%\lucid\bin` on Windows) and the compact `lucid-router` skill into `~/.workbuddy/skills`. Then install frameworks explicitly:

```sh
lucid install --frameworks color-theory,graph-theory --router --root ~/.workbuddy/skills
# or install all 43:
LUCID_ALL=1 sh distribution/install.sh
```

## CLI commands

All input and output is proto3 text format or deterministic binary wire.

| Command | Output |
|---|---|
| `lucid index` | `RouteIndex` — 43 capability entries, budget 3 |
| `lucid route <id>...` | `RouteReport` — validates router selection against the index |
| `lucid deliver <id>...` | `SkillDelivery` — complete unfiltered `LoadPayload`s |
| `lucid check <id> <guide> <case>` | `CheckReport` — binary constraint-bite verdict |
| `lucid gate` | `GateReport` — L1–L4 schema, reference, criteria, and routability checks |
| `lucid compile` | `IdListReport` — deterministic pack compilation |
| `lucid install` | `DeliveryReport` — writes per-framework `SKILL.md` + `framework.pb` |

## Layout

```
criteria/invariant-structure.textproto   3-layer split, 7 qualification tests, 4 vetoes, 5 verdicts
schema/lucid.proto                       single source of truth; codegen produces Rust codecs
spec/v1.textproto                        machine-readable system design
catalog/categories.textproto             6 tier categories
catalog/frameworks.textproto             43 framework core statements
frameworks/<id>/                         FRAMEWORK.textproto, instantiation(s), guides, knowledge
runtime/                                 pure safe Rust core, CLI, codegen (zero external crates)
distribution/install.sh, install.ps1     installers
.forgejo/workflows/ci.yml                format, codegen sync, clippy, tests, gate, determinism, smoke tests
```

## Criteria

Every core is conditionally stated and tested against 7 qualification tests (representation invariance, pieces & composition, generative abundance, constraint bite, empirical contact, portability, load-bearing) and 4 exclusion vetoes (stipulation, replaceability, contingency, apparatus). Verdicts: `VERDICT_INVARIANT_FRAMEWORK`, `VERDICT_CONDITIONAL_INVARIANT_FRAMEWORK`, `VERDICT_NECESSARY_STRUCTURE` (discovered cores), plus `VERDICT_CONVENTION_INTERFACE` and `VERDICT_CONTINGENT_REGULARITY` (excluded).

## Versioning

`main` is v1 (corpus aligned to the 43-framework cover set, 6 tier categories). All prior tags/releases, including the 0.x craft-domain corpus, are `0.x`; the legacy release is `v0.6.0`.

## Keywords

AI agent skills, LLM skills, invariant structures, model guidance, skill router, capability index, constraint bite, machine-readable skills, proto3 frameworks, safe Rust, deterministic skill packs, Claude skills, Codex skills, agent harness, tool-boundary routing.
