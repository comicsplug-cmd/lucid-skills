---
type: knowledge
kind: example
url: https://www.seroundtable.com
---

# Worked example: markup from the page's own data

```json
{
  "@context": "https://schema.org",
  "@type": "Product",
  "name": "Lucid Skills",
  "offers": {"@type": "Offer", "price": "0.00", "priceCurrency": "USD",
             "availability": "https://schema.org/InStock"}
}
```

Rules the example depends on:

- Generate the markup and the visible page from the same data. A hard-coded
  price in JSON-LD will disagree with the rendered one.
- Mark up only what the page shows: markup describes the page, it does not
  make claims.
- Start from the rich result you want, then check that type's eligibility
  rules. Valid markup is not necessarily eligible markup.

<https://www.seroundtable.com>

Cited by [Structured Data](../../Structured Data.md).
