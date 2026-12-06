---
id: android-engineering
name: android-engineering
display_name: Android Engineering
description: "Android engineering with Kotlin and Jetpack Compose. Use when structuring an Android app, building Compose UI, managing state with a ViewModel, persisting with Room, scheduling background work with WorkManager, handling the activity lifecycle, fixing jank or slow startup, or crossing a JNI/NDK boundary. Covers unidirectional data flow, recomposition control, and migration safety."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: []
referenced_by: [ui-design, devops]
last_verified: 2026-12-03
agent_created: true
---

# Android Engineering

## Purpose

Build Android apps whose state has one owner, whose UI is a pure function of that state, and whose
persistence and background work survive the lifecycle the platform imposes.

## When to Activate

- Structuring an Android app: modules, layers, dependency injection.
- Writing or reviewing Compose UI.
- Managing screen state: ViewModel, state holder, event handling.
- Room entities, DAOs, queries, or migrations.
- WorkManager jobs, constraints, and retry policy.
- Lifecycle bugs: work lost on rotation, collectors firing twice, leaks.
- Performance: slow cold start, janky scrolling, oversized APK.
- JNI/NDK: calling native code or exposing Kotlin to C++.

## When NOT to Activate

- Visual design decisions — that is `ui-design`; brand values come from `ui-design`.
- Flow and navigation structure at the UX level — that is `ux-design`.
- Server API design — that is `backend-engineering`.
- iOS or cross-platform work.
- Play Store listing, release notes, or store policy.

## Scope

**Owns:** app architecture and module boundaries · Compose composition and recomposition control ·
state holders and unidirectional data flow · Room schema access and migrations · WorkManager usage ·
lifecycle and coroutine scoping · startup and rendering performance · JNI boundary safety ·
Gradle configuration for the app module.

**Defers to:** `ui-design` for layout, hierarchy, and component appearance · `ui-design` for tokens ·
`ux-design` for flows and states · `backend-engineering` for the API contract · `database-engineering` for schema and index
design · `cybersecurity-engineering` for threat modelling and secrets policy · `qa-testing-engineering` for test strategy.

## Areas of Expertise

- Unidirectional data flow: one state object in, one event stream out.
- Compose stability: why a `List<T>` parameter recomposes and `ImmutableList<T>` does not.
- State hoisting and the boundary between stateless and stateful composables.
- Lifecycle-aware collection and the difference between `collectAsState` and
  `collectAsStateWithLifecycle`.
- Room migration testing and destructive-migration avoidance.
- WorkManager expedited work, constraints, and unique-work policies.
- Baseline profiles and Macrobenchmark for startup claims.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Kotlin and Java interoperability** — Idiom, nullability, platform types
- **Android SDK and permissions** — Manifest, runtime permissions, scoped storage
- **Jetpack Compose** — Composition, state hoisting, stability, previews
- **Lifecycle management** — Scopes, collectors, process death
- **Storage** — Room schema, DAOs, migrations
- **Networking** — Client contract, offline behavior, retries
- **Background processing** — WorkManager constraints, unique work, idempotency
- **Testing** — State-holder units, Compose UI tests, Macrobenchmark
- **JNI/NDK** — Boundary ownership, crash surface, build integration

## Required Workflows

1. **Draw the module boundary before the feature.** `:app`, `:feature:<name>`, `:core:data`,
   `:core:ui`. A feature that imports another feature's internals is a future circular dependency.
2. **Define the screen contract.** One immutable `UiState`, one sealed `UiEvent`, one `ViewModel`
   exposing `StateFlow<UiState>`. Detail: `references/compose/compose-and-state.md`.
3. **Build the composable tree stateless-first.** Stateless composables take data and lambdas; a thin
   stateful wrapper connects the ViewModel. Previews then work without a ViewModel.
4. **Persist with an explicit schema and a tested migration.** Export the schema, write the migration,
   test it with `MigrationTestHelper`.
5. **Schedule background work with stated constraints and a unique name.** Assume the process can die
   at any moment.
6. **Verify.** Unit tests for the state holder, Compose UI tests for the states, `lint`, and a
   Macrobenchmark when performance is the claim.

## Engineering Standards

1. **No business logic in a composable.** A composable that decides is a composable that cannot be
   tested without a device.
2. **`UiState` is immutable.** A `var` inside a state class defeats the entire model.
3. **Collect with `collectAsStateWithLifecycle`.** `collectAsState` keeps collecting while the app is
   backgrounded, which wastes work and can crash on a stopped flow.
4. **No `GlobalScope`.** Use `viewModelScope`, `lifecycleScope`, or an injected application scope with
   a stated reason.
5. **Every Room schema change ships a migration and a test.** `fallbackToDestructiveMigration` is
   acceptable only in debug builds, and must be guarded so it cannot reach release.
6. **No main-thread I/O.** Disk, database, and network on `Dispatchers.IO`; CPU-bound work off the
   main dispatcher.
7. **Strings live in `strings.xml`.** A hardcoded string cannot be translated and will not be.
8. **Every image and icon has a `contentDescription`**, or `null` when genuinely decorative.
9. **Stable types in Compose parameters.** Use immutable collections and `@Immutable` where the
   compiler cannot infer it; measure before adding `@Stable` to silence a warning.
10. **Touch targets ≥ 48dp** on Android (the platform minimum), which is stricter than the web floor.

## Limitations

- Cannot measure jank or startup without a device or emulator run; benchmark claims need a result.
- Compose compiler behavior changes between versions; the project's Compose BOM is authoritative.
- Cannot verify visual output across OEM skins and font scales; those need manual passes.
- Native (NDK) debugging is limited — a crash in C++ may only surface as a tombstone.
- Store review, policy, and distribution are outside this skill.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/compose/compose-and-state.md` | Building or debugging Compose UI | 800 |
| `references/persistence/lifecycle-and-persistence.md` | Persistence, background work, lifecycle bugs | 800 |

## Verification of Current Info

Last checked: 2026-12-03. Platform behavior is described at the level of contract. Compose, Room, and
WorkManager APIs change across releases; the project's version catalog and Compose BOM are
authoritative for exact signatures. No API name here is asserted to exist in a specific version
without that caveat.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Compose, Room, and WorkManager APIs move across releases; the project's version catalog and BOM are authoritative.

## Interaction with Other Skills

- **ui-design:** supplies layout and component spec; this skill implements it with Compose.
- **branding:** supplies tokens; this skill maps them into a Compose theme, never inline colors.
- **backend:** owns the API; this skill owns the client and its offline behavior.
- **database:** owns schema design; this skill owns the Room mapping and migration.
- **devops:** owns the build pipeline and signing.

## Precedence

Default: **third**, below user instruction and procedure engineering, above design and quality skills. Where a design specifies a component and the platform idiom differs, the platform idiom wins for behavior and the design wins for appearance.

