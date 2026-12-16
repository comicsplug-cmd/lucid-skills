---
name: security
lucid: domain
agent_created: true
description: |
  Application security: authentication, authorization, sessions, cloud identity, cryptography, secrets, input validation and output encoding, headers, dependency risk, security logging and threat modelling. MANDATORY: consult before designing a trust boundary or reviewing how input and identity are handled. Trigger immediately for: login and lockout, password hashing, session cookies and fixation, IAM roles and trust policies, key management, algorithm choice, dependency pinning and advisories, CSP/HSTS/CORS headers, injection and allowlisting, XSS escaping and Trusted Types, secrets in code or URLs, security logs, STRIDE threat models. DO NOT trigger for: compliance paperwork, network perimeter design (devops), API shape alone (backend), browser implementation details (web).
---

security | laws per component | guide lookup: lucid guide show security/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Authentication: Enumeration, Hashing, Lockout, Session, Stolen Credentials
Authorization: Least Privilege, Per-Item Check, Route Check, Absence, Client-Side Trap
Cloud Identity: Trust, Permissions, Everywhere, Untested Advice
Cryptography: Public Algorithm, Key Management, Primitive Choice, Password Hashing, Certification
Dependency Risk: Unpinned, Install-Time, Severity, Static Check, Right Dependency
Headers: CSP, Credentials, Global Header, Preload
Input Validation: Trusted Boundary, Canonicalization, Sink, Deny-list, Validation Rule
Output Encoding: Escaping by Context, Engine Determines, Types, URL Encoding
Secrets: Git, Environments, Deploy, Publishable, Record Credential
Security Logging: Log Identifiers, Volume, Access Log, Logging Rule
Sessions: Fixation, Identifier Entropy, Idle-only, Logout, Signed Session
Threat Modelling: Managed Threat, Checklist, Finding, After Change

GUIDES
authentication/no-enumeration-and-slow-hashes = Defeat enumeration, throttle attempts, hash slowly
authorization/check-every-object-and-route = Deny by default and check every object and route
cloud-identity/trust-and-least-privilege = Condition trust, split permissions, validate advice
cryptography/standard-primitives-and-key-lifecycle = Use public primitives and manage the key lifecycle
dependency-risk/pin-review-and-monitor = Pin, review and keep monitoring dependencies
headers/policy-on-every-response = Send the policy on every response, with no wildcards
input-validation/boundary-canonical-sink = Validate at the boundary, normalize, then bind for the sink
output-encoding/escape-for-the-context = Escape for the sink's context, encode URLs separately
secrets/rotate-without-deploy = Purge history, split environments, rotate without deploys
security-logging/events-with-actors-not-secrets = Log actors and outcomes, never secrets
sessions/rotate-expire-and-verify = Rotate identifiers, expire absolutely, verify payloads
threat-modelling/controls-and-owners = Enumerate threats, name controls and owners

PAYLOADS
lucid laws security/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show security/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
