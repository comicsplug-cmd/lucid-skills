---
id: dependency-risk
component: dependency-risk
domain: security
summary: Know what you ship, and triage by reachability rather than by severity label.
load_when: Adding a dependency, upgrading one, or triaging an audit report — "npm says there's a vulnerability".
bends_when: the path is dynamic — reflection or a plugin loaded at runtime — and static reachability reports unreachable for code on the hot path
sources: [owasp-top10, owasp-asvs, tldrsec, cloudseclist]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**An unpinned dependency is an unreviewed code change by a stranger.** Every install can resolve a different version than the last one. → Pin versions, commit the lockfile and treat a lockfile change as a reviewed change.

**Severity is a property of the advisory, risk is a property of the path.** A high-severity flaw in an uncalled function does not reach the request; a medium one in the hot path does. → Triage by whether the vulnerable function is called with attacker-controlled input.

**Static reachability cannot see a call assembled at runtime.** Reflection and runtime-loaded plugins put code on the hot path that the call graph reports as unreachable. → Treat a clean reachability report as evidence about static paths only and verify dynamic ones by inspection.

**Install-time scripts run with your build credentials.** A postinstall hook executes before any of your code reviews the dependency. → Review unfamiliar packages' scripts and disable scripts where the ecosystem allows it.

**A name that looks right is the cheapest attack.** Typosquatting relies on a one-character difference and a high download count. → Confirm the publisher and repository link and generate an SBOM so a new CVE becomes a query.

## What good looks like

Every dependency is pinned, the lockfile is committed, and a reported vulnerability is assessed by
whether the vulnerable code path is reachable — not by the label on the alert.

## How to

1. Pin versions and commit the lockfile. An unpinned dependency is an unreviewed code change on every
   install, performed by a stranger.
2. Count what you add. A library for one function imports its own dependency tree, its maintainers, and
   their future decisions. The cheapest vulnerability to fix is the dependency you did not take.
3. Triage by reachability, in this order: is the vulnerable function called? with attacker-controlled
   input? is the version actually resolved? A high-severity flaw in an unreachable path is not urgent; a
   medium one in the request path is.
4. Watch the install-time surface. `postinstall` scripts execute with your build credentials. Review them
   for unfamiliar packages, or disable scripts where the ecosystem allows it.
5. Check the name before installing. Typosquatting relies on `lodahs` and `reqeusts`; confirm the
   publisher and the repository link, not just the download count.
6. Generate an SBOM per release, so "are we affected?" is a query rather than an archaeology project.

## Worked example

An audit reports a high-severity deserialization flaw in a transitive package:

```
app → lib-a → lib-b → vulnerable-pkg@1.2.0
```

Three questions decide the response: does `lib-b` call the vulnerable function on our path, is its input
attacker-controlled, and can we reach `lib-b@2` which drops it? If the answer is "no path, no input,
yes" — upgrade at the next scheduled window. If it is "yes, yes, no" — mitigate now.

## Variations

- **Vendored or forked dependencies** for a critical, unmaintained package. Takes ownership of the fix
  and the future CVEs; a real cost, sometimes the right one.
- **Overrides / resolutions** to force a patched transitive version when the parent has not released.
  Fast, and it can break the parent's assumptions — pin the override and re-check on upgrade.
- **Runtime protection** (WAF, sandboxing) as a stopgap for an unpatchable dependency. It reduces
  exposure; it does not remove the flaw.
- **Vulnerability-free is not the goal.** A dependency with no CVEs and no maintenance is a risk too;
  abandonment does not show up in an audit report.

## Where this bends

Assumes reachability is statically computable. Reflection, dynamic import, and runtime-loaded plugins defeat
the call graph, and the tool reports "unreachable" for code on the hot path. `tldrsec`

## Signals you got it wrong

- A lockfile in `.gitignore` — every install resolves differently, and no build is reproducible.
- An audit dashboard at zero because findings were suppressed rather than fixed.
- A dependency added for one helper function, dragging in forty transitive packages.
- Triage that closes every finding labelled "low" without reading the path.
- No SBOM, so a new CVE means grepping lockfiles across repositories.
