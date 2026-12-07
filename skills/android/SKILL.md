---
name: android
description: |
  Search tool for Android Engineering practice. MANDATORY: run FIRST for any Android Engineering task, before writing
  code or answering from memory. Trigger immediately for: Android, Kotlin, Jetpack Compose, ViewModel, Room, WorkManager,
  lifecycle, recomposition, targetSdk, Play submission, permissions, process death, jank. Do not trigger for: iOS,
  web front end, backend APIs, deployment.
---

# Android

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "compose recomposition list key" --domain android
```

`components.tsv` lists what this domain covers, one row per component. Name the component the
task is in, and pass it with `--component`: a component is a filing cabinet inside this skill, not a
skill of its own, so the search still runs in the domain you already loaded. `lucid components
<domain>` prints which components have a guide and which are still empty.

Two to five words, naming the technique rather than the situation. The hits carry the guide in
the id, so the search routes as well as retrieves.

When the request arrived as a symptom rather than a technique — "it charged my customer twice" —
run `lucid symptoms "<the symptom>"` first. It matches only the guides' trigger conditions, so it
is precise, and it is the only search that works before the mechanism has a name.

### 2. Retrieve

```sh
lucid retrieve android/recomposition#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

The target SDK requirement moves annually and is the fact most likely to be stale: from 2026-08-31 new apps and updates must target API 36 (Android 16), with an extension to 2026-11-01, and existing apps need API 35 to stay visible to new users. Android 17 is API 37.

## Boundaries

Out of scope here: visual and interaction design are `ui` and `ux`; the API contract the app calls is `backend`; release pipelines and store deployment are `devops`.
