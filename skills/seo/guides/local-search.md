---
id: local-search
component: local
domain: seo
summary: Make the business findable where the search happens — the profile, the address, and the reviews.
load_when: A business with a physical location or a service area — "we rank nationally but not when someone searches 'near me'".
bends_when: the business serves an area from one location — hiding the address removes the proximity signal the pack ranks on
sources: [learningseo, ahrefs-blog]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**The entity is held together by identical details.** Three versions of the name, address or phone split the business into partial entities, so the pack cannot trust either half. → Keep NAP identical across site, profile and directories.

**A templated location page carries no reason to rank.** Swapping the town on the homepage leaves the local evidence absent, which is what a doorway page looks like. → Give each location its own address, hours, staff and photographs.

**The category decides which queries you are considered for.** It is a filter applied before relevance, and changing it later is harder than choosing it correctly. → Set the primary category first.

**Hiding the address also removes the proximity signal.** A service-area business must hide its address, so the pack loses the signal a storefront would have contributed. → Carry the signal with explicitly defined service areas.

## What good looks like

The business profile is complete and matches the site exactly, every location has its own page with its own address and hours, and reviews are answered. A search for the service plus the town returns the business in the local pack.

## How to

1. Claim and complete the business profile: name, category, address, hours, phone, attributes, photos. Completeness is the largest lever available and it is free.
2. Keep the name, address and phone identical everywhere — site, profile, directories, invoices. Inconsistent NAP splits the entity and the pack ignores both halves.
3. Give each location its own page with the address, hours, staff, parking and a map, not a copy of the homepage with the town swapped. A templated page with no local content is a doorway page.
4. Choose the right category, primary first. It decides which queries the pack considers the business for, and it is harder to change later than it looks.
5. Ask for reviews at the moment of delivery, and answer every one — including the bad ones. Volume, recency and response all matter, and a defensive reply is visible to everyone.
6. Use `LocalBusiness` structured data with the same NAP, and keep it generated from the same source as the page.
7. For service-area businesses without a storefront, define the areas served explicitly and hide the address; a fake address is a suspension risk.

## Worked example

```json
{
  "@type": "LocalBusiness",
  "name": "Acme Cycles",
  "address": { "streetAddress": "12 Bridge St", "addressLocality": "Bath" },
  "telephone": "+44 1225 000000",
  "openingHours": "Mo-Fr 09:00-18:00"
}
```

Every value matches the site and the profile, character for character.

## Variations

- **Multiple locations** need a location page per site and a store locator; a single page listing all addresses ranks for none of them.
- **Service-area businesses** rank on the strength of the surrounding pages, since there is no address to anchor them.
- **Reviews** on third-party platforms matter as much as the profile; a rating displayed on the site must be genuine or it is a policy violation.
- **Multi-language regions** need the local pages in the local language, not a machine translation of the national page.

## Where this bends

Assumes the address is an asset. A service-area business hides it and loses the proximity signal the pack ranks
on; the profile's service areas have to carry what the address did. `learningseo`

## Signals you got it wrong

- Three different phone numbers across the site, the profile and a directory.
- One page for twelve locations, with the address in a dropdown.
- A name stuffed with keywords to game the pack — a suspension waiting to happen.
- Reviews requested only when the team remembers.
- A service-area business with an address that turns out to be a mailbox.
