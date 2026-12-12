---
type: principle
priority: consult
---

# Default

**The average open source project is a repository with a license file and hope.**

The first public repository that comes to mind has a license file, a README and no plan: contributions arrive as surprises, decisions as memory, and the maintainer as a single point of failure. Name that default in one line before publishing. Then name its well-known opposite — the fully governed project, foundations and boards and RFC processes before the first user — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any project, and it fails the same way. Move instead to a third answer from a fact of this case: whether users or contributors are wanted, who else can merge, and how many hours the maintainer actually has. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where the standard practice is correct it passes silently. A project a second maintainer could pick up is the goal; a project only its author can operate is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different repository? Is this the license file and hope again? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Licensing](Licensing/Licensing.md) | A license added as an afterthought, or none at all | License chosen at publication, for the users wanted
| [Contributing](Contributing/Contributing.md) |  contributions hoped for, guidelines unwritten | Contributing file before the announcement
| [Governance](Governance/Governance.md) | Every decision in the maintainer's head | Roles and decision rules written down
| [Releases](Releases/Releases.md) | Tags pushed, users left to build from source | Packaged releases with notes and binaries
| [Triage](Triage/Triage.md) | An issue pile growing in the dark | Duplicates linked, labels applied, stale closed
| [Community](Community/Community.md) | A code of conduct file nobody enforces | Health files present and enforced alike
| [Sustainability](Sustainability/Sustainability.md) | One maintainer, unlimited input, slow burnout | Load shared, automation first, pauses allowed

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Open Source](SKILL.md).
