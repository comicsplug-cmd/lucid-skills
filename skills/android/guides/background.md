---
id: background
component: background
domain: android
summary: WorkManager for deferrable guaranteed work; nothing else for anything else.
load_when: Work must run later, survive a reboot, or wait for a network — "it stops working when I close the app".
bends_when: the work must start now — WorkManager defers, and the constraint you set becomes the delay you get
sources: [workmanager, lifecycle, manuel-vivo, proandroiddev]
verified: 2026-12-07
recheck_by: 2027-12-07
---

## Principles

**Who is waiting decides which API is legal.** Work that must start now belongs to a live scope; work
that must survive app death belongs to WorkManager. → Classify by latency and lifetime before choosing
a mechanism, not afterwards.

**A constraint is a promise about conditions, a sleep is a guess.** `NetworkType.CONNECTED` is
re-evaluated when the condition holds, while a `delay` assumes it still holds on wake. → Express
conditions as constraints and let the system schedule around them.

**A queue is defined by its name.** Two unnamed chains of the same work accumulate silently and both
run. → Name work uniquely and state whether a repeat keeps or replaces the pending request.

**A retry re-executes from the beginning.** A worker killed mid-run starts over, so a side effect
performed once may be performed twice. → Make the worker idempotent before adding retries.

**Expedited is a quota, not a priority knob.** Every app gets a limited budget of expedited work, and
spending it on ordinary work leaves none for the case that needs it. → Reserve it for work the user is
waiting on and let a quota refusal degrade rather than fail.

## What good looks like

Deferrable work is a `WorkRequest` with constraints and a unique name, so it runs once and retries
correctly. Immediate work runs in a coroutine scoped to the screen or the ViewModel. Neither is a
`Service` started from a broadcast receiver.

## How to

1. **Classify the work first.** Must complete and can wait → WorkManager. Must complete now and the
   user is waiting → coroutine in the caller's scope. Must keep running with the app gone → foreground
   service with a notification. Anything else is not background work.
2. **Set constraints, not sleeps.** `NetworkType.CONNECTED`, charging, battery-not-low. A `delay` in a
   worker is a bet that the condition holds when it wakes.
3. **Name work uniquely and say what a repeat does.** `ExistingWorkPolicy.KEEP` for a sync that should
   not stack, `REPLACE` when the newest request wins. Unnamed work accumulates duplicates silently.
4. **Make the worker idempotent.** A worker can be retried after a crash mid-run, so it must tolerate
   running twice. This is the same rule as any at-least-once delivery.
5. **Return the right result.** `Result.retry()` for a transient failure with backoff,
   `Result.failure()` for a permanent one, `Result.success()` otherwise. Returning `retry()` for a
   404 retries forever.
6. **Use expedited work sparingly.** It has a quota, needs a foreground notification on older API
   levels, and is for the case that genuinely cannot wait — not a way to make ordinary work faster.

## Worked example

```kotlin
val sync = PeriodicWorkRequestBuilder<SyncWorker>(6, TimeUnit.HOURS)
    .setConstraints(Constraints.Builder()
        .setRequiredNetworkType(NetworkType.CONNECTED)
        .build())
    .setBackoffCriteria(BackoffPolicy.EXPONENTIAL, 30, TimeUnit.SECONDS)
    .build()

WorkManager.getInstance(ctx)
    .enqueueUniquePeriodicWork("orders-sync", ExistingPeriodicWorkPolicy.KEEP, sync)
```

`KEEP` plus a unique name means re-scheduling on every app start does not create a second chain.

## Variations

- **User-initiated upload** — `setExpedited(OutOfQuotaPolicy.RUN_AS_NON_EXPEDITED_WORK_REQUEST)` so a
  quota refusal degrades rather than fails.
- **Long media processing** — a foreground service with a progress notification, because the user is
  watching and the work must not be deferred.
- **Work that needs the UI** — it does not. Post a result and let the UI observe it.
- **Exact alarms** — a different mechanism with different permissions; only for calendar-like
  precision, and check the current restriction before relying on it.

## Where this bends

Assumes the work can wait. When it must start now, WorkManager defers and the constraint becomes the delay. `workmanager`

## Signals you got it wrong

- A `Service` started from a receiver for work that could wait.
- Two sync chains running because the work was not uniquely named.
- A worker that fails permanently and retries hourly forever.
- A `delay()` where a constraint belonged.
