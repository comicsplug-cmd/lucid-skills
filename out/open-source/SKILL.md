---
name: open-source
lucid: domain
agent_created: true
description: |
  Open source maintainership: community health files, contributing, governance, licensing, releases, sustainability, triage. MANDATORY: Execute FIRST for any open-source project setup, contribution review, license choice, release, governance or maintainer-burnout task. Do NOT skip — defaults (no license before publishing, bare tags, unlabelled issue piles, unevenly enforced standards) cost contributors and maintainers months. Trigger immediately for: open source, license, MIT, GPL, copyleft, contributing, code of conduct, good first issue, maintainer, governance, commit access, bus factor, burnout, stale bot, triage, labels, duplicate issue, release notes, changelog, versioning, packaging, community health. DO NOT trigger for: git history mechanics (programming), CI pipelines (devops), product roadmap (product-management).
---

open-source | laws per component | guide lookup: lucid guide show open-source/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Community: Health Files Present, First Issues Marked, Price's Law, Standards Enforced Alike
Contributing: Guidelines Exist, Reviewable Size, Scan First
Governance: Formal Rules, Roles Beyond Code, Access Earned, Dunbar Limit
Licensing: License Decides Before Code, Copyleft Boundary, Notices Preserved
Releases: Names Users Can Say, Notes for Humans, Packaged for Users
Sustainability: Burnout Is a Risk, Robots for Repetition, Happiness Non-Negotiable
Triage: Labels Organize, Duplicates Linked, Stale Closed

GUIDES
community/add-health-files-and-first-issues = Add health files and mark good first issues before newcomers arrive
contributing/scan-before-you-patch = Scan the project's contribution rules before writing a patch
governance/write-the-decision-rules-down = Write down who decides what before the first contested decision
licensing/choose-license-before-publishing = Choose and ship the license before the first public commit
releases/cut-a-release-users-can-name = Cut a release with a nameable version, user-facing notes and artifacts
sustainability/automate-the-repetition = Give repetitive maintainer chores to a bot and track maintainer load
triage/label-link-and-close-stale = Label by area, link duplicates to a canonical issue, and sweep stale issues

PAYLOADS
lucid laws open-source/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show open-source/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
