---
name: ui
description: |
  Visual design of interfaces: what a screen communicates before it is read. Load before choosing
  layout, type, colour, spacing, or component states, and before answering from memory.
  Trigger for: visual hierarchy, typography, type scale, colour palette, contrast, spacing, grid,
  layout, component states, design tokens, design system, dark mode, focus ring.
  Not for: user flows and research, accessibility conformance audit, front-end rendering strategy.
---

# UI

## 01 Purpose

An interface fails in three ways: the user cannot tell what is actionable, what belongs together,
and what just happened. This discipline exists to make those three legible without instruction.

The cost is attention. A user who has to think about the interface spends that attention on the
task instead — and where the action is irreversible, hesitation is either a lost action or a
miscast one.

## 02 Principles

**Perception is comparative.** No value is seen alone; a colour, size, or gap is judged against its
neighbours. → Spacing and type are scales of ratios, not absolute values picked one at a time. A
16px gap beside a 15px gap reads as a mistake, not as subtlety.

**A name is an interface.** Anything named after its material leaks that material into every
consumer. → Tokens named for their job (`surface`, `danger`), not their appearance (`blue-500`).
The same principle names columns and functions.

**Contrast is a relation, not a property.** A foreground has no contrast until it has a background.
→ Every ink token declares its surface, and the pair is checked at build time rather than eyeballed.

**Lightness encodes elevation.** Depth is read as lightness before it is read as shadow. → Dark mode
raises surfaces by lightening them. Inversion destroys the depth cue and the screen reads as a
photo negative.

**A channel that can fail needs redundancy.** Hue fails for about one man in twelve, on monochrome
and forced-colours displays, and in sunlight. → Meaning carried by colour is paired with a second
channel: text, icon, shape, or position.

**Attention is a budget.** Every emphasised element raises the cost of every other. → Hierarchy is
built by removing weight from the majority, not by adding it to the minority. Three weights, two
sizes, and a reason for each exception.

**The interface is the state machine made visible.** What the user sees is a projection of what the
system knows. → Every state the system can occupy has a rendering, including empty, loading,
degraded, and failed. A state with no design ships as a blank screen.

**Motion explains change.** → Duration is proportional to distance and to the size of the change.
Anything past ~200ms is explaining a spatial relationship or it is decoration. Reduced-motion
carries the same information, not less of it.

**Space is the cheapest grouping device.** → Group with proximity first, then borders, then colour,
then containers. Each box added is a cost paid on every screen that inherits it.

**Legibility beats expression at the constraint.** → At 320px or at 200% text, the expressive choice
loses. Test at the constraint, not at the width the design was drawn at.

**An invariant nothing checks is a comment.** A stylesheet that claims AA contrast in its header and
is never measured is asserting a fact about itself. → Contrast, type floor, and spacing scale are
lint rules in CI or they are wishes. The claim and the check are different artifacts, and only one
of them survives the next commit.

## 03 Judgement

Proximity beats similarity for **grouping**; similarity beats proximity for **category**. Two things
serving one action sit close; two things of one kind look alike even when far apart. When both must
hold, group with space and distinguish with weight — never with hue alone, because hue is already
carrying meaning.

Consistency loses to local legibility at the constraint. A consistent component that is unreadable
at 320px is not consistent; it is broken everywhere it appears small.

Hierarchy loses to completeness when the action is irreversible. On a confirmation screen the
destructive choice must be unmistakable even when that flattens the visual order.

Redundancy beats minimalism when the channel is unreliable. A monochrome-safe design looks heavier
on a colour display and is correct on both.

Motion yields to latency. If the action is slow, the pending indicator is the feedback and the
transition is noise.

## 04 Adaptation

At 320px the ratio scale compresses to three steps. Eight cannot resolve at that width, so density
wins over range.

At 200% text, fixed heights fail first. Any container sized to its text becomes a container that
clips.

On a one-off public action, recognition beats recall: labels stay visible, and the icon-only
affordance is for repeat users.

In forced-colours mode the redundancy principle becomes absolute. Every distinction carried by
colour has to survive as a shape or a word.

For a brand-led palette, the brand colour is usually too saturated for large areas. It stays an
accent and the surface is derived from it.

## 05 Evaluation

Right when a first-time user names the primary action unprompted and can say what happens next.

Right when the screen holds at 320px and at 200% text with no horizontal scroll.

Right when every state — empty, loading, degraded, error, success — has a rendering someone has
seen on a device.

Wrong when two elements compete at the same weight, leaving the eye no entry point.

Wrong when a distinction exists only in hue, or a state exists only in the happy path.

Wrong when a component looks correct in the design file and clips at the constraint.

## Operating the corpus

This page is the discipline; the guides are the situation-level detail. `lucid symptoms "<what you
see>"` when the request arrives as a symptom, `lucid search "<technique>" --domain ui` when it
arrives as a technique, `lucid retrieve ui/<guide>#how-to` for one section rather than a whole file.

Version facts, dated 2026-12-08: Material 3 Expressive shipped with Android 16; Material Views 1.14
is the final stable MDC-Android release. The typographic and spacing advice here does not depend on
either.
