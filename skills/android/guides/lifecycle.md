---
id: lifecycle
component: lifecycle
domain: android
summary: Configuration change is not process death, and only saved state survives the second one.
load_when: State disappears on rotation, in the background, or after returning to the app — "it forgets where I was when I come back".
bends_when: the state is large — saved state is a Bundle with a transaction limit, and a 2MB list crashes on restore
sources: [lifecycle, commonsware-android, manuel-vivo, android-weekly]
verified: 2026-12-07
recheck_by: 2027-12-07
---

## Principles

**Rotation and process death are different events.** The first destroys the activity but keeps the
process; the second destroys the ViewModel too. → Keep what the user would miss in `SavedStateHandle`
or on disk, and test the two events separately.

**Saved state is a small parcel, not a cache.** It travels through a binder transaction with a roughly
1MB limit, so a list or bitmap fails exactly when the app is being restored. → Save identifiers and
scroll positions and re-fetch the data.

**A scope outlives what it observes only by accident.** A flow collected in a long-lived scope keeps
updating a screen that is gone; a composable-scoped request dies at rotation. → Tie collection to the
lifecycle and work to the owner that should survive it.

**A ViewModel holding an Activity context is a leak with a delay.** The ViewModel outlives the activity
it captured, so that activity cannot be collected. → Keep context out of ViewModels, or use the
application context when a resource is unavoidable.

**State that survives rotation is not proven to survive the night.** The system reclaims background
processes without a callback that looks like a crash. → Kill the process deliberately in testing and
restore from what survived.

## What good looks like

A ViewModel survives rotation, not process death; anything the user would miss is in
`SavedStateHandle` or on disk. Test both deliberately.

## How to

1. **Know the two events.** Configuration change destroys the activity but keeps the process, so a
   ViewModel survives and a field in the composable does not. Process death kills everything, so only
   what you wrote to `SavedStateHandle` or disk comes back.
2. **Put user-visible transient state in `SavedStateHandle`:** a half-filled form, a noticeable scroll
   position, a selected tab. Not the whole list — re-fetch that.
3. **Test process death on purpose:** "Don't keep activities" or `adb shell am kill` reproduces it in
   seconds. Most teams ship the crash.
4. **Collect flows with the right scope.** `collectAsStateWithLifecycle` stops collection when the UI
   is not visible; collecting in a plain scope keeps work running behind a stopped screen.
5. **Do not hold a `Context` in a ViewModel.** An activity context there outlives the activity.
   Application context if unavoidable — usually it is avoidable.
6. **Cancel work with the owner, not the screen:** a ViewModel request survives rotation; a
   composable-scoped one dies with it.

## Worked example

```
Symptom  the checkout form empties when the user switches apps
         to copy a card number and comes back.

Cause    form fields live in remember { mutableStateOf("") } in the
         composable. Rotation is fine; process death is not, and the
         system reclaims a backgrounded app.

Fix      the form model lives in the ViewModel and is written to
         SavedStateHandle on each commit (debounced), restored in init.
```

`SavedStateHandle` is written to disk by the system, so it is not the place for a card number.

## Variations

- **Compose Multiplatform** — there is no configuration change on desktop, but process exit is real.
  Persist the same fields or the behaviour diverges per platform.
- **Multi-window and foldables** — a resize may or may not be a configuration change, depending on the
  manifest. Test on a resizable emulator.
- **Deep links** — a link can arrive at a screen whose ViewModel has never existed. Treat the argument
  as input and load from it, rather than expecting prior state.
- **Media and calls** — a foreground service is the answer to "keep working while backgrounded", not a
  longer-lived ViewModel.
- **Dated reference** — *The Busy Coder's Guide* is a final Java-era edition for Android 9: useful on
  the process model, not on APIs.

## Where this bends

Assumes saved state is small. It is a `Bundle` with a ~1MB limit; a list or bitmap there crashes on
restore — in the one moment the feature exists for. `lifecycle`

## Signals you got it wrong

- Rotation is tested; process death is not.
- A `Context` field in a ViewModel.
- State that survives rotation but not a night in the background, and nobody knows why.
- A flow collected in a scope that outlives the screen, still updating a gone UI.
