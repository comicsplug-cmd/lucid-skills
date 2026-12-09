---
id: networking
component: networking
domain: android
summary: One HTTP client for the app, retries only where they are safe, and a UI that knows when the network is gone.
load_when: Wiring API calls on Android — "requests hang for two minutes and the spinner never stops".
bends_when: the response is large and the connection is metered — the cache you enabled is on the wrong side of the bill
sources: [android-networking, workmanager, proandroiddev, android-weekly]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A client instance owns the connection pool.** Constructing one per call re-negotiates TLS and leaks
sockets under load, so the failure appears as exhaustion rather than a slow request. → Hold one
configured client for the app and change it in one place.

**A timeout is a product decision.** Ten seconds is long enough to hold a spinner and short enough to
fail a large upload; the default answers neither. → Set connect, read and write timeouts from what the
user is waiting for.

**A retry is safe only where repetition is harmless.** The transport knows whether a socket failed,
not whether a POST created an order. → Retry idempotent requests with backoff and jitter, and cap the
attempts.

**A cache is governed by the server's `Cache-Control`.** Enabling a disk cache without respecting those
headers gives either stale content or no offline behaviour. → Configure the cache deliberately and make
the server's policy the offline contract.

**A request the user is waiting on needs a scope that survives the screen.** A coroutine in a ViewModel
dies with the screen, while a network constraint keeps deferrable work alive across process death. →
Choose the owner from the work's lifetime and surface connectivity as a state the UI can render.

## What good looks like

The app has one configured HTTP client with timeouts, interceptors and a cache. Failures surface as states the UI can render — offline, timeout, server error — rather than as an indefinite spinner. Work that must survive the app closing is a WorkManager job, not a coroutine in a screen.

## How to

1. Use one client instance. OkHttp's connection pool and thread pool are per-instance; a new client per call leaks sockets and re-negotiates TLS every time.
2. Set all three timeouts explicitly — connect, read, write. The defaults are 10 seconds each, which is both too long for a spinner and too short for a large upload.
3. Add an interceptor for auth headers and one for logging, and keep the logging interceptor out of release builds (`BuildConfig.DEBUG` guard), because it prints tokens.
4. Retry only idempotent requests, with exponential backoff and jitter, capped at two or three attempts. OkHttp's `retryOnConnectionFailure` does not know your endpoint's semantics.
5. Enable the response cache with a disk directory and an explicit size; then `Cache-Control` from the server becomes the offline behaviour.
6. Check connectivity before a request the user is waiting on — `ConnectivityManager` with `NET_CAPABILITY_VALIDATED`, not just "has network".
7. Move deferrable work to WorkManager with a network constraint. A coroutine in a ViewModel dies with the screen; a WorkManager job survives process death and retries with backoff.

## Worked example

```kotlin
val client = OkHttpClient.Builder()
  .connectTimeout(10, SECONDS)
  .readTimeout(20, SECONDS)
  .cache(Cache(File(context.cacheDir, "http"), 20L * 1024 * 1024))
  .addInterceptor(AuthInterceptor(tokenStore))
  .build()
```

One client, one cache, one place where a timeout is decided.

## Variations

- **gRPC or Ktor** change the transport, not the rules: one instance, explicit deadlines, idempotency-aware retries.
- **Certificate pinning** raises the cost of interception and the cost of a certificate rotation; pin to a backup key or to the SPKI of an intermediate.
- **Large uploads** need a resumable protocol and a foreground service, not a longer timeout.
- **`NetworkCallback`** is the right way to react to connectivity changes while a screen is open; polling `isConnected` in a loop is not.

## Where this bends

Assumes the cache helps. On a metered connection a large response costs the user money, and the cache sits on the wrong side of the bill. `android-networking`

## Signals you got it wrong

- A new `OkHttpClient` per request, and a socket exhaustion crash under load.
- Retry on `POST` with no idempotency key, so the order is created twice after a timeout.
- The logging interceptor shipping in release, printing the bearer token to logcat.
- A spinner bound to a request with no timeout, so it spins until the user kills the app.
- An upload that restarts from zero when the app is backgrounded.
