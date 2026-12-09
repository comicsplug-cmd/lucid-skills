---
id: permissions
component: permissions
domain: android
summary: Ask at the moment of use, explain only after a denial, and make the denied path a working screen.
load_when: A feature needs camera, location or notifications — "users deny the permission and then the screen is blank".
bends_when: the grant is revoked in Settings after first launch — the app keeps the state it cached and fails on the next use
sources: [android-permissions, target-sdk, proandroiddev, android-weekly]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A grant is a permission to try, not a permanent state.** The user can revoke it in Settings between
sessions while a persisted "granted" flag survives without the grant. → Check at the call site, where
the protected API is about to run.

**A dialog on first launch has no context.** Before the user has seen the feature, the only rational
answer is deny, and that answer makes the next ask harder. → Request at the moment the user tries the
action that needs it.

**The three denials are different situations.** A first refusal, a refusal with a rationale, and a
permanent denial give different `shouldShowRequestPermissionRationale` results. → Branch on that signal
and send a permanent denial to Settings rather than to another prompt.

**The narrowest permission leaves the most features alive.** Coarse location answers a city-level
question; the photo picker answers "choose a photo" with no permission at all. → Ask for what the
feature needs, not for what the API makes easy.

**A denied feature still owes the user a task.** A blank preview is a dead end even when the permission
decision was correct. → Keep a working fallback — manual entry, a typed address, a picker — and
re-check on resume.

## What good looks like

The request arrives when the user has just tried to do the thing that needs it. A denial leaves a screen that still works, with a route to settings. A permanent denial is detected and handled differently from a first refusal.

## How to

1. Request at the point of use. A permission dialog on first launch, before any feature is visible, is answered with "deny" by default and costs you the second ask.
2. Check before asking — `ContextCompat.checkSelfPermission` — and skip the request entirely when already granted.
3. Explain after a denial, not before. `shouldShowRequestPermissionRationale` returning true means the user refused once: show the reason, then ask again with a clearer prompt.
4. Distinguish permanent denial. After two refusals the system stops showing the dialog; `shouldShowRequestPermissionRationale` returns false and a request returns denied immediately. That case needs a settings deep link, not another request.
5. Use the narrowest permission that does the job: `ACCESS_COARSE_LOCATION` before fine, `READ_MEDIA_IMAGES` rather than broad storage, the photo picker rather than any media permission at all.
6. Degrade the feature rather than blocking the app. Manual location entry, a typed address, a "pick a photo" fallback — the task continues.
7. Re-check on resume. A user who grants in Settings and returns must not have to restart the flow.

## Worked example

```kotlin
when {
  granted -> capture()
  shouldShowRequestPermissionRationale(CAMERA) -> showRationaleThenRequest()
  else -> openAppSettings()   // refused twice; the dialog will not appear
}
```

Three branches, because "denied" is three different situations to the user.

## Variations

- **Android 13+ media permissions** split storage into `READ_MEDIA_IMAGES`, `VIDEO` and `AUDIO`; the photo picker needs none of them.
- **Background location** is a separate request after foreground, and Play requires a declared use case — the review is part of the design.
- **Special access** (overlay, accessibility, exact alarm, all-files) has no runtime dialog; it opens a settings screen and the user may never return.
- **Approximate location** is what most features actually need; asking for fine first raises the refusal rate for no gain.

## Where this bends

Assumes the grant persists. It can be revoked from Settings between sessions, and a cached `true` then fails on
first use — the check belongs at the call site, not at first launch. `android-permissions`

## Signals you got it wrong

- Three permission dialogs on first launch, before the first screen renders.
- A blank camera preview after a denial, with no explanation and no fallback.
- A settings deep link that opens the app's settings root instead of the permission row.
- Requesting `ACCESS_FINE_LOCATION` for a feature that only needs a city.
- State cached from the first grant, so a permission revoked in Settings still shows the feature as available.
