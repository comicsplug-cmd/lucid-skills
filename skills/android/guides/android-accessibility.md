---
id: android-accessibility
component: accessibility
domain: android
summary: Give every control a name, a role and a focus stop, then walk the screen with TalkBack yourself.
load_when: Making an Android screen usable with a screen reader — "TalkBack reads the whole card as one blob" or "the icon button is announced as 'button'".
bends_when: the content is a custom canvas — TalkBack sees one node, and the whole semantics tree has to be built by hand
sources: [android-accessibility, proandroiddev]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A screen reader reads the tree, not the pixels.** TalkBack has access to semantics nodes and their
properties; a drawn pixel with no node does not exist to it. → Give every meaningful control a node
with a name and a role, and leave decorative content out of the tree.

**One idea earns one focus stop.** A screen reader visits nodes in order, so five children of one card
become five announcements for a single thought. → Merge the card and write one sentence carrying what
the eye takes in at a glance.

**Focus order is a reading order, not a layout order.** TalkBack walks composition order while a
floating action button may be painted last and read first; `traversalIndex` is how you say otherwise.
→ Declare the order wherever composition and visual order diverge, then walk the screen with TalkBack.

**Text that scales is measured in sp, not dp.** The system font setting changes sp and leaves dp fixed,
so dp text silently ignores the user's largest setting. → Size text in sp and check every screen at
200% for clipping.

**A change nobody announces did not happen.** A screen reader reads the current focus unless an error
or live region is declared, so a field that merely turns red is invisible. → Mark errors and announce
dynamic content where the user already is.

## What good looks like

Every control is reachable by TalkBack, announces a name and a role, and arrives in the order the screen reads. Text scales to 200% without clipping. A person using the screen reader can finish the task without sighted help.

## How to

1. Set `contentDescription` on anything that carries meaning without text, and `null` on decorative images so TalkBack skips them instead of reading the file name.
2. Merge a card into one focus stop with `Modifier.semantics(mergeDescendants = true)`. Five separately focusable children inside one card is five announcements for one idea.
3. Fix order with `traversalIndex` where the visual order differs from the composition order — a floating action button is the usual case.
4. Keep touch targets at 48dp, and never below 44dp even when the icon is 24dp.
5. Announce changes with `liveRegion` and mark errors with `error()` so the message is read when it appears rather than only when the field is focused.
6. Use `sp` for text, never `dp`; then check every screen at 200% font scale for clipping and truncation.
7. Walk each screen with TalkBack on a real device. Automated checks catch missing descriptions and nothing about meaning.

## Worked example

```kotlin
Row(
  modifier = Modifier.semantics(mergeDescendants = true) {
    contentDescription = "Invoice 4471, overdue, 120 euros"
  }
) { /* title, amount, badge */ }
```

One stop, one sentence, the same information the sighted user reads at a glance.

## Variations

- **Custom gestures** (swipe to delete) need a custom accessibility action, or the feature is unreachable without touch.
- **Headings** (`heading()`) let TalkBack users jump between sections on a long screen.
- **Compose tests** can assert the semantics tree, which catches a missing description before a device pass.
- **Switch Access and voice control** need the same names; a `contentDescription` that says "tap here" fails both.

## Where this bends

Assumes the content is a tree of nodes. On a custom canvas TalkBack sees one node, and the whole semantics tree has to be built by hand. `android-accessibility`

## Signals you got it wrong

- `contentDescription = "image"`, or the drawable's resource name.
- An icon-only button announced as "button" with no name.
- A clickable `Row` whose five children each take focus.
- Text sized in `dp`, so the system font setting does nothing.
- No one on the team has ever turned TalkBack on.
