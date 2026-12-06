# Safe Areas and Localisation

## Safe areas, by placement

| Placement | Reserve | What intrudes |
|---|---|---|
| 9:16 stories / reels | Top 14%, bottom 20% | Profile, caption, CTA overlay |
| 4:5 feed | 6% each edge | Crop variance across surfaces |
| 1:1 feed | 6% each edge | Rounded corners on some surfaces |
| Display | 10px inner margin | Ad-server padding, border |
| Email | 40px each side | Client padding on mobile |
| Print | 3–5mm bleed, 8mm margin | Trim variance |

Design inside the safe zone, then check the bleed. An element at the edge will be cut on at least one
surface.

## Why this is a copy problem too

A headline that fits only when placed at the frame edge is a headline that will be cut. When the safe
area forces a rewrite, the rewrite belongs to `advertising-copywriting` — not to a designer shrinking
type until it fits.

## Localisation: the 30% rule

| Language pair | Expansion vs English |
|---|---|
| German | +30–40% |
| Finnish | +30–40% |
| French | +15–20% |
| Spanish | +15–25% |
| Japanese | −10–20%, but taller line height |
| Arabic / Hebrew | Mirror layout, ±20% |

Design with 30% headroom, or accept a second layout per language. Auto-shrink is not localisation.

## What mirrors, and what does not

| Element | Mirrors in RTL | Note |
|---|---|---|
| Layout columns | Yes | Reading order flips |
| Directional icons (arrows, progress) | Yes | Otherwise they point backwards |
| Logos with text | No | Use a localised lockup |
| Numbers | No | But digit grouping may change |
| Photography | Sometimes | Gestures and settings carry meaning |
| Charts | Usually no | Axis direction is a convention, check it |

## Cultural checks

| Element | Risk |
|---|---|
| Gestures | Offensive in some markets |
| Clothing and settings | Imply a segment you do not serve |
| Holidays and seasons | Northern-hemisphere defaults look wrong in half the world |
| Colour | Meaning differs by market; check the brand's local usage |
| Humour | Rarely survives translation |
| Claims | Regulatory thresholds differ by jurisdiction |

## Currency, dates, and legal lines

- Currency symbol and placement per market, not a converted number with a foreign symbol.
- Date format: 12/03 is two different dates in two markets.
- Legal lines differ: distance-selling rights, pricing display rules, and required disclosures vary.
  Mark `REQUIRES LEGAL REVIEW` where the market is unfamiliar.

## Delivery per market

```
campaign_uk-finance_proof_1080x1920_v2.png
campaign_de-finance_proof_1080x1920_v2.png   (text expanded, legal line localised)
campaign_ae-finance_proof_1080x1920_v2.png   (mirrored, localised lockup)
```

## Checklist

- [ ] Safe areas marked in the template, not eyeballed
- [ ] 30% text headroom, or a per-language layout
- [ ] Directional elements mirrored for RTL
- [ ] Localised logo lockup where the wordmark is text
- [ ] Currency, date, and legal lines per market
- [ ] Cultural review by someone from the market
- [ ] File naming includes the market
