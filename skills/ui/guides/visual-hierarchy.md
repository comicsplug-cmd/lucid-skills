---
id: visual-hierarchy
component: visual-hierarchy
domain: ui
summary: One thing is primary on every screen, and size is the last tool to reach for.
load_when: A screen looks flat, busy, or the user's eye lands somewhere unintended — "the page looks flat".
bends_when: everything on the screen is equally urgent — an alert console or an audit log has no primary, and forcing one hides the rest
sources: [refactoring-ui, material, smartpatterns, learnuidesign]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**Hierarchy is a relation to a norm, not a property of an element.** A filled button ranks first only because the others are outlined; make everything filled and nothing ranks. → Establish the norm first, then break it exactly once.

**A flat screen is usually too loud, not too quiet.** When every element is bold, emphasis has nowhere to go, so the fix is to lower the secondary elements rather than raise the primary. → De-emphasise secondary text, borders and icons before adding weight anywhere.

**Weight and colour rank before size.** A darker heavier label at 14px outranks a lighter grey one at 18px, so size is the last and crudest lever. → Spend weight and colour first and reach for size only when the others are exhausted.

**Grouping is the cheapest layer of hierarchy.** Proximity tells the eye what belongs together before any reading happens, so a larger gap between groups does work a border would. → Make between-group space visibly larger than within-group space.

**Some screens have no primary by design.** An alert console or audit log is a set of equally urgent rows, and forcing one to the top hides the very rows the screen exists to show. → Let hierarchy come from alignment and column weight instead of inventing a winner.

## What good looks like

Squinting at the screen still tells you what it is for. There is one primary element, a clear second,
and everything else recedes — achieved with weight, colour, and space rather than by making the
important thing bigger.

## How to

1. **Decide the one thing.** Per screen, per section: what does the user do here. If two elements
   compete, the screen has no hierarchy, not two hierarchies.
2. **De-emphasise before you emphasise.** The usual cause of a flat screen is that everything is
   equally loud. Make secondary text grey, drop the borders, reduce the icon weight.
3. **Use weight and colour before size.** A 600-weight dark label at 14px outranks a 400-weight grey
   one at 18px. Reaching for size first is what produces the everything-is-huge look.
4. **Let space do the grouping.** Proximity is the strongest grouping cue and the cheapest. Space
   between groups should be visibly larger than space within them, and not by a hair.
5. **Break the pattern once.** Emphasis works by contrast with a norm: one filled button among
   outlines, one coloured row among plain ones. Two exceptions is no exception.
6. **Check it at a squint and in greyscale.** If the hierarchy survives both, it does not depend on
   colour alone or on reading.

## Worked example

```
Before                          After
Title 24/700 black              Title 20/600 near-black
Subtitle 24/400 black           Subtitle 14/400 grey-600
Body 16/400 black               Body 16/400 grey-800
"Save" 16/400 outlined          "Save" 16/600 filled primary
Card border 1px grey            Card: no border, 16px padding
```

Nothing got bigger. The title gained rank because the subtitle lost it, and the button became the only
filled element on the screen.

## Variations

- **Dense data screens** — hierarchy comes from alignment and column weight, not from card chrome.
  Remove containers before adding emphasis.
- **Marketing pages** — the hierarchy is the argument: claim, evidence, action. A page with three
  equally weighted claims has none.
- **Dark mode** — contrast by lightness alone inverts badly. Emphasis shifts to weight and saturation,
  and pure white on black is harsher than a light grey.
- **Native platforms** — Material and HIG both define elevation and emphasis conventions. Follow the
  platform's unless you have a reason, since users read the convention as meaning.

## Where this bends

Assumes something is primary. An alert console or an audit log has no primary, and forcing one demotes the rows
that were the reason for the screen. `smartpatterns`

## Signals you got it wrong

- Every element is bold, so none is.
- The primary action is not visible without scrolling.
- Removing the colour leaves no hierarchy at all.
- Two buttons of equal weight side by side, and a guess about which is safe.
