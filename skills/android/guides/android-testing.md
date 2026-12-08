---
id: android-testing
component: testing
domain: android
summary: Test behaviour at the cheapest layer that can hold it, and keep one device matrix rather than one per team.
load_when: Deciding what to test on Android, or the instrumentation suite takes 40 minutes — "our UI tests fail on CI and pass locally".
bends_when: the defect is in the platform version — no JVM test can see it, and only the device matrix surfaces it
sources: [android-testing, compose-state, zachklipp, proandroiddev]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## What good looks like

Logic is tested on the JVM in milliseconds, Compose UI is tested with a fake at the boundary, and only the handful of flows that touch the platform run on a device. A failure names the behaviour, not the test harness.

## How to

1. Push logic down: ViewModel and use-case tests on the JVM with coroutine test dispatchers. These run in seconds and catch most regressions.
2. Test Compose UI with `createComposeRule`, semantics matchers and `assertIsDisplayed` — not with screenshots, which fail on font rendering and tell you nothing about behaviour.
3. Use `createAndroidComposeRule` only when the test needs an Activity: navigation, insets, permission flows.
4. Fake at the boundary — repository interfaces, not the HTTP client. A MockWebServer test belongs at the data layer, once.
5. Keep one device matrix: a recent API level for behaviour, one older API level for compatibility, one small-screen device. A matrix per team multiplies runtime for the same coverage.
6. Control time and idleness explicitly: `composeTestRule.mainClock.advanceTimeBy` for animations, `waitUntil` for async state. `Thread.sleep` is the reason the suite is flaky.
7. Run instrumentation on a managed device in CI, and treat a flaky test as a defect with an owner rather than a retry.

## Worked example

```kotlin
@Test fun showsErrorWhenLoadFails() {
  val vm = ListViewModel(repo = FakeRepo(fail = true))
  composeRule.setContent { ListScreen(vm) }
  composeRule.onNodeWithText("Could not load").assertIsDisplayed()
}
```

No device, no network, no clock — and it fails for exactly one reason.

## Variations

- **Robolectric** runs Android framework code on the JVM and is a reasonable middle layer for resources and `Context` behaviour.
- **Screenshot tests** (Paparazzi, Roborazzi) catch visual regressions cheaply on the JVM; they are a different assertion from behaviour, not a replacement.
- **Hilt test rules** swap bindings per test; without them the fakes become a second production configuration.
- **Macrobenchmark** belongs in a separate suite — startup and jank are not unit tests and should not gate every pull request.

## Where this bends

Assumes the defect is in your code. A platform-version behaviour is invisible to every JVM test, and only the device matrix surfaces it. `android-testing`

## Signals you got it wrong

- A UI test suite that needs a device for logic that has no Android dependency.
- `Thread.sleep(2000)` between an action and an assertion.
- Tests asserting on test tags that exist only in debug builds.
- The same flow covered by both a Robolectric test and an instrumentation test, with different fakes.
- A flaky test retried three times in CI, so a real regression passes on the third attempt.
