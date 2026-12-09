---
id: threat-modelling
component: threat-modelling
domain: security
summary: Find the attacks worth designing against before the code exists.
load_when: A feature touches authentication, money, personal data, or a trust boundary — "what could go wrong here".
bends_when: the system is assembled from managed services — the threats live in configuration and IAM, not in the design the model reviews
sources: [owasp-asvs, owasp-top10, cwe, owasp-cheatsheets]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A threat exists at a boundary, not inside a box.** Data crossing between parties that do not share an authorization domain is where identity, integrity and visibility change hands. → Draw the flow and mark each boundary before listing threats.

**A checklist finds threats a brainstorm misses.** STRIDE asks a different question of each boundary, including the ones nobody thought to worry about. → Walk the six questions per boundary and record the ones that are plausible.

**A finding without a named control is a slogan.** Validate input cannot be verified, while SQL injection with a CWE id and parameterized queries can. → Name the control and the weakness for each plausible threat and rank by what an attacker gains.

**A model written after the code ships is documentation, not a design tool.** Its findings arrive too late to change the shape without a rewrite. → Produce it while the design is still cheap to change.

**On managed services the diagram is not the attack surface.** The provider owns the boxes, so what remains to attack is configuration and IAM. → Model roles, trust policies and permissions with the same care given to drawn boundaries.

## What good looks like

A one-page diagram with the trust boundaries marked, and a short list of the attacks that cross each one
— each with the control that answers it. Produced before the design is settled, not after.

## How to

1. Draw the data flow: browsers, services, queues, stores, third parties. Half a page.
2. Mark every **trust boundary** — where data moves between parties that do not share an authorization
   domain. Browser to API is one; a service to its own database usually is not.
3. Walk STRIDE across each boundary. It is a checklist, not a methodology:

   | Letter | Threat | Question |
   |---|---|---|
   | S | Spoofing | Can a caller claim an identity it does not hold? |
   | T | Tampering | Can data change in transit or at rest unnoticed? |
   | R | Repudiation | Can an actor deny an action that happened? |
   | I | Information disclosure | Can a caller read what it should not? |
   | D | Denial of service | Can one caller exhaust a shared resource? |
   | E | Elevation of privilege | Can a caller reach a role it was not granted? |

4. For each plausible threat, name the control and the CWE id. "SQL injection, CWE-89, parameterized
   queries" is a finding; "validate input" is a slogan.
5. Rank by what the attacker gains, not by likelihood alone. A high-impact path still gets a control
   when the control is cheap.

## Worked example

A password reset flow, boundary by boundary:

- **S** — the reset token is a bearer credential: bound to the account, single use, 15-minute expiry.
- **I** — the response to "reset sent" is identical whether or not the address exists.
- **T** — the token is signed or stored server-side, not a reversible encoding of the user id.
- **E** — the token grants password reset only, not session issuance for another account.

## Variations

- **Attack trees** instead of STRIDE for one high-value target (payments, admin console): start from the
  attacker's goal and decompose. More depth, less coverage.
- **LINDDUN** when the risk is privacy rather than intrusion — linkability, identifiability, and the
  rest of that set.
- **Compliance-driven** when an ASVS level is contractually fixed: work from the ASVS chapter list and
  record the level per requirement.
- **No model needed** when a change adds no data, no boundary, and no privilege. A copy edit does not
  need one, and requiring it trains people to ignore the exercise.

## Where this bends

Assumes the attack surface is the design. On managed services it is configuration and IAM, which the diagram does not show. `owasp-asvs`

## Signals you got it wrong

- A model with no diagram — the boundaries *are* the model; prose without them is a wish list.
- Controls without CWE ids — two people read "improper input handling" as different findings.
- Every threat marked low — the ranking was done by optimism rather than by impact.
- The model produced after the code shipped — it becomes documentation of decisions already made.
