---
id: platform
component: platform
domain: android
summary: The target SDK deadline is annual and silent; read the behaviour changes, not just the number.
load_when: Raising targetSdk, preparing a release, or a Play submission is blocked — "Google is rejecting my app update".
bends_when: the behaviour change sits behind a flag you never set — the target SDK moves and the behaviour does not
sources: [target-sdk, android-weekly, proandroiddev]
verified: 2026-12-07
recheck_by: 2027-03-07
---

## Principles

**The target number is a compatibility switch, not a label.** The platform reads it to decide which
behaviour changes to enable, so identical code runs differently at a different level. → Treat a target
bump as a behaviour release and test the paths the new level changes.

**A bump discovered at the deadline is a release with no test pass.** Finding a background restriction
in the week Play blocks the upload leaves no room to fix the flows it breaks. → Raise targetSdk early in
a cycle and give the behaviour changes their own test pass.

**Two thresholds govern two different outcomes.** New apps and updates must target one level, while
existing apps need a lower level to remain visible — dropping below it costs installs without a crash.
→ Track both requirements and read install numbers as a signal of the visibility rule.

**minSdk and targetSdk answer opposite questions.** One decides which devices can install the app, the
other decides how it behaves on them. → Raise the target without dropping the floor: test on the newest
platform while keeping the oldest supported.

**A change behind an unset flag never fires.** Moving the level does not alter behaviour the flag still
gates, so the app can pass the store check and still run the old path. → Read the behaviour changes
between your two levels and check the flag that controls each one.

## What good looks like

`targetSdk` is raised on a schedule rather than when Play blocks the upload, and the release notes list
the behaviour changes between the old and new level. Permissions and background restrictions are
checked against current rules, not the tutorial you followed.

## How to

1. **Know the current requirement.** As of 2026-08-31, new apps and updates must target Android 16
   (API 36) or higher; an extension to 2026-11-01 can be requested in Play Console. Wear OS and
   Automotive require 35, TV and XR require 34.
2. **Know the second rule.** Existing apps must target API 35 or higher to stay available to new users
   on devices running a newer OS. Below that, the app is only visible on older devices — a drop in
   installs with no crash to point at.
3. **Read the behaviour changes between your old level and the new one.** Each level changes defaults
   for background execution, storage, permissions and implicit intents. `targetSdk` is a compatibility
   switch: the same code behaves differently at a different number.
4. **Raise it early in a cycle, not at the deadline.** A `targetSdk` bump is a behaviour change release;
   it deserves a test pass; the deadline is not when to discover a background restriction.
5. **Test on the newest platform, keep supporting the oldest.** `minSdk` and `targetSdk` answer
   different questions; a high target does not mean dropping old devices.
6. **Check permissions against the current model.** Runtime, approximate-location and notification
   permissions are all conditional on the level you target, so one that works today can silently stop
   being granted.

## Worked example

```
Situation  release blocked: "must target API 36".
Naive      bump targetSdk to 36, upload, ship.

What changed between 35 and 36:
- foreground service types required and checked at start
- implicit-intent restrictions affect the share flow
- notification permission differs on a fresh install

Result     one crash on a background sync, one broken share, both
           reproducible only on a device at the new level.
```

The bump was one line; the release notes were the work.

## Variations

- **Library dependencies** — a dependency can raise its own minimum target, forcing yours. Check the
  merged manifest, not the app module.
- **Enterprise and sideloaded apps** — Play's deadline does not apply, but the behaviour changes do:
  the compatibility switches are in the platform, not the store.
- **Foldables, TV, XR, Auto** — each has its own target requirement and behaviour changes. The phone
  answer is not the answer.

## Where this bends

Assumes the SDK level is the behaviour. Behind a flag you never set, the level moves and the behaviour does not. `target-sdk`

## Signals you got it wrong

- `targetSdk` was raised in the same release as the deadline, with no test pass.
- A crash that only reproduces on the newest OS version.
- Install numbers dropped with no crash and no review change.
- A permission check written against a level you no longer target.
