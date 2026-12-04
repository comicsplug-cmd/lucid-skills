# Triage and Response

## Vulnerability triage

Answer five questions before assigning a severity:

1. **Is it reachable?** A vulnerable function in a code path nothing calls is not the same as one on the
   login endpoint.
2. **What is required to exploit it?** Unauthenticated beats authenticated; network beats local.
3. **What does it yield?** Data read, data write, code execution, denial of service, or nothing
   demonstrable.
4. **Is it already exploited?** Check the vendor advisory and the NVD entry for known exploitation —
   verify, never recall.
5. **Is there a compensating control?** A WAF rule, a network boundary, or a disabled feature changes the
   exposure.

## CVSS and its distortions

CVSS gives a base score from context-free factors. It systematically overstates some risks and
understates others:

| Distortion | Effect |
|---|---|
| Ignores deployment context | A "critical" in an unreachable service outranks a "medium" on the public login |
| Ignores compensating controls | A network boundary is invisible to the score |
| Weights confidentiality and integrity equally | Read-only exposure of public data scores like a write |
| Rewards theoretical chains | "Requires physical access plus a race condition" can still score high |

Use the score to sort the queue. Use the five questions to decide the order of work.

### Response times by judgment

| Class | Description | Target |
|---|---|---|
| **Immediate** | Actively exploited, or unauthenticated remote code execution on a reachable surface | Mitigate within hours; rollback or disable is acceptable |
| **Urgent** | Reachable, exploitable, meaningful data or control impact | Days |
| **Scheduled** | Requires privileged access or a chain of unlikely conditions | Next cycle |
| **Tracked** | Not reachable, or impact is negligible | Backlog, with a note |

## Supply chain

- **Pin and lock.** A floating version range means an unreviewed third party ships in your next build.
- **Generate an SBOM per build** so you can answer "are we affected?" in minutes rather than days.
- **Sign artifacts and verify signatures** at deploy. Unsigned artifacts cannot be distinguished from
  substituted ones.
- **Watch for new maintainers** on critical dependencies; ownership transfer is a known attack path.
- **Typosquats**: verify the exact package name against the project's own documentation before adding a
  dependency.
- **Post-install scripts** execute arbitrary code at build time. Disable where the ecosystem allows it.

## Secret leak response

Order matters. Do these in this sequence:

1. **Rotate the secret first.** Not after the investigation. Assume it is already used.
2. **Revoke** the old credential and confirm the revocation took effect.
3. **Assess exposure**: what could that credential reach, and what did the logs show in the window?
4. **Clean history** only after rotation. Rewriting history does not un-leak anything.
5. **Add the detection** that would have caught it earlier — a scanner, a pre-commit hook, a CI check.

Deleting the commit is the instinct and the wrong first move.

## Incident severity

| Severity | Test | Response |
|---|---|---|
| **SEV1** | Confirmed data exposure, or total unavailability of a critical path | All hands, executive notified, status page |
| **SEV2** | Partial outage, or a credible path to exposure not yet realized | On-call plus a second, hourly updates |
| **SEV3** | Degraded but usable, or a single-customer impact | On-call, normal hours |
| **SEV4** | Cosmetic, or a near-miss with no impact | Ticket |

Severity is about impact, not about how interesting the cause is.

## Containment before root cause

The instinct to understand first is wrong during an active incident.

1. **Contain**: revoke credentials, disable the feature, block the traffic, roll back the deploy.
2. **Preserve evidence**: snapshot logs and disk before rotating infrastructure. Rotating away the
   evidence is a common and permanent loss.
3. **Eradicate**: remove the access, patch the path.
4. **Recover**: restore service, verify with a real request.
5. **Learn**: timeline from logs, one primary cause, contributing factors, actions with owners.

## What not to do

- Do not communicate speculation to customers. State what is known, what is being done, and when the
  next update comes.
- Do not delete logs to "clean up" during an investigation.
- Do not patch in production by hand during an incident without recording exactly what changed — it will
  be lost at the next deploy.
- Do not close an incident because service is restored. The cause is still there.
