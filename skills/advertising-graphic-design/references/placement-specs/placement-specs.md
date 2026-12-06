# Placement Specifications

## Check, do not recall

Every platform publishes its own current specifications. Fetch them at build time, record the URL and
date, and put them in the build sheet. The table below is a working default, not an authority.

| Placement | Ratio | Typical master | Notes |
|---|---|---|---|
| Feed square | 1:1 | 1080×1080 | Most compatible; safe default |
| Feed portrait | 4:5 | 1080×1350 | More vertical space in feed |
| Stories / Reels / Shorts | 9:16 | 1080×1920 | UI overlays top and bottom |
| Landscape video / in-stream | 16:9 | 1920×1080 | Often shown small; keep type large |
| Display rectangle | 300×250 | 300×250 | One message only |
| Leaderboard | 728×90 | 728×90 | Single line, brand left, CTA right |
| Wide skyscraper | 160×600 | 160×600 | Vertical stack, 3 elements maximum |
| Email header | 2:1 or 3:1 | 1200×600 | Must survive image blocking |

## Safe areas

| Placement | Reserve | Why |
|---|---|---|
| 9:16 stories | Top 14%, bottom 20% | Profile, caption, CTA overlay |
| Feed | 6% each edge | Crop variance across surfaces |
| Display | 10px inner margin | Ad-server padding and border |
| Email | 40px each side | Client padding on mobile |

Design to the safe zone, then check the bleed. An element placed at the edge will be cut on at least one
surface.

## Text in image

Some platforms restrict or de-emphasise text-heavy creative, and all of them penalise unreadable text.

- Keep on-image text to a headline plus a short CTA.
- Put legal text in the primary text field where possible, not baked into the image.
- If a platform applies a text-density check, verify current thresholds rather than assuming a
  remembered rule.

## File requirements

| Requirement | Typical value | Check |
|---|---|---|
| Format | JPG for photographic, PNG for flat colour and transparency | Platform-specific |
| Colour space | sRGB for digital | CMYK only for print |
| Max file size | 1–5 MB depending on placement | Fetch current limit |
| Resolution | 72 ppi is sufficient at correct pixel dimensions | Pixel size matters, not ppi |
| Animation | GIF/MP4 limits vary by placement | See `motion-graphics` for motion |

## Adaptation matrix

Build one master, then adapt by ratio. Keep the hierarchy and brand position constant.

| Master | Variants | Change |
|---|---|---|
| 1:1 | 4:5, 9:16, 16:9 | Recompose, do not stretch |
| 16:9 | 1:1, 4:5 | Move the message above or below the image |
| 9:16 | 1:1 | Reduce to headline plus visual; drop the subhead |
| Any | 300×250 | Separate small-format design, not a scale-down |

Deliver the matrix as a set with matching names, so a media buyer can upload without renaming.

## Naming convention

```
[campaign]_[market]_[audience]_[theme]_[ratio]_v[n].[ext]

conv_uk-finance_broad_proof_1080x1080_v2.png
conv_uk-finance_broad_proof_1080x1920_v2.png
```

A file called `final-final-2.png` costs more in lost time than it saves in naming effort.

## Localisation

| Element | Risk |
|---|---|
| Text expansion | German and Finnish run 30–40% longer than English |
| Right-to-left | Layout mirrors; icons with direction must flip |
| Imagery | Gestures, clothing, and settings carry meaning |
| Currency and date format | Must match the market |
| Legal lines | Required text differs by jurisdiction |

Design with 30% text headroom, or accept a second layout per language.
