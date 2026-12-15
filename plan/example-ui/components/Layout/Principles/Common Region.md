---
type: principle
name: Common Region
component: Layout
domain: ui
---

# Common Region

**A shared enclosure binds its contents before any inner cue is read.**

A border, a background panel, or a card creates a region, and everything inside it is read as
one group even when the items are far apart. Enclosure is the strongest grouping cue — which
is why it is the one to spend last, not first.

**How it guides.** Reach for proximity and alignment first; add an enclosure when a group must
be bound across distance (a summary panel, a destructive zone, a repeated card). When a
region exists, let it do the grouping: drop the extra divider and the repeated label inside
it. One region per meaning — nested boxes read as noise.

**Breaking it, on purpose.** A region may be left open on one side (a top border only, a
bleed to the edge) when the content continues beyond it — a table row group, a scrollable
list. The open edge says "this continues"; that is a decision when the continuation is real,
and a bug when it is not.

**Guides.** `layout/group-related-fields` · `layout/implied-grid` (planned)

**Sourced from** [Wikipedia: Gestalt Psychology](../../../sources/practitioner/wikipedia-gestalt.md)
