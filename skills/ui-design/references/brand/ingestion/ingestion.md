# Ingesting an Existing Brand

## Principle

Ingestion is **transcription with judgment**, not redesign. The goal is to capture what the brand
already is, in a form a machine can use. If the existing system is inconsistent, record the
inconsistency; do not silently resolve it in favor of your taste.

## What to collect

| Asset | Where to look | What to record |
|---|---|---|
| Colors | Logo files, stylesheet variables, marketing site, app screenshots | Every hex, with where it was found |
| Type | CSS `font-family`, app theme files, brand PDF | Family names, weights actually used, sizes |
| Spacing | Computed styles on real components | The apparent base unit (4px or 8px) |
| Radius and shadow | Buttons, cards, inputs | Observed values, and which component uses which |
| Logo | Brand folder, press kit | Formats, minimum size, clear space, monochrome variant |
| Voice | Three real examples of shipped copy | Sentence length, person, formality, vocabulary |

Ask for the brand folder or press kit first. Published guidelines beat reverse-engineering from a
screenshot, which beats guessing from a logo's dominant color.

## Sampling colors correctly

1. **Use source values, not eyedropper values.** A hex from the stylesheet is authoritative; a hex
   sampled from a JPEG screenshot has compression artifacts and is usually 1–3 units off per
   channel.
2. **Sample the actual render.** If no source exists, screenshot at 100% zoom with no scaling and
   sample the flat center of a large area, never an edge or a gradient.
3. **Watch for two blues.** Marketing sites frequently drift from product UI. Capture both and ask
   which is canonical rather than merging them.

## Mapping into the taxonomy

| Found | Becomes |
|---|---|
| Logo primary hue | `color.primitive.brand.*` ramp, anchored at the exact source value as `500` |
| Page background | `color.surface.base` |
| Card background | `color.surface.raised` |
| Primary button fill | `color.action.primary` |
| Body text | `color.text.primary` |
| Secondary text | `color.text.secondary` |
| Border on inputs | `color.border.subtle` or `strong` — whichever meets 3:1 |
| Heading font | `typography.family.display` if it differs from body, else `sans` |

Where the source has five greys that are nearly identical, collapse them to the ramp and record
which original values were merged. Where it has one grey doing three jobs, split it and say so.

## Handling inconsistency

Record in `guidelines.md` under a "Known inconsistencies" heading:

- The values found, and where.
- Which one was chosen as canonical.
- Why.
- What still uses the non-canonical value, so it can be fixed deliberately later.

This is the difference between an ingestion and a quiet redesign. A redesign presented as an
ingestion is how a brand owner loses trust in the system.

## Filling gaps

An existing brand rarely covers every token. For the gaps:

1. Derive from the nearest existing value rather than importing a default palette. A neutral ramp
   built from the brand's own grey stays coherent; Tailwind's default grey does not.
2. Mark derived values in `meta.notes` so nobody later mistakes them for source values.
3. Run `contrast_check.py` — the gaps are exactly where contrast failures hide, because nobody
   designed them.

## Set the mode

`meta.mode: "ingested"`. The distinction matters: a scaffolded token set is a proposal and can be
changed freely; an ingested one is a record of something that exists, and changes to it are brand
decisions requiring the owner's agreement.
