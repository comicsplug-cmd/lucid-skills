---
type: component
domain: ui
name: Layout
---

# Layout

How things are placed on the surface: grouping, alignment, grid, and what happens when the
screen narrows. The laws below are the ones a designer runs before drawing a border, a card,
or a second column.

## Laws

### Grouping — the Gestalt set (this component's core)

| Law | One line | Guides |
|---|---|---|
| [Proximity](Layout/Principles/Proximity.md) | Elements that belong together sit closer to each other than to anything else. | `layout/group-related-fields` |
| [Similarity](Layout/Principles/Similarity.md) | Things that look alike are read as one kind, whatever their distance. | `layout/group-related-fields` |
| [Common Region](Layout/Principles/Common Region.md) | A shared enclosure binds its contents before any inner cue is read. | `layout/group-related-fields` |
| Continuity | The eye follows a line; items on one line or one curve read as one group. | `layout/align-labels-and-controls` (planned) |
| Closure | The eye completes a broken shape; an implied container groups as strongly as a drawn one. | `layout/implied-grid` (planned) |
| Alignment | Every element lines up with something else; a shared edge is a relationship. | `layout/align-labels-and-controls` (planned) |

### Responsive — split out into `Responsive Layout`

Breakpoints · One Grid · Scale · Overflow · Chrome Budget · Stacking Order live in the sibling
component `Responsive Layout` (Layout carried 12 laws, over the cap of 8).

## Guides

| Guide | Job | Laws |
|---|---|---|
| [group-related-fields](../../guides/layout/group-related-fields.md) | Make a form read as groups without adding borders | Proximity · Similarity · Common Region · Alignment |
| `layout/align-labels-and-controls` (planned) | Put labels, inputs, and errors on one vertical line | Alignment · Continuity |
| `layout/destructive-action-separation` (planned) | Separate the irreversible action from the primary one | Proximity (broken on purpose) |

## Where this bends

The content has no natural grouping — a dense data table, a price comparison, a log view.
There the eye scans by column, and column alignment outranks row proximity: a deliberate
break of Proximity, resolved by the `layout/implied-grid` guide.
