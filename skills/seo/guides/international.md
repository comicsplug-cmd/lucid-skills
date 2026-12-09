---
id: international
component: international
domain: seo
summary: Give every locale one URL, a reciprocal alternate set, and a self-referential canonical.
load_when: Launching a translated or regional version of a site — "our German pages aren't ranking, the English one shows instead".
bends_when: the locales serve near-identical pages — the alternate set splits authority instead of dividing it
sources: [google-i18n, essentials, learningseo]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A locale a crawler cannot reach does not exist.** A language redirect based on IP or browser settings hides every other version from discovery and breaks shared links. → Give each locale its own crawlable URL.

**An alternate set is a claim that must be returned.** A one-way annotation is ignored, so the set is only valid when each page points back to the others and to itself. → Make the alternates complete and reciprocal.

**A canonical pointing at another locale cancels the translation.** It tells the system the local page is a duplicate, so the work on that locale is deindexed. → Keep each canonical self-referential.

**Near-identical locales compete rather than divide.** Two pages with the same content target the same query, so the alternate set splits authority between them. → Give each locale genuinely different content.

## What good looks like

Each locale has exactly one URL. The alternate set is complete, reciprocal and includes the page itself, and the canonical on each locale points at that locale. A crawler can find every version from any one of them.

## How to

1. One URL per locale — a path (`/de/`), a subdomain, or a country-code domain. A redirect based on `Accept-Language` or IP hides every other locale from a crawler and breaks shared links.
2. List every alternate on every page, including a self-reference, and make each alternate link back. A one-way annotation is ignored, which is the most common failure.
3. Add `x-default` pointing at the selector page or the global fallback, so unmatched languages have a destination.
4. Keep the canonical self-referential per locale. A canonical pointing at the English page deindexes every translation you just paid for.
5. Translate the content, not the template. Machine-translated pages with identical structure are treated as low value and rarely rank.
6. Treat geo-targeting as a hint. Content, links and local relevance outweigh a country code or a Search Console setting.
7. Freeze the URL pattern before launch. Changing `/de/` to `/de-de/` later is a migration with a redirect map, not a settings change.

## Worked example

```html
<link rel="alternate" hreflang="en" href="https://example.com/en/pricing">
<link rel="alternate" hreflang="de" href="https://example.com/de/preise">
<link rel="alternate" hreflang="x-default" href="https://example.com/pricing">
<link rel="canonical" href="https://example.com/de/preise">
```

The self-reference and the canonical agree, which is what makes the set valid.

## Variations

- **Country-code domains** signal geography strongly and split authority across domains; subdirectories consolidate it.
- **Same language, several regions** (`en-gb`, `en-us`) need genuinely different content — currency, spelling, shipping — or one of them cannibalises the other.
- **Language selectors** belong on the page, not in a redirect; a crawler that cannot reach `/ja/` will never index it.
- **Localised slugs** help click-through and hurt maintenance; pick one policy and apply it everywhere.

## Where this bends

Assumes the locales differ. `en-gb` and `en-us` serving near-identical pages compete for the same query, and the
alternate set then splits authority instead of dividing it. `google-i18n`

## Signals you got it wrong

- hreflang present on the German page and absent on the English one.
- Every locale's canonical pointing at the English URL.
- An IP redirect on the root domain, so a crawler from the US never sees `/de/`.
- Translated body copy with English meta titles and descriptions.
- A locale added by changing the URL pattern, with no redirects from the old one.
