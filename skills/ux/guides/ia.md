---
id: ia
component: ia
domain: ux
summary: Structure follows how people group things, and labels are theirs, not yours.
load_when: Designing navigation, naming sections, or a menu has grown by accretion — "people can't find the settings".
bends_when: the users are not the ones who will browse it — an expert tool's grouping follows the domain's structure, and the users' model is the domain's
sources: [nng-cardsort, nng-heuristics]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**Navigation is a prediction the user makes before looking.** They guess which section a thing lives in; when the guess fails they switch to search, so the test of IA is the first guess rather than the eventual find. → Test whether people predict the right section, not whether they can find the item.

**Labels are signposts in the user's vocabulary.** A label using internal terminology points somewhere the user would never look because they would not have typed that word. → Take labels from the card sort and search logs, not from the glossary or the org chart.

**A card sort reveals the grouping available to its participants.** In an expert tool the users' model is the domain's structure, so the sort reproduces the manual's table of contents and says nothing about how a newcomer would navigate. → Ask who will actually browse before treating a sort as the taxonomy.

**Depth costs a click and a chance to be lost.** Each added level makes the location less predictable and the breadcrumb less useful, while breadth makes the labels carry more of the meaning. → Trade depth for breadth when the labels can still be distinguished.

## What good looks like

The top-level structure has five to seven items, named in the users' vocabulary, and someone can
predict where a thing lives before looking. Depth is traded for breadth, and the labels came from a
study rather than from the org chart.

## How to

1. **Run a card sort before inventing a taxonomy.** Open sort to learn their groupings, closed sort to
   test yours. 15 participants for a card sort — a different number from a usability round, because the
   method is different.
2. **Use their words.** A label is a signpost, not a description. If participants call it "billing" and
   your nav says "financial operations", the signpost points elsewhere.
3. **Prefer breadth to depth.** Two levels of seven beat four levels of three; each extra level costs a
   click and a chance to get lost.
4. **Make it predictable, not discoverable.** The test of IA is not whether the item can be found by
   searching, but whether a person guesses the right section first.
5. **Do not mirror the org chart.** Customers do not know which team owns a feature, and reorgs should
   not move navigation.
6. **Prune on a schedule.** Navigation accretes one item per quarter and nobody removes any. An annual
   pass that asks what each item's traffic is finds the dead ones.

## Worked example

```
Closed card sort, 15 participants, 42 cards, 5 proposed groups.

Group "Account" received 3 cards it was not designed for
  (invoices, plan change, payment method) — 14/15 put them there.
Group "Settings" received 11 cards, 6 of which also went to
  "Account" by at least half the participants.

Outcome: merge Account and Settings; the distinction existed
only in the internal taxonomy.
```

The merge is the finding. A tree test would have shown it as a coin-flip on half the tasks.

## Variations

- **Tree testing** — validates a proposed structure without any visual design. Cheap, and it isolates
  IA from visual problems.
- **Search-led products** — IA still matters for the results page: facets and categories are
  navigation. Sort the facets by what people filter on, not by what is easy to index.
- **Deep hierarchies** — a domain with genuinely nested content (legal, medical) can justify depth.
  Keep a breadcrumb and a persistent search, and accept that most people will use search.
- **Multi-product suites** — one navigation per product, not one per company. Users arrive at a
  product, not at your portfolio.

## Where this bends

Assumes the users' grouping is available. In an expert tool the domain's structure is the users' model, and a
card sort returns the manual's table of contents. `nng-cardsort`

## Signals you got it wrong

- More than seven top-level items.
- A section named after a team or a codename.
- Every item has roughly equal traffic, which usually means nobody can tell them apart.
- Finding something requires knowing where it is.
