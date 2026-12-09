---
id: app-security
component: app-security
domain: android
summary: Keep keys in the Keystore, pin where it pays, and treat a compromised device as a signal rather than a gate.
load_when: Shipping an Android app that holds credentials or talks to an API — "someone decompiled the APK and found our API key".
bends_when: the device is controlled by the attacker — pinning and obfuscation raise the cost, and the client stays untrusted
sources: [android-security, proandroiddev]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A secret in the APK is a published secret.** Anything shipped in resources or `BuildConfig` is
readable by unzipping the app, whatever the obfuscation. → Generate keys on-device in the Keystore as
non-exportable, and keep only public identifiers in the binary.

**Pinning is a rotation schedule, not a lock.** Certificates are replaced eventually, and a single pin
without a backup turns renewal day into an outage. → Pin with a second pin and an expiry, and rehearse
the rotation.

**A compromised device is evidence, not an authorization decision.** Root detection has false positives
on custom ROMs and work profiles, and an attacker controls the check itself. → Treat the signal as risk
input to the backend and keep the decision there.

**Obfuscation changes the cost of reading code, not the right to read it.** R8 renames symbols while the
app still ships all its logic to the device. → Archive the mapping file for crashes, and keep anything
that must stay secret off the client.

**An exported activity is a public API.** Its intent extras arrive from any app on the device, with your
app's permissions attached. → Validate deep links and extras as untrusted input before a loader or a
privileged action sees them.

## What good looks like

No secret ships in the APK. Traffic to the API is pinned with a backup pin and a rotation plan. Screens with sensitive data are excluded from screenshots. A compromised device is detected and handled, not trusted and not bricked.

## How to

1. Keep keys in the Android Keystore, generated on-device and marked non-exportable. Anything in `strings.xml`, `BuildConfig` or a `.properties` file is readable by anyone who unzips the APK.
2. Pin in `network_security_config.xml` for the API domain, with at least one backup pin. A single pin plus a forgotten rotation is an outage on certificate-renewal day.
3. Disable cleartext traffic explicitly. It has been the default since API 28, and it is routinely re-enabled for a staging host and left on.
4. Treat root and emulator detection as a risk signal. It raises the cost of an attack and produces false positives on custom ROMs and corporate devices — a hard block turns those users into support tickets.
5. Turn on R8 with obfuscation and archive the mapping file. Obfuscation raises the cost of reverse engineering; it does not prevent it.
6. Set `FLAG_SECURE` on screens that show tokens, card numbers or personal data — it blocks screenshots and the recents thumbnail.
7. Validate deep links and intent extras like any untrusted input. An exported activity is a public entry point with your app's permissions.

## Worked example

```xml
<network-security-config>
  <domain-config cleartextTrafficPermitted="false">
    <domain includeSubdomains="true">api.example.com</domain>
    <pin-set expiration="2027-06-01">
      <pin digest="SHA-256">AAAA…</pin>
      <pin digest="SHA-256">BBBB…</pin>   <!-- backup -->
    </pin-set>
  </domain-config>
</network-security-config>
```

## Variations

- **BiometricPrompt** gates a Keystore key with `setUserAuthenticationRequired`, so the key is unusable without the user present.
- **Play Integrity** attests the app and device to your backend; it is a signal the server evaluates, not a client-side check.
- **Work profiles and multi-user devices** duplicate app data per user; a Keystore key is bound to the user, not the device.
- **Certificate pinning in a WebView** is separate from the native stack and needs its own configuration.

## Where this bends

Assumes the device is trustworthy. It is controlled by the attacker; pinning and obfuscation raise the cost and the client stays untrusted. `android-security`

## Signals you got it wrong

- An API key in `BuildConfig` because "it's only for reads".
- Pinning with one pin and no rotation plan.
- A root check that blocks the app on a OnePlus with a custom ROM.
- An exported activity that takes a URL from an intent and loads it.
- Tokens printed by a logging interceptor that shipped in release.
