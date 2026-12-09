---
id: ai-visibility
component: ai-visibility
domain: seo
summary: Be the source an answer engine cites, by being clear about entities and quotable about facts.
load_when: Traffic from search is falling while AI answers appear above the results — "ChatGPT recommends our competitor and not us".
bends_when: the answer surface summarises without attribution — there is no citation to win, and the only lever is being in the corpus the summary came from
sources: [seroundtable, seofomo]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**An answer that carries no link offers nothing to win.** With no citation to earn, ranking becomes a means of being read into the corpus rather than a source of clicks. → Optimise for being the clearest source the answer draws from.

**An entity the system cannot resolve is not cited.** Three descriptions of the same company give it no stable thing to refer to, so it cannot attribute an answer to you. → Keep organisation and product names consistent everywhere.

**A fact is quotable only when it carries its own caveats.** "Significantly faster" cannot be lifted without losing meaning, while a number with a unit, date and source can. → Write facts as complete, extractable sentences.

**The click metric undercounts the value that remains.** Brand searches and direct traffic can hold while informational clicks fall, so rankings alone describe the loss incorrectly. → Measure brand search and direct traffic alongside rankings.

## What good looks like

The site is unambiguous about who it is, what it sells and where, and its facts are stated in sentences an answer engine can lift whole. Brand searches and direct traffic hold up even as click-through from informational queries falls.

## How to

1. Accept the shift in the query mix: informational queries increasingly end in an answer, and the click that remains is for the thing that cannot be summarised — a tool, a price, a transaction.
2. Make entities explicit: consistent organisation and product names, `Organization` and `Product` structured data, an about page that states what the company does in one sentence.
3. Write facts as extractable sentences — a number, a unit, a date, a named source in the same sentence. "We reduced p95 latency by 40% in the 2026 benchmark" can be quoted; "significantly faster" cannot.
4. Keep the pages that answer a question complete enough to be worth citing: the definition, the caveat, the exception. An answer engine cites the page that says the whole thing.
5. A ranking for a citation is not the goal. Citations follow from being the clearest source, not from a keyword density target.
6. Measure differently: brand search volume, direct traffic, and referral traffic from assistant surfaces, alongside classic rankings.
7. Watch the reporting, not the rumour. What answer engines actually crawl and cite changes monthly, and most of the advice about it is speculation.

## Worked example

```
×  "Our platform is significantly faster than alternatives."
✓  "Median checkout latency is 210ms at 1,000 requests per second (2026 benchmark, 3 regions)."
```

The second sentence can be quoted with its caveat intact, which is what makes it citable.

## Variations

- **Local and commercial intent** still converts through classic results and maps; informational content is where the displacement is.
- **Branded queries** are the durable asset — an answer engine that knows the brand sends the user to it.
- **Comparison pages** are heavily cited and heavily competed; they need real testing, not a table of marketing claims.
- **Structured data** helps entity resolution; it does not guarantee inclusion in an answer.

## Where this bends

Assumes the engine attributes. Where a surface answers without citing, there is no link to earn; the lever is
being in the corpus the summary came from, which the page cannot measure. `seroundtable`

## Signals you got it wrong

- A strategy built entirely on a rumoured ranking factor for AI answers.
- No consistent entity — three different company descriptions across the site and the profiles.
- Facts written as adjectives, so nothing is quotable.
- Informational traffic collapse treated as a technical bug for three months.
- No measurement of brand search or direct traffic at all.
