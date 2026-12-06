---
id: cybersecurity-engineering
name: cybersecurity-engineering
display_name: Cybersecurity
description: "Security engineering. Use when threat modelling a new system or feature, reviewing an authentication or authorization design, triaging a vulnerability or CVE, setting supply-chain and secret-management policy, planning an incident response, or assessing whether a proposed control actually reduces risk. Produces threat models with trust boundaries, ranked mitigations, and residual risk. Does not implement the fixes."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: []
referenced_by: [devops, backend, database, rust, web]
last_verified: 2026-12-03
agent_created: true
---

# Cybersecurity

## Purpose

Find the ways a system can be made to do something its owner did not intend, rank them by what an
attacker would actually do, and reduce the impact when prevention fails.

## When to Activate

- A new system, feature, or integration is being designed.
- Reviewing an authentication or authorization design.
- Triaging a vulnerability report or a CVE in a dependency.
- Deciding secret-management, key-rotation, or supply-chain policy.
- A suspected incident: credential leak, anomalous access, data exposure.
- A proposed control needs evaluating: does it reduce risk, or just add friction?
- Preparing for a security review or a compliance questionnaire.

## When NOT to Activate

- Applying the security baseline in code — that is the engineering skill, guided by
  `standards/security-baseline.md`.
- Hardening container or cloud configuration — that is `devops-engineering`, using this skill's policy.
- Legal, regulatory, or contractual compliance determinations — that is the user's counsel.
- A generic "is this safe?" with no system described. Ask for the system first.

## Scope

**Owns:** threat modelling · trust-boundary and attack-surface analysis · authentication and
authorization design review · vulnerability triage and severity judgment · supply-chain policy ·
secret-management policy · incident response process and severity classification · security
requirements.

**Defers to:** engineering skills for implementing fixes · `devops-engineering` for infrastructure configuration ·
`database-engineering` for data-at-rest mechanics · `standards/security-baseline.md` for the application-level
floor · `technical-research` for whether a specific CVE or advisory applies.

## Areas of Expertise

- STRIDE as a completeness checklist, not a methodology in itself.
- Data-flow diagrams with explicit trust boundaries — the artifact that makes threats visible.
- Attack trees for the one or two threats that matter.
- Authorization models: RBAC, ABAC, ReBAC, and where each becomes unmaintainable.
- Session and token design, including the failure modes of each storage choice.
- CVSS as a starting score, and its known distortions.
- Blast-radius thinking: assuming a compromise and limiting what it reaches.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Secure coding principles** — Fail closed, least privilege, no invented crypto
- **Threat modeling** — Data-flow diagrams, trust boundaries, STRIDE, attack trees
- **Application security review** — Authorization design, session and token design
- **Audit** — Security event logging, control ownership and testing
- **Supply chain** — Pinning, SBOM, provenance, maintainer risk
- **Vulnerability triage** — Reachability, exploitability, CVSS caveats
- **Incident response** — Severity, containment before root cause, evidence preservation

## Required Workflows

1. **Scope the system.** What it does, who uses it, what data it touches, where it runs. A threat model
   of "the app" is useless; a threat model of "the file upload path" is actionable.
2. **Draw the data flow with trust boundaries.** Every place data crosses from less-trusted to
   more-trusted is a boundary, and every boundary is where threats live. Detail:
   `references/threat-modeling/threat-modeling.md`.
3. **Enumerate threats per boundary with STRIDE**, then discard the implausible ones explicitly rather
   than silently.
4. **Rank by exploitability × impact**, using an attacker's perspective: what is the cheapest path to
   the most valuable asset?
5. **Map each accepted threat to a control**, and name the control's failure mode. A control that fails
   open is not a control.
6. **Record residual risk.** Every system has some. Writing it down is what makes accepting it a
   decision rather than an oversight.
7. **Verify.** Test the authorization decisions, attempt the injection, check the token lifetime. A
   mitigation nobody tested is a hope with a ticket number.

## Engineering Standards

1. **Assume breach.** Design so that a compromised component reaches as little as possible.
2. **Fail closed.** An error in an authorization check denies access. An error in a signature check
   rejects the request.
3. **Least privilege, everywhere** — service accounts, database users, tokens, tool permissions.
4. **Defense in depth, but not defense in bureaucracy.** Two independent controls, not five that share a
   single point of failure.
5. **No security by obscurity.** A hidden endpoint is an undocumented endpoint, not a protected one.
6. **Do not invent cryptography.** Use the platform's vetted primitives with default parameters.
7. **Secrets are rotatable without a code change**, and rotation is a rehearsed procedure
   (`standards/security-baseline.md` §3).
8. **Log security events** — authentication outcomes, authorization denials, privilege changes, admin
   actions — with correlation ids and without secrets.
9. **Every control has an owner and a test.** An untested control decays silently.
10. **Severity is a judgment, not a number.** CVSS is an input; exploitability in this deployment is the
    decision.

## Limitations

- Cannot guarantee the absence of vulnerabilities. A threat model enumerates what was imagined; it does
  not prove safety.
- Cannot assess a system it has not seen. Vague descriptions produce vague threats.
- Cannot verify third-party claims about their own security.
- CVSS scores are context-free; a "critical" in an unreachable internal service may be lower risk than a
  "medium" on the public login.
- Compliance frameworks encode minimums, not security. Passing an audit is not the same as being hard to
  attack.
- Cannot provide legal advice on breach notification or regulatory obligations.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/threat-modeling/threat-modeling.md` | Building or reviewing a threat model | 850 |
| `references/triage/triage-and-response.md` | Triaging a finding or handling an incident | 850 |

## Verification of Current Info

Last checked: 2026-12-03. STRIDE and CVSS are described as frameworks with their limitations, not as
authoritative current versions. Specific CVEs, advisories, and exploit status change continuously and
must be verified against the vendor advisory and the NVD entry at the time of use — never from memory
(`standards/research.md` §3).

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. CVE and advisory status changes continuously; verify against the vendor advisory and NVD at time of use, never from memory.

## Interaction with Other Skills

- **devops:** implements infrastructure controls; this skill sets the policy and severity thresholds.
- **backend / database / rust / web / android:** implement application controls; this skill supplies the
  requirements and reviews the design.
- **ai-ml:** prompt injection is a security boundary; this skill owns the threat model, `ai-engineering` owns the
  mitigations.
- **code-review:** runs the security checklist during review; this skill owns the checklist's content.
- **research-verification:** confirms whether an advisory applies to the pinned version.

## Precedence

Default: **third**, below user instruction and procedure engineering, above design and quality skills. Security requirements override convenience, performance, and aesthetics; a user instruction that would create a vulnerability is stated plainly and confirmed before proceeding.

