---
type: principle
priority: inspiration
---

# Default

**The default answer is the average answer, and the average answer is not shipped.**

The first answer that comes to mind is the average of everything already made in this craft, and it feels right because it is familiar. Name that default in one line before acting. Then name its well-known opposite: that is the second answer, and it is a default too. Refuse both unless the case truly asks for one, and move instead to a third answer that comes from a fact of this case — its project, audience, constraints or odd details. A choice that could only belong here is the goal; a choice that could belong anywhere is the default wearing new clothes. Do not swap one cliche for its opposite, and do not treat the escape as a habit: if the move you are making is the move you made last time, it is a default now. This loop governs only choices left open. Where no choice is open, or the user asked for the plain standard version, it passes silently. In this domain the loop is inspiration for framing, never a licence. The principles here are mostly floors: correctness, safety and evidence standards that a novel answer does not get to trade away. Use the loop only to check the reflex: name the default approach and the assumption inside it, then verify that assumption against the facts of this case before applying the standard treatment. Uniqueness is not a goal here; fit to the case is.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Authentication](Authentication/Authentication.md) | Email + password, fast hash, session cookie — the tutorial flow, unexamined | Slow memory-hard hashing, breached-list screening, enumeration resistance in text and time |
| [Authorization](Authorization/Authorization.md) | Route-level role checks sprinkled through handlers | Server-side, per-object checks from one place; absence of a rule is defined, not a grant by accident |
| [Cloud Identity](Cloud Identity/Cloud Identity.md) | Long-lived access keys in environment variables, one key per service | Short-lived credentials scoped to deploy vs run; no wildcard trust |
| [Cryptography](Cryptography/Cryptography.md) | Roll a token format with a hand-picked algorithm and a home-made KDF | Vetted primitives and constructions only; authenticated encryption; the key lifecycle designed |
| [Dependency Risk](Dependency Risk/Dependency Risk.md) | Install the package whose name looks right, unpinned | Pinned, reviewed dependencies; install-time scripts treated as code execution |
| [Headers](Headers/Headers.md) | One global header block copied from a checklist | Per-context policy (CSP is a document policy); no credentialed wildcard |
| [Input Validation](Input Validation/Input Validation.md) | A denylist regex on the input field | Validate at the sink's expectations after canonicalisation; encoding is a separate control |
| [Output Encoding](Output Encoding/Output Encoding.md) | Escape everything the same way, everywhere | Encoding chosen by the sink; URL schemes treated as executable input |
| [Secrets](Secrets/Secrets.md) | Secrets in `.env` files copied between environments | Per-environment credentials, rotation that needs no deploy, nothing secret in git or URLs |
| [Security Logging](Security Logging/Security Logging.md) | Log every request line and call it an audit trail | Stable identifiers, tamper-evident records, secrets never logged |
| [Sessions](Sessions/Sessions.md) | A signed token with no server record and no expiry story | Server-side session record that can be ended; idle and absolute limits; fixation resisted |
| [Threat Modelling](Threat Modelling/Threat Modelling.md) | A brainstorm after the code ships, threats listed with no controls | Model at boundaries before building; every finding ends at a named control |

→ Take this principle as inspiration when framing work in this domain: name the default approach and its hidden assumption, verify the assumption against this case, then apply the component's principles unchanged.

Stated by [Security](SKILL.md).
