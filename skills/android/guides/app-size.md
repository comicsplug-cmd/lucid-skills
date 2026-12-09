---
id: app-size
component: app-size
domain: android
summary: Ship an App Bundle, keep the base module thin, and move what only some users need behind delivery.
load_when: The download is bigger than the team expected — "the Play Console warns about size and installs are falling".
bends_when: the growth is in native libraries — R8 and resource shrinking do nothing for a 40MB `.so`
sources: [android-app-size, target-sdk, proandroiddev, android-weekly]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**The download is not the APK on disk.** A universal APK carries every ABI, density and locale at once,
while Play ships a split per device. → Publish a bundle and measure with `bundletool get-size total`, the
number the user pays.

**Size is decided by what the first launch needs.** Bytes behind a feature flag or a destination remain
in the base module if the module graph says so. → Keep the base to the entry screen and move optional
content behind delivery.

**Shrinking only removes what the compiler can see.** R8 cannot delete code reached reflectively, so a
blanket `-keep` preserves dead paths along with the live one. → Keep keep-rules narrow and treat a broad
rule as a question about reflection.

**Native libraries are outside the shrinking pipeline.** R8 and resource shrinking rewrite bytecode and
resources, not a 40MB `.so`; the ABI split is the lever that removes it. → Split by ABI and strip debug
symbols before blaming the code.

**On-demand content needs a state in the UI.** A dynamic module can fail or be cancelled, so a tap that
assumes it is present looks like a crash. → Render download progress and failure as states of the
feature.

## What good looks like

The base module carries only what every user needs on first launch. The rest arrives on demand, per language and per density, and the size shown in Play Console is the size users actually download rather than the size of the universal APK.

## How to

1. Publish an App Bundle. Play generates per-device splits for ABI, density and language, and the download drops without a code change. A universal APK is the size of every device at once.
2. Keep the base module to the entry screen and its dependencies. Anything behind a feature flag or a navigation destination is a candidate for a dynamic feature module.
3. Turn on R8 with full mode and keep rules narrow. A blanket `-keep` for a whole package usually means reflection is hiding a dependency the compiler cannot see.
4. Audit resources: unused assets removed by shrinker, vector drawables instead of five PNG densities, and no duplicated strings across locales.
5. Use Play Feature Delivery for large optional content — install-time for what most users need, on-demand for the rest. On-demand modules need a download state in the UI, because the download can fail.
6. Strip native debug symbols from the release build and keep the symbol file for deobfuscating crashes.
7. Measure with `bundletool get-size total`, not with the APK on disk — the on-disk number is the wrong number.

## Worked example

```
:app          base, entry, navigation host        ~4.1 MB
:feature:editor   on-demand dynamic feature       ~6.8 MB
:feature:onboarding  install-time                 ~0.9 MB
```

A user who never opens the editor never downloads it, and the install size reflects that.

## Variations

- **Install-time delivery** modules are downloaded with the app and cannot fail separately — right for the first-run flow.
- **On-demand modules** must handle a failed or cancelled download; `SplitInstallManager` reports state and the UI has to render it.
- **Asset packs** for games and media keep large blobs out of the module graph entirely.
- **Instant experiences** trade size for reach and are capped far below a normal install.

## Where this bends

Assumes the growth is code. R8 and resource shrinking do nothing for a 40MB `.so`, and the fix is an ABI split. `android-app-size`

## Signals you got it wrong

- A universal APK uploaded because the bundle "felt slower to test".
- Base module containing the editor, the settings screen and every locale.
- R8 disabled in release because one screen broke once.
- An on-demand module with no download progress, so the first tap looks like a crash.
- Size tracked from the APK on disk, which is roughly twice what a phone downloads.
