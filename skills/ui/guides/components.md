---
id: components
component: components
domain: ui
summary: Design the states, not the default; the default is the one screenshot nobody needs.
load_when: Building or reviewing a button, input, card, or any reusable element — "the button looks wrong".
bends_when: the component is composed by the consumer — the states you designed are the ones they inherit, and the ones you did not are the ones they invent
sources: [material, hig, atomic-design, smartpatterns]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A component is the set of its states, not its default screenshot.** The default is the one state a consumer rarely sees; hover, focus, loading, empty and overflow are where the interface lives. → Enumerate the states before drawing and design them together.

**Placeholder content hides the failures you are trying to prevent.** Lorem ipsum and a three-character label fit any layout, so the component ships untested against the real longest case. → Design with the longest plausible content and the missing data.

**A state that changes the layout is a state the reader feels.** A spinner replacing a label without locking the width moves the row every time a request starts. → Reserve the space in the default state.

**Focus is a state the component owns.** Removing the browser outline without replacing it leaves keyboard users with no indication of where they are. → Design a visible focus ring as one of the states.

**A consumer composes states you did not design.** Placing your component in a new context creates loading, empty and overflow cases belonging to neither of you. → Define the content rules alongside the state list so the composition has a contract.

## What good looks like

Every component has its states designed — default, hover, focus, active, disabled, loading, error,
empty — and its content rules written down: what happens with a 40-character label, no icon, or no
data.

## How to

1. **Enumerate the states before drawing.** A button has at least six. A text input has at least eight.
   Most interface bugs are an undesigned state rather than a wrong pixel.
2. **Design with real content.** The longest plausible label, the smallest number, the missing avatar.
   Placeholder text and lorem ipsum hide every layout failure you are trying to prevent.
3. **Define the empty and loading cases as part of the component.** A list with no items is a state,
   not an edge case; so is a list whose request has not returned.
4. **Keep the hit target at 44x44 minimum.** Visual size and touch size are different; a 24px icon
   needs padding to be tappable.
5. **Make focus visible and unmistakable.** Keyboard focus is a designed state, not a browser default
   to be removed. If you suppress the outline, replace it.
6. **Fix the anatomy once.** Padding, radius, border, and type role belong to the component, not to each
   usage. Per-instance overrides are how a design system becomes 40 near-identical buttons.

## Worked example

```
Button states
default   surface-muted, text on-surface
hover     surface-muted darkened one step
focus     2px ring, offset 2px, contrast >= 3:1
active    darkened two steps
disabled  on-surface at 38%, no pointer events
loading   spinner replaces label, width locked to avoid reflow
error     not applicable — a button does not own error state

Content rules
label        1-3 words; truncates with title attr beyond 24ch
icon         optional, leading, 20px, 8px gap
min height   44px
```

The loading rule is the one that gets missed: locking the width is what stops the row jumping when a
request starts.

## Variations

- **Native** — Material and HIG both publish state and sizing conventions per component. Diverging is
  allowed and reads as a different app.
- **Form inputs** — error, hint, and required are three separate slots. Collapsing them into one
  message produces the input that loses the hint when it shows the error.
- **Tables** — the states are sort, selected, and empty. Row hover on touch devices does not exist;
  do not design for it.
- **Compose and SwiftUI** — the platform component already has states. Override tokens, not behaviour,
  or you inherit a bug you cannot see.

## Where this bends

Assumes the consumer uses your states. A component composed into a new context inherits the states you
designed and invents the ones you did not — loading, empty, overflow. `atomic-design`

## Signals you got it wrong

- A component that has never been seen with long content.
- No focus state, or an outline removed with nothing in its place.
- The loading state changes the layout.
- Disabled used where read-only or hidden was meant.
