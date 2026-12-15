---
id: layout/group-related-fields
title: Group related fields so the form reads without borders
description: Group form fields by proximity, similarity, and alignment before adding borders.
category: layout
principles: [Proximity, Similarity, Common Region, Alignment]
updated: 2026-12-15
---

# Group related fields so the form reads without borders

A settings form reads as a wall when every field sits at one rhythm. The fix is not a border
around every section — it is grouping by task, one spacing scale with a stated ratio, and one
alignment line. Enclosure is spent last, and only where it carries meaning.

## When to use

- A form or settings page has more than ~5 fields and feels like a list, not a set of tasks.
- You are about to add cards, dividers, or section borders to "organize" it.
- Not for: a single-field form, a search bar, or a filter panel (use the `spacing/scale` laws).

## Do this

1. **Group by what the user is doing**, not by the data model or the API order. Write the
   group names as headings first: "Profile", "Notifications", "Danger zone".
2. **Keep the DOM in visual order** — group by group. Tab order follows the DOM, so a visual
   reorder without a DOM reorder breaks keyboard users.
3. **Set one spacing scale and use ratios, not values.** Label → control is the smallest gap;
   between fields is one step larger; between groups is at least twice the between-field gap.
   A 4 / 8 / 48 px ladder (1 : 2 : 12) is enough.
4. **Put labels and controls on one vertical line.** A two-column grid (label column +
   control column) makes every label share an edge and every control share another; hints and
   errors sit directly under the control they belong to, aligned to the control edge.
5. **Use `fieldset` + `legend` only where the group is a real semantic unit** (a radio group, a
   checkbox set). For the other groups, the heading is enough — proximity does the binding.
6. **Spend Common Region once, where it carries meaning.** Enclose a group when it must be
   bound across distance or carries a warning — the destructive zone. Then drop inner
   dividers: the region is already the grouping cue.
7. **Use Similarity deliberately.** One style per control kind; the primary action appears
   once; the destructive action is the only element in its style on the page.

```html
<form class="settings" aria-labelledby="settings-title">
  <h1 id="settings-title">Settings</h1>

  <section class="group" aria-labelledby="profile-heading">
    <h2 id="profile-heading">Profile</h2>
    <div class="field">
      <label for="name">Display name</label>
      <input id="name" name="name" autocomplete="name">
    </div>
    <div class="field">
      <label for="email">Email</label>
      <input id="email" name="email" type="email" autocomplete="email"
             aria-describedby="email-hint">
      <p id="email-hint" class="hint">Used for sign-in only.</p>
    </div>
  </section>

  <section class="group" aria-labelledby="notify-heading">
    <h2 id="notify-heading">Notifications</h2>
    <div class="field field--inline">
      <input id="digest" name="digest" type="checkbox">
      <label for="digest">Weekly digest</label>
    </div>
    <div class="field field--inline">
      <input id="product" name="product" type="checkbox">
      <label for="product">Product updates</label>
    </div>
  </section>

  <section class="group group--danger" aria-labelledby="danger-heading">
    <h2 id="danger-heading">Danger zone</h2>
    <p>Deleting your account removes every project and cannot be undone.</p>
    <button type="button" class="btn btn--destructive">Delete account…</button>
  </section>
</form>
```

```css
.settings {
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-6: 24px;
  --space-8: 32px;
  --space-12: 48px;

  display: grid;
  gap: var(--space-12);              /* between groups: 48px */
  max-width: 42rem;
  font: 1rem/1.5 system-ui, sans-serif;
}

.group {
  display: grid;
  gap: var(--space-2);               /* between fields: 8px */
}

.group > h2 {
  margin: 0 0 var(--space-2);
  font-size: 1.125rem;
}

.field {
  display: grid;
  gap: var(--space-1);               /* label → control: 4px */
}

.field--inline {
  grid-template-columns: auto 1fr;
  align-items: center;
  gap: var(--space-2);
}

.field label { font-weight: 600; }

.field input:not([type="checkbox"]) {
  padding: var(--space-2) var(--space-3);
  border: 1px solid;
  border-radius: 6px;
  font: inherit;
}

.hint { margin: 0; font-size: 0.875rem; opacity: 0.75; }

/* Common Region, spent once: the danger zone is bound by enclosure and set apart by distance */
.group--danger {
  padding: var(--space-6);
  border: 1px solid;
  border-radius: 8px;
  gap: var(--space-4);
}

.group--danger h2 { color: #b3261e; }
```

## Pitfalls

- **Borders doing proximity's job.** A card or rule around every group is noise; the eye has
  to parse the container before the content. Fix the gaps first; enclose only what needs it.
- **An inverted ratio.** If the gap between fields is as large as the gap between groups, the
  page reads as one flat list. The outer gap must be visibly, measurably larger.
- **Grouping by the data model.** Fields grouped by table or API order read as the system's
  structure, not the user's task.
- **Visual order ≠ DOM order.** Reordering with CSS grid `order` or absolute positioning breaks
  tab order and screen-reader reading order.
- **Labels beside controls without a shared column.** Ragged label widths make the eye jump;
  align label and control columns, or put labels above and left-align everything.
- **Hints and errors floating mid-gap.** They belong to a field: attach them directly under
  the control, aligned to its edge, tied with `aria-describedby`.
- **A danger zone that looks like every other group.** If it carries a warning, it earns
  enclosure and distance; if it does not, it is not a danger zone.

## Verify

- [ ] **Squint test:** blur the screen (or view at 25% zoom) — it reads as 3 groups, not 20
      equal fields.
- [ ] **Grayscale:** the groups are still distinguishable with colour removed.
- [ ] **Measured ratio:** between-group gap ≥ 2 × between-field gap; between-field gap ≥ 2 ×
      label-to-control gap.
- [ ] **Tab order:** pressing `Tab` visits fields in visual order, group by group.
- [ ] **320 px / 200% zoom:** no horizontal scroll; each label stays attached to its control.
- [ ] **Screen reader:** headings announce the group names in order; `fieldset`/`legend` only
      where a real group exists.
- [ ] **Similarity:** the destructive button is the only element in its style on the page.
- [ ] **Deliberate breaks are named:** if a group is enclosed or set apart, the reason is in
      the summary (e.g. "danger zone separated by proximity and enclosure").

## Sources

- [Wikipedia: Gestalt Psychology](../../sources/practitioner/wikipedia-gestalt.md)
- [WCAG 2.2: Info and Relationships (1.3.1)](../../sources/standards/wcag-1-3-1.md)
