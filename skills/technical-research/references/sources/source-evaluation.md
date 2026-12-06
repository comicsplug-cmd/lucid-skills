# Source Evaluation

## Tiers

| Tier | Source | Trust | Verify against |
|---|---|---|---|
| 1 | The artifact: source code, `--help`, an RFC, a spec, an API response | Authoritative | Nothing — it *is* the evidence |
| 2 | Maintainer documentation, release notes, migration guides | High for intent | Tier 1 when the two disagree |
| 3 | Standards bodies, vendor security advisories, regulatory text | Authoritative for requirements | The current revision |
| 4 | Maintainer blog posts, conference talks, tracked issues | Directional | Tier 1–2 |
| 5 | Community Q&A, tutorials, AI recall | **Hypothesis only** | Must be raised to 1–3 before use |

A tier-5 claim that cannot be raised is not stated as fact. It may be stated as "commonly reported,
unverified".

## Staleness signals

Documentation lies in predictable ways. Check for:

- **A version selector that defaults to an old release.** The page is accurate for that release and
  possibly not for yours.
- **No "last updated" date**, on a page about a fast-moving tool. Treat as unknown age.
- **Screenshots of a UI** that no longer matches the current product.
- **Examples using a deprecated import path**, which is a reliable sign the page predates a rewrite.
- **A changelog entry that contradicts the page.** The changelog is closer to the code.
- **Documentation for a feature marked beta in the code** but described as stable in prose.

When a doc and its source disagree, the source is correct and the doc is a bug report waiting to be
filed.

## Independence

Two sources are independent when neither derives from the other. Common false independence:

- Ten blog posts summarizing the same press release.
- A Stack Overflow answer and a blog post that copied it.
- Two vendor pages, one of which is the vendor's own marketing.
- A benchmark and the article reporting that benchmark.

Real independence looks like: the specification and the implementation; two implementations of the same
protocol; a vendor's claim and a third party's measurement.

## Reading a claim's context

Before accepting a number, find:

1. **What was measured?** p50 or p99, throughput or latency, cold or warm.
2. **On what workload?** A benchmark on synthetic uniform data says little about a skewed real dataset.
3. **On what hardware?** A result from a workstation is not a result from a shared container.
4. **At what version?** Performance and behavior change between minors.
5. **Who ran it?** A vendor benchmarking its own product is a claim, not a measurement.

A benchmark without methodology is an advertisement.

## Absence of evidence

| Established | Statement |
|---|---|
| Searched, found nothing | "I did not find X in [sources]. That does not establish it does not exist." |
| Checked the spec's index and full text | "The specification does not define X." |
| Ran the command | "The CLI does not expose X: `<command> --help` shows no such flag." |
| Read the source | "The implementation does not handle X (`path:120`)." |

The first two are much weaker than the last two. Say which one you did.

## Red flags in a technical source

- Confident prose with no version, no date, and no link to the artifact.
- A "best practice" with no stated failure mode.
- Code that would not compile: missing imports, invented function names, pseudocode presented as real.
- A comparison where one side is configured carefully and the other is not.
- Absolute words: "always", "never", "all developers" — in a domain with exceptions.
