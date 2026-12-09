---
id: security-testing
component: security-testing
domain: qa-testing
summary: Probe the authorization boundary and the parser, because those are where the real defects live.
load_when: Adding security checks to a test suite — "we do a pen test once a year and hope".
bends_when: the system is third-party or regulated — probing it is a contract violation, and the work becomes a review of the vendor's evidence
sources: [owasp-asvs, portswigger, google-testing]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**Authorization defects live between the collection and the object.** A check on the endpoint passes while user A reads user B's record by guessing its id. → Test the matrix per role and per object.

**A malformed body is an input the parser will receive.** A 500 with a stack trace is an information leak as well as a robustness failure. → Feed every parser truncated, wrong-typed, and oversized input.

**A system you do not own is not yours to probe.** On a vendor or regulated platform the question becomes contractual, and the evidence is the vendor's attestation. → Test your integration and read what they publish.

## What good looks like

Authorization is tested per object and per role, every parser has a malformed-input case, and dependency scanning runs on every build. The tests live in the repository, not in a report from last year.

## How to

1. Test authorization as a matrix: for each endpoint, a request with no token, with a valid token for the wrong user, and with a valid token for the right user. The middle case is the one that finds the bug.
2. Test object-level access explicitly — user A requesting user B's record id. Collection-level checks pass while object-level checks are missing, and the id is guessable.
3. Feed malformed input to every parser: truncated JSON, wrong types, oversized fields, unicode edge cases, duplicate keys. A 500 on a malformed body is an information leak with a stack trace attached.
4. Test the trust boundary: an admin-only field in a user's request body, a role in a JWT that the server trusts, a header the proxy sets but the app also accepts.
5. Run dependency scanning (lockfile audit, SCA) on every build and fail on a known-exploited advisory. A quarterly scan is a snapshot of a moving problem.
6. Automate what is automatable — authz matrix, input fuzzing, header checks — and reserve human time for logic flaws, which no scanner finds.
7. Keep a regression test for every confirmed vulnerability. A fixed vulnerability with no test returns with the next refactor.

## Worked example

```
for role in [anonymous, userA, userB, admin]:
    for endpoint in endpoints:
        assert response.status != 200 or role is permitted
```

The matrix is dull, mechanical, and catches the majority of real authorization bugs.

## Variations

- **Fuzzing** property-based tools suit parsers and serialisers; a corpus of real payloads beats random bytes.
- **Pen tests** find chained logic flaws and should be scoped to a threat model, not to "the app".
- **Infrastructure scanning** is a different discipline — image CVEs, exposed ports, IaC misconfiguration.
- **Bug bounty** programmes are continuous testing with an economic model; they need triage capacity or they become noise.

## Where this bends

Assumes you may attack the system. On a vendor's or a regulated platform, probing is a contract and possibly a
legal problem; the work becomes reading their attestation and testing your own integration. `owasp-asvs`

## Signals you got it wrong

- Authorization tested only as "logged in versus logged out".
- A malformed body returning a 500 and a stack trace.
- Dependency audit run once, before launch.
- The pen-test report from last year, with findings still open.
- A fixed vulnerability with no test that would catch its return.
