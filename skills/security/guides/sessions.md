---
id: sessions
component: sessions
domain: security
summary: Issue an opaque session, rotate it on privilege change, and make revocation a server-side act rather than a wait.
load_when: Building login state or handling logout — "logging out doesn't log out the other device".
bends_when: the token is stateless and the requirement is immediate revocation — a denylist restores the state the design removed, and the choice has to be explicit
sources: [owasp-cheatsheets, nist-800-63b]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A session identifier is a bearer credential.** Whoever holds it is the user, so a predictable value or one derived from a user id is a forged identity. → Generate at least 128 bits from a CSPRNG and store only a hash.

**A signed token with no server state cannot be ended.** Its validity is a mathematical fact until expiry, so logging out everywhere has nothing to update. → Decide revocation before issuing the token and keep a record or token version to update.

**Fixation works by keeping an identifier the attacker already knows.** Login that reuses the pre-authentication id lets the attacker ride the victim's session. → Rotate on login and every privilege change.

**An idle-only session lives forever in a background tab.** Activity keeps resetting a clock that was meant to bound exposure. → Expire on both idle and absolute clocks.

**Logout that only clears the cookie leaves the credential valid.** The browser forgets it; the server still accepts it. → Delete the server record and invalidate other sessions on password change.

## What good looks like

The session identifier is unguessable, scoped, and revocable from the server in one operation. Logging out ends every session the user chose to end, and a privilege change issues a new identifier.

## How to

1. Generate the identifier from a CSPRNG with at least 128 bits of entropy. A session id derived from a user id or a timestamp is a predictable credential.
2. Set the cookie `HttpOnly`, `Secure`, `SameSite=Lax` (or `Strict` for high-value actions), `Path=/`, and a `__Host-` prefix where the host is fixed.
3. Rotate on login and on any privilege change. Session fixation works by getting the victim to keep an identifier the attacker already knows; rotation makes that identifier worthless.
4. Expire on two clocks: idle timeout (30 minutes for sensitive apps) and absolute timeout (hours, not days). A session that only expires on idle lives forever in a background tab.
5. Revoke server-side. A signed token with no server-side state cannot be revoked before it expires — keep a session record, or a token version per user, so "log out everywhere" is one update.
6. Bind where it helps: store a hash of the session id server-side, so a database read does not yield usable tokens.
7. On logout, delete the record and clear the cookie; on password change, invalidate every other session.

## Worked example

```js
// server
const sid = crypto.randomBytes(32).toString('base64url');
await sessions.insert({ id: hash(sid), userId, created, lastSeen });
res.cookie('__Host-sid', sid, {
  httpOnly: true, secure: true, sameSite: 'lax', path: '/', maxAge: 8 * 3600e3,
});
```

Only the hash is stored, so a leaked table does not leak sessions.

## Variations

- **Stateless JWTs** suit service-to-service calls; for browser sessions they trade revocation for scale, and short lifetimes plus a refresh token are the compromise.
- **Refresh-token rotation** with reuse detection turns a stolen refresh token into a detectable event, not a permanent foothold.
- **Multi-device** needs a session list the user can see and revoke individually — the same record that makes revocation possible makes this screen possible.
- **Remember me** is a longer absolute timeout, not a different mechanism; two mechanisms means two places to get revocation wrong.

## Where this bends

Assumes the session can be revoked. A stateless token cannot be, short of a denylist that restores the state the
design removed; decide which of the two you need before issuing it. `owasp-cheatsheets`

## Signals you got it wrong

- A session id that is a hash of the user id, or a UUID v1 with a timestamp in it.
- Logout that clears the cookie client-side while the server record lives until expiry.
- The same identifier kept across a login, which is session fixation by construction.
- No absolute timeout, so a session opened in January is still valid in July.
- "Log out all devices" implemented by changing the password.
