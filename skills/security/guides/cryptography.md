---
id: cryptography
component: cryptography
domain: security
summary: Use a vetted library at its default parameters, and treat key storage as the hard part rather than the algorithm.
load_when: Encrypting, hashing or generating a token — "we're going to AES-encrypt the API key with a secret in the repo".
bends_when: a compliance regime fixes the parameters — FIPS mode or a certification pins the algorithm, and the defaults are not yours to choose
sources: [owasp-cheatsheets, cwe, owasp-asvs]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A primitive is safe; a construction assembled by hand is not.** Composition mistakes such as unauthenticated modes, reused nonces and seeded randomness are invisible until they are exploited. → Start from a vetted library primitive and let it choose the parameters.

**Encryption without authentication is mutable.** An attacker can flip bits in the ciphertext and the application cannot tell. → Use an authenticated mode and verify the tag before releasing plaintext.

**A certification pins the parameters outside your control.** A compliance regime fixes the algorithm and the profile, so using the library default is not a decision you get to make. → Review the profile rather than the call and record which profile was used.

**The key is the hard part, not the algorithm.** A key in an environment variable or a config file is readable by anything that can read the process. → Keep the key in a KMS or HSM, call it from the application, and rotate with a key id in the envelope.

**Password cost is a moving target.** Hardware improves, so parameters calibrated today are too weak later. → Calibrate to a time budget and rehash on next successful login rather than in a bulk migration.

## What good looks like

The algorithm is a current, standard choice, the parameters come from the library's recommended defaults, and the key lives somewhere the application can use it without being able to read it. Nothing here was designed by the team.

## How to

1. Start from a library primitive, not a construction: libsodium's `crypto_secretbox`, AES-GCM, ChaCha20-Poly1305, `argon2id`, HKDF. Composing primitives by hand is where the vulnerabilities live.
2. Hashing: `argon2id` (or scrypt/bcrypt) for passwords, with parameters calibrated to about 100ms on your hardware. SHA-256 is for integrity and content addressing, never for passwords.
3. Encryption needs authentication: AES-GCM or ChaCha20-Poly1305 give you ciphertext and a tag. Unauthenticated AES-CBC lets an attacker flip bits you cannot detect.
4. Randomness comes from the OS: `os.urandom`, `crypto.randomBytes`, `getrandom`. A seeded PRNG produces tokens that look random and are reproducible.
5. Key management is the work: a KMS or HSM holds the key, the application calls it, and the key never lands in an environment variable or a config file. Rotate with a key id in the ciphertext envelope.
6. Compare secrets in constant time — `hmac.compare_digest` — when checking a token or a signature.
7. Record the key id and algorithm version alongside the ciphertext, so a rotation does not require a migration you cannot reverse.

## Worked example

```
envelope = version || key_id || nonce || ciphertext+tag
```

The header is what makes rotation possible: decrypt with the key the envelope names, re-encrypt under the new one on read.

## Variations

- **Password hashing parameters** are a moving target — raise the cost as hardware improves, and rehash on next successful login rather than in a bulk migration.
- **Envelope encryption** wraps a per-record data key with a master key, so rotating the master is one operation, not one per record.
- **Client-side encryption** moves the key to the user, which changes the threat model and usually the support burden.
- **Post-quantum migration** is a scheduling question for long-lived secrets; the library, not your code, will carry the algorithm change.

## Where this bends

Assumes the library's default is the safe one. Defaults are sometimes chosen for compatibility, and a
certification or FIPS mode pins the parameters; the review is of the profile, not the call. `owasp-cheatsheets`

## Signals you got it wrong

- A key in an environment variable, a config file, or a commit that was "force-pushed away".
- `AES/CBC/PKCS5Padding` with no MAC, chosen because a tutorial used it.
- `MD5` or `SHA-1` anywhere in a signature or a password path.
- `Math.random()` generating a password reset token.
- One key, no key id, and no plan for the day it must change.
