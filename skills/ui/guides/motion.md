---
id: motion
component: motion
domain: ui
summary: Animate to explain a change of state, keep it under 300ms, and let the system setting turn it down.
load_when: Adding transitions or a loading animation — "the interface feels janky" or "the modal appears from nowhere".
bends_when: the motion is the feedback — a progress or state change with no animation is invisible, and the 300ms rule removes the only signal
sources: [material, joshwcomeau]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Motion is a claim about cause, not a decoration on top.** A panel that enters from the edge it came from tells the eye where the layout changed; a card that fades in on scroll has no cause to point at. → Animate the state change and the direction it travelled, not the element's presence.

**Duration is a budget the reader pays on every occurrence.** A 600ms transition felt once is charming; the same transition on a control opened twenty times a day is 600ms of waiting each time. → Keep durations in a few short steps and pick by how often the motion repeats.

**Easing is the physical story of the movement.** Something arriving decelerates into place, something leaving accelerates away, and a move between two resting places does both — the wrong curve makes the same path read as a different event. → Match ease-out to entering, ease-in to leaving, ease-in-out to a move.

**What animates decides whether the frame is free.** Width, height, top and left force layout on every frame, while transform and opacity stay on the compositor. → Animate only properties the compositor can handle so the explanation does not cost frames.

**Reduced motion removes travel, not information.** For a vestibular-sensitive user the movement is the hazard, but the state change still needs to be signalled. → Replace travel with a fade or an instant change and keep the communication.

## What good looks like

Motion answers where something came from and where it went. Durations sit in a small set of values, easing matches the direction of travel, and `prefers-reduced-motion` removes anything that moves more than a little.

## How to

1. Animate state change, not decoration. A panel that slides from the edge it belongs to explains the layout; a card that fades in on scroll explains nothing.
2. Keep durations short and few: 100–150ms for a control responding, 200–300ms for an element entering, 300–400ms for a full-screen transition. Anything over 400ms is felt as waiting.
3. Match easing to the physical story: `ease-out` for something entering (fast start, gentle stop), `ease-in` for leaving, `ease-in-out` for a move between two resting places.
4. Animate transform and opacity. Animating width, height, top or left triggers layout on every frame; `transform` and `opacity` stay on the compositor.
5. Choreograph with a small stagger (20–40ms) when several elements enter together — the eye reads the sequence as one movement rather than a flash.
6. Honour `prefers-reduced-motion: reduce` by replacing movement with a fade or an instant change. It is a vestibular-safety setting, not a preference.
7. Use `will-change` sparingly and remove it after the animation; a permanent hint costs memory on every element that carries it.

## Worked example

```css
.sheet { transition: transform 240ms cubic-bezier(.2,.8,.2,1); }
.sheet[hidden] { transform: translateY(100%); }

@media (prefers-reduced-motion: reduce) {
  .sheet { transition: opacity 120ms linear; }
}
```

The reduced version still communicates the change, without the travel.

## Variations

- **Shared-element transitions** (a thumbnail expanding into a detail view) carry the most meaning per millisecond, and need a stable identity between the two states.
- **Loading indicators** under 300ms are better left invisible — a spinner that flashes is worse than no spinner.
- **Interruptible motion**: an animation the user can reverse mid-flight needs to start from the current value, not from the beginning.
- **Spring physics** suits direct manipulation (drag, dismiss) where a fixed duration feels wrong; keep the stiffness consistent across the product.

## Where this bends

Assumes the motion is decoration. Where it is the feedback — a progress state, a change the eye would otherwise
miss — the 300ms rule removes the only signal there was. `joshwcomeau`

## Signals you got it wrong

- Every element fades in on scroll, so the page feels slow to read.
- A 600ms modal transition on a form the user opens twenty times a day.
- Animating `height: auto` and watching the text reflow on every frame.
- `prefers-reduced-motion` unimplemented, and a parallax hero.
- A different duration and easing on every component, because each was tuned separately.
