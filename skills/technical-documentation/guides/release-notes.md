---
id: release-notes
component: release-notes
domain: technical-documentation
summary: Separate breaking from added from fixed, and give every breaking change a migration path and a date.
load_when: Publishing a release — "users found out about the API change when their integration broke".
bends_when: the only consumer is the team that wrote it — the notes are a record for the archive and the migration path is the pull request
sources: [ms-style, google-style, keepachangelog, write-the-docs]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A note describing the work is written by the team for the team.** "Refactored retry handling" answers the question the author had while making the change, not the question of the reader whose integration broke. → Write what changed for the affected reader and what they should do about it.

**Breaking changes are a risk signal, so they lead.** A reader scanning for whether they are affected wants the danger first; mixing it with improvements makes the scan fail exactly when it matters. → Separate breaking, added and fixed in that order and read the first section as the decision.

**A breaking change without a migration path is a notice, not a note.** Naming the old call and the new one is what turns "your integration broke" into a task the reader can complete. → Give the old signature, the new one, a translation sample and the date the old one stops working.

**Where the only reader is the team, the pull request is the migration path.** An internal library with one consumer has no upgraders, so the note becomes an archive record and its instruction function is served by the diff. → Write the archive entry for that reality instead of pretending there is an external audience.

## What good looks like

A release note says what changed, who is affected, and what to do about it. Breaking changes are a separate section, and each one names the old call, the new call and the date the old one stops working.

## How to

1. Write for the reader who is affected: "webhook retries now back off exponentially" beats "refactored retry handling".
2. Use three sections — breaking, added, fixed — in that order. A reader scanning for risk reads the first and stops, which is the correct behaviour.
3. Give every breaking change a migration path: the old signature, the new one, and a code sample for the translation.
4. Announce deprecations ahead of the release with a date, and carry `Deprecation` and `Sunset` headers where the interface is HTTP.
5. Link to the exact page that changed, not to the docs home. A link that requires searching is a link that is not read.
6. Publish on a cadence even when the release is small. A changelog that appears quarterly is read by nobody and trusted less.
7. Keep a machine-readable changelog alongside the human one, so tooling can read versions and breaking changes without parsing prose.

## Worked example

```markdown
## 3.2.0 — 2026-12-08
### Breaking
`client.send()` returns a `Result` instead of throwing. Migration: wrap in `match`.
Removal of `client.sendOrThrow` on 2027-06-08.
### Added
Batch endpoint accepts up to 500 items (was 100).
### Fixed
Retries no longer duplicate idempotent requests.
```

## Variations

- **Library releases** pair the note with semantic versioning; a breaking change in a patch release is a broken promise, not a typo.
- **SaaS** can ship continuously, so the note is a digest with dates rather than a version; the breaking section still applies.
- **Internal releases** need the same structure for the teams consuming the service, who are users with less patience.
- **Security releases** name the CVE and the affected versions, and delay detail until a patch is available.

## Where this bends

Assumes someone upgrades from an earlier version. For an internal library with one consumer, the migration path
is the pull request and the notes are a record rather than an instruction. `keepachangelog`

## Signals you got it wrong

- One list titled "improvements" containing a breaking change.
- A breaking change announced in a blog post with no date and no migration sample.
- A changelog that stops for two quarters and restarts with a summary.
- Version numbers that do not follow the compatibility they promise.
- The note links to the docs home rather than the changed section.
