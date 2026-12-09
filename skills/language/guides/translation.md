---
id: translation
component: translation
domain: language
summary: Translate meaning and register, not sentences, and keep the source text translatable in the first place.
load_when: Getting copy into another language — "the German page reads like it was written by a machine, because it was".
bends_when: the target language has no equivalent distinction — the translator invents a term or imports the source word, and both are visible
sources: [plainlanguage, economist-style]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A translation is a new utterance in a new market, not a recoding of the source.** Idioms and formality do not survive word-for-word, so the intent has to travel separately. → Brief the translator on meaning and market, not just the file.

**The source sets the ceiling of the translation.** Fragmented strings and stacked noun phrases fix the target's word order before the translator sees them. → Write short, whole strings with placeholders.

**Length is a design input, not a translation problem.** German runs about a third longer and Chinese shorter, so a layout built on English width fails in the target. → Test the layout with the longest language and budget for expansion.

**Formality belongs to the market, not to the source.** German business copy is more formal and Japanese politeness changes the whole sentence. → State the register per market.

**A distinction absent in the target has to be decided.** Where no equivalent category exists, the translator either invents a term or imports the source word, and both are visible to the reader. → Set the term in a glossary before translation and review it with a native speaker.

## What good looks like

The translated page reads as though it was written in that language for that audience. Idioms are replaced rather than translated, formality matches the market's expectation, and the layout survives the change in length.

## How to

1. Write the source so it can be translated: short sentences, one idea each, no idioms, no noun strings. Most bad translations are bad source text with a language layer applied.
2. Translate meaning, not words. "Hit the ground running" has no German equivalent; the translator needs the intent, which means a brief, not just a file.
3. State the register per market. German business copy is more formal than English; Japanese politeness levels change the whole sentence; French uses more words for the same idea.
4. Budget for expansion — 30% longer in German and Finnish, shorter in Chinese — and test the layout with the longest language, not English.
5. Keep strings whole with placeholders and plural rules, so the translator can reorder the sentence. Concatenated fragments cannot be translated.
6. Give the translator context: a screenshot, the surrounding sentence, the button width. A string in a spreadsheet is a guess.
7. Use a native reviewer for the market, not a fluent speaker of the source language. Fluency in English does not make someone a good German copywriter.

## Worked example

```
source   "Get started — it's free"
×  de    "Loslegen — es ist kostenlos"      (literal, stiff)
✓  de    "Kostenlos starten"                 (same promise, German register)
```

## Variations

- **Machine translation** is fine for support content read once, and wrong for a headline, a legal term or anything a customer keeps.
- **Transcreation** rewrites the campaign for the market; it costs more and is the only option when the concept is cultural.
- **Right-to-left languages** change layout, not just words — the design has to be built for it.
- **Terminology** needs a glossary per product, or the same feature has three names across four locales.

## Where this bends

Assumes the distinction exists in the target. Where it does not — grammatical gender, a legal category with no
counterpart — the translator invents a term or imports the source word, and either choice is visible. `economist-style`

## Signals you got it wrong

- A translated page with English sentence rhythm and English word order.
- The same formality in every market because the source had one tone.
- A button whose German label wraps to three lines.
- Strings assembled from fragments, so word order cannot change.
- No glossary, and the product name translated in one place and not another.
