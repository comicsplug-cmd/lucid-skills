---
type: principle
name: Proximity
component: Layout
domain: ui
---

# Proximity

**Elements that belong together sit closer to each other than to anything else.**

The eye reads the gap before it reads the label. A smaller gap inside a group and a larger gap
between groups says what belongs together without a border, a card, or a heading — and it is
the cheapest grouping cue a layout has: one spacing token, no extra DOM.

**How it guides.** When two things feel unrelated, look at the gap before adding a divider.
When a section feels noisy, widen the gap between groups before shrinking type or adding
rules. On one spacing scale proximity is a ratio, not a value: the between-group gap is at
least one step larger than the within-group gap (typically 1 : 2 or 1 : 3).

**Breaking it, on purpose.** Distance can be the message: the destructive action sits apart
from the primary action; a dense data table groups by column alignment, not by row proximity.
That is a design decision only when the reason comes from this case — and it is said out loud.
Unintentional crowding is a defect, not a style.

**Guides.** `layout/group-related-fields` · `layout/destructive-action-separation` (planned)

**Sourced from** [Wikipedia: Gestalt Psychology](../../../sources/practitioner/wikipedia-gestalt.md)
