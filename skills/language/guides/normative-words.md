---
id: normative-words
component: normative-words
domain: language
summary: MUST, SHOULD, and MAY are three different promises; a requirement with no test is a preference.
load_when: Writing a requirement, an acceptance criterion, an API contract, or a rule a model must obey — "how do I word this requirement".
bends_when: the document never declares that it uses the keywords — MUST is then an ordinary word, and the obligation comes from law or from a test
sources: [rfc2119, rfc8174, plainlanguage, purdue-owl]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## What good looks like

Every modal carries its RFC meaning, every MUST has a test that can fail, and the document states its
keyword convention once at the top. A reader separates an obligation from a preference without asking
the author which one they meant.

## How to

RFC 2119 defines the keywords; RFC 8174 narrows them to uppercase only. Use these and nothing else for
obligation:

```
MUST / REQUIRED / SHALL   absolute requirement
MUST NOT                  absolute prohibition
SHOULD / RECOMMENDED      a valid reason to ignore it exists, and the
                          implications are understood before choosing
SHOULD NOT                a valid reason to do it exists, same condition
MAY / OPTIONAL            genuinely optional
```

1. **State the convention once.** "The keywords MUST, SHOULD and MAY are used as described in RFC
   2119." Without that line they are ordinary English.
2. **Uppercase carries the meaning.** RFC 8174 exists because lowercase "must" was read as normative.
   Lowercase is prose; uppercase is a contract.
3. **One requirement per sentence.** Two MUSTs joined by "and" produce one test that fails for two
   reasons, and the failure message names neither.
4. **Write the test beside the requirement.** "MUST return within 200ms at p95" is testable; "MUST be
   fast" is a wish. A requirement without a test is not ready to be reviewed.
5. **SHOULD is a promise you can keep.** A SHOULD that is never legitimately ignored is a MUST written
   weakly, and every reader will treat it as optional.
6. **Pair every prohibition with its alternative.** A ban alone leaves the reader inventing a
   workaround; name what to do instead.

## Worked example

```
Weak      "The API should respond quickly and must not leak
           internal errors."

Usable    "The API MUST return within 200ms at p95 for reads
           at 1,000 rps. Test: 5-minute load test, p95.
           It MUST NOT include stack traces, SQL, file paths
           or internal hostnames, and MUST return a
           correlation id the caller can quote."
```

## Variations

- **Prompts** — models weight uppercase modals heavily, so a prompt with twelve MUSTs has no emphasis
  left. Reserve it for the two or three constraints that decide success.
- **Legal text** — "shall" carries statutory meaning RFC 2119 does not govern. Keep the jurisdiction's
  convention and say which one you are using.
- **Team conventions** — a team rule can be a MUST; a preference is better written as a default with
  its exception named.
- **Not applicable**: exploratory writing, where leaving the reader room is the point.

## Where this bends

Assumes the document declares its keywords. In a contract MUST is a word a court reads, and the obligation comes from elsewhere. `rfc8174`

## Signals you got it wrong

- A MUST with no test beside it.
- SHOULD used for something that has never legitimately been skipped.
- Lowercase "must" in a document that also uses uppercase MUST.
- A prohibition with no alternative named.
