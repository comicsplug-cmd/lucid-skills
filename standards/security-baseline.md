# Security Baseline

Application-level non-negotiables. **Threat modeling, attack-surface analysis, and supply-chain
policy belong to the `cybersecurity` skill** — this file is the floor that every engineering skill
must clear without being told twice.

## 1. Trust boundaries

- Validate and normalize all input **at the boundary**, once, into a typed representation. Never
  re-validate the same input deeper in the stack as a substitute for boundary validation.
- Everything crossing a boundary is hostile until validated: HTTP bodies, headers, query strings,
  file contents, environment variables, IPC payloads, database rows written by another service.
- Allowlist over denylist. A denylist is a list of the attacks someone already thought of.

## 2. Injection

- Never build a query, command, LDAP filter, or template by string concatenation with untrusted
  data. Use parameter binding, argument vectors, or a context-aware encoder.
- Shell out with an argument array, never a single interpolated string.
- Templates auto-escape by default; disabling escaping requires a written justification at the
  call site.

## 3. Secrets

- No secret in source, tests, fixtures, logs, error strings, or committed config. Ever.
- Secrets come from the environment or a secret manager, are scoped per environment, and are
  rotatable without a code change.
- Assume any secret that reached a commit is compromised: rotate it, then clean history.
- `.env` files are gitignored and accompanied by a committed `.env.example` with fake values.

## 4. Authentication and authorization

- Authentication establishes identity; authorization is a **separate** check performed on every
  request, server-side. A hidden UI element is not an authorization control.
- Deny by default. Every endpoint declares its required permission explicitly.
- Sessions: httpOnly, secure, same-site cookies, or short-lived tokens with rotation. Never a
  long-lived bearer token in local storage.
- Compare secrets and tokens with constant-time comparison.

## 5. Transport and storage

- TLS everywhere, including internal hops. No plaintext fallback in production paths.
- Passwords: memory-hard KDF (argon2id, scrypt, or bcrypt) with per-user salt. Never a fast hash.
- Encrypt sensitive data at rest with keys outside the data store.
- Do not invent cryptography. Use the platform's vetted library with default parameters.

## 6. Least privilege

- Processes, containers, database users, and cloud roles get the minimum permission that lets
  them work. No wildcard `*` actions or `GRANT ALL` outside local development.
- Run application code as non-root. Mount filesystems read-only where possible.

## 7. Logging and privacy

- Log security-relevant events: authentication success/failure, authorization denial, privilege
  change, admin action. Log them with correlation IDs.
- Never log credentials, tokens, session IDs, full card numbers, or complete personal records.
  Redact at the logging boundary, not at the call site.
- Logs are append-only from the application's perspective.

## 8. Failure behavior

- Fail closed on security checks. An error in an authorization check denies access.
- Error responses to untrusted callers carry a correlation ID and a generic message. Stack traces
  and internal paths stay server-side.

## 9. Dependencies

- Automated vulnerability scanning in CI, with a documented response time per severity.
- No dependency added without a pinned version and a known upstream.
- Lockfiles committed.

## Verification

Each of the nine items above must be checkable by a command, a test, or a review checklist item.
`code-review` supplies the review questions; `testing-qa` supplies the automated checks; this file
supplies the requirement.
