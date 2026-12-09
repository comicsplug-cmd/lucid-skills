---
id: authentication
component: authentication
domain: security
summary: Establish who a caller is, with credentials that survive being stolen.
load_when: Adding login, sessions, tokens, MFA, or password reset — "how do I add login".
bends_when: the factor is a shared secret — a password or an OTP is replayable by whoever reads it, so surviving theft is unachievable for that factor
sources: [nist-800-63b, owasp-asvs, owasp-cheatsheets]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**A stolen secret is reusable by whoever reads it.** A password or a one-time code presented to a phishing site works for the attacker who captured it. → Pair the secret with a factor bound to the device, or accept that theft of one factor is theft of the session.

**Hashing speed is an attacker's advantage, not a provider's.** A fast hash lets a stolen database be tested against billions of guesses offline. → Use a deliberately slow memory-hard hash and screen new passwords against breached lists.

**Enumeration leaks through time as well as text.** An identical response body still reveals an account when the missing-account path skips the hash. → Make the response and its timing the same for unknown users and wrong passwords.

**A session without a server-side record cannot be ended.** A signed token stays valid until it expires no matter what the user did. → Keep a revocable record, rotate on privilege change and set an absolute expiry.

**Lockout without rate limiting is a weapon against known users.** An attacker can lock out any account by guessing it deliberately. → Rate-limit by account and IP with progressive delay and keep reset tokens single-use and short-lived.

## What good looks like

A stolen password is not enough to get in, a stolen session has a bounded lifetime, and neither the
login response nor the reset flow reveals which accounts exist.

## How to

1. Store passwords with **Argon2id** (or scrypt, or bcrypt at a high cost); NIST 800-63B §5.1.1.2 covers
   the acceptable set. A fast hash — SHA-256, MD5 — is an offline cracking exercise waiting to happen.
2. Set a minimum length (8+, 12+ for admin) and screen against breached-password lists. NIST dropped
   composition rules: forced symbols and forced rotation produce predictable patterns.
3. Offer a second factor. Passkeys (WebAuthn) are phishing-resistant; TOTP is not, but is far better
   than nothing; SMS is the weakest and still better than a password alone.
4. Sessions: `HttpOnly`, `Secure`, `SameSite=Lax` or `Strict`, an opaque random id, and a server-side
   record so it can be revoked. Rotate on privilege change; set an absolute expiry.
5. Return the same response *and the same timing* for "user not found" and "wrong password".
6. Rate-limit by account and by IP, with progressive delay. Lockout alone is a denial-of-service vector
   against a known username.
7. Reset tokens: single use, short expiry, bound to the account, invalidated by a password change.

## Worked example

```
Set-Cookie: sid=8f2c...; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=3600
```

Opaque, not a JWT. A JWT in a cookie cannot be revoked before expiry without a server-side denylist —
which is the state you were trying to avoid.

## Variations

- **Stateless tokens (JWT)** for service-to-service calls where revocation latency is acceptable. Keep
  them short-lived (5-15 min) and pair with a refresh token that *is* revocable.
- **Passkeys only** for consumer apps where the platform handles recovery. Removes the phishing surface
  and the password database at once; the cost is account-recovery design.
- **SSO / OIDC** when the organisation already has an identity provider. Building password storage for an
  enterprise customer who will ask for SAML next quarter is wasted work.
- **Machine credentials** belong to `secrets` — they rotate on a different schedule and have no user.

## Where this bends

Assumes the credential is what gets stolen. A password is replayable by whoever reads it; only a device-bound credential survives that. `nist-800-63b`

## Signals you got it wrong

- Login response time differs by a few hundred milliseconds between existing and missing accounts —
  timing enumeration, even with an identical body.
- A session cookie without `HttpOnly` — any XSS becomes full account takeover.
- Password reset that echoes the user's email — enumeration with a friendlier face.
- Access tokens with a 24-hour lifetime and no revocation — a stolen token is valid for a day.
- A lockout with no rate limit — one attacker locks out every known user.
