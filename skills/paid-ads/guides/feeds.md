---
id: feeds
component: feeds
domain: paid-ads
summary: Generate the feed from the catalogue, make the title the query, and diagnose a disapproval by attribute.
load_when: Running Shopping or catalogue ads — "half the products are disapproved and the rest never show".
bends_when: the catalogue is sparse or its attributes are free text — the generated title has nothing to match a query with, and the fix is upstream in the data
sources: [merchant-center, google-ads, solutions8]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**The feed is a projection of the catalogue, not a document.** A hand-maintained copy drifts from the product data within days, and the drift first appears as a wrong price in front of a customer. → Generate the feed from the same source as the page.

**The title is the query surface.** In shopping it is the largest free ranking input, so an internal SKU description gives the matcher nothing to work with. → Write the title as the words a buyer would search.

**A rule that repairs every title is a symptom, not a fix.** It hides missing attributes in the source that also feeds the product page. → Fix the data upstream and use rules only to transform.

**A missing identifier fails before any bid matters.** Matching and reach are decided by attributes, so optimisation cannot recover a product the system cannot place. → Fill required attributes before tuning the campaign.

## What good looks like

The feed is generated from the same source as the product page, every required attribute is populated, and a disapproval is traced to the attribute that caused it rather than to a guess.

## How to

1. Generate the feed from the catalogue on a schedule. A hand-maintained spreadsheet drifts from the site within a week, and the drift is invisible until a customer sees the wrong price.
2. Fill the required attributes for the item type: id, title, description, link, image_link, availability, price, brand, and gtin or mpn. Missing identifiers reduce matching and reach before any bid matters.
3. Write the title as the query: brand, product type, key attribute, size or colour. It is the largest single ranking input in shopping, and it is free to improve.
4. Use feed rules to transform, not to repair. A rule that rewrites every title is a signal that the source data is wrong and should be fixed upstream.
5. Keep price and availability in near real time. An in-stock claim for an out-of-stock item is both a policy violation and a refund.
6. Group variants with `item_group_id` so the platform shows one card with options rather than five competing cards splitting the same traffic.
7. Read diagnostics weekly and fix the largest reason, not the loudest: missing identifiers, image quality, price mismatch, policy.

## Worked example

```
id            SKU-4471-BLK-M
title         Acme Merino Crew Socks — Black, Medium
item_group_id SKU-4471
gtin          0012345678905
availability  in_stock
```

The group id collapses six variants into one card; the title carries the attributes people search.

## Variations

- **Multi-country feeds** need per-market price, currency, availability and language — one feed translated is not one feed localised.
- **Local inventory ads** add store code and quantity, and require a business profile per location.
- **Supplementary feeds** patch a subset of attributes without regenerating everything; useful for promotions, dangerous as a permanent fix.
- **Custom labels** (0–4) are the cheapest segmentation you have: margin band, season, bestseller — then bid by label.

## Where this bends

Assumes the catalogue carries the attributes. Where colour and size are free text or absent, the generated title
has nothing to match on and no feed rule recovers it; the fix is in the product data. `merchant-center`

## Signals you got it wrong

- A spreadsheet uploaded weekly, edited by three people.
- Titles that are internal SKU descriptions.
- Disapprovals triaged by re-uploading the whole feed.
- Out-of-stock items advertised for days because availability syncs nightly.
- Every variant as its own card, competing with itself.
