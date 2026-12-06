---
id: motion-graphics
name: motion-graphics
display_name: "Motion Graphics and Animation"
description: "Animated visual communication for advertising. Use when designing an animated ad, kinetic typography, logo animation, product animation, or a 2D/3D motion sequence, planning a storyboard or animatic, choosing motion timing and easing, or specifying render and export settings. Produces storyboards, motion specifications, and delivery specs. Does not shoot live action, write the campaign copy, or buy media."
version: 0.1.0
family: marketing
platforms: [all]
depends_on: []
referenced_by: [paid-advertising, social-media-marketing, advertising-graphic-design]
last_verified: 2026-12-06
agent_created: true
---

# Motion Graphics and Animation

Uses movement to direct attention and explain a mechanism in the few seconds an ad gets. The discipline
is timing, hierarchy, and restraint — not the number of effects.

## Purpose

Design animation that carries the message: what the viewer looks at first, what changes, and when it
stops. A sequence without a story is a screensaver.

## When to Activate

- Designing an animated ad, bumper, or social loop.
- Animating a logo, a wordmark, or a product UI.
- Explaining a mechanism through motion: how data flows, how a process runs.
- Planning a storyboard or animatic before production.
- Specifying timing, easing, and transition behaviour.
- Preparing a render for a platform's duration and format limits.

## When NOT to Activate

- Live-action filming, casting, and on-set direction — that is `video-advertising`.
- Static layout and composition — that is `advertising-graphic-design`.
- Writing the script or the on-screen copy — that is `advertising-copywriting`.
- Interface micro-interactions in a product — that is `ui-design`.
- Brand positioning and identity rules — that is `brand-strategy`.
- Placement selection, duration limits, and spend — that is `paid-advertising`.

## Scope

**Owns:** motion concept and treatment · storyboard and animatic · timing and easing · kinetic
typography · logo and product animation · 2D/3D motion design · compositing and visual effects ·
motion style frames · render settings and export adaptation · loop and cutdown design.

**Defers to:** `advertising-copywriting` for script and on-screen words · `advertising-graphic-design`
for static style frames and layout · `video-advertising` for filmed footage and edit · `brand-strategy`
for identity constraints · `paid-advertising` for duration and format limits ·
`standards/accessibility.md` for flashing, contrast, and caption requirements.

## Areas of Expertise

- Reducing a message to a sequence of three to five beats.
- Timing that reads at 6 seconds and still works at 30.
- Easing that feels physical rather than mechanical.
- Kinetic type that stays legible while moving.
- Loops that hide the seam.
- Cutdowns that keep the idea when half the time is removed.
- Export settings that survive platform recompression.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have material
on disk; the rest is held in this file.

- **Story** — beats, storyboard, animatic, style frames, loop structure
- **Motion** — timing, easing, hierarchy, typography in motion, transitions
- **Delivery** — render, codecs, duration cutdowns, captions, platform adaptation

## Required Workflows

1. **Fix the beat count before the visuals.** Three to five beats for 15 seconds; one beat per two to
   four seconds. More beats than that is a slideshow. Detail:
   `references/story/storyboard-and-animatic.md`.
2. **Write the storyboard as frames plus intent.** What is on screen, what moves, what the viewer should
   understand, and how long it holds.
3. **Build an animatic before production.** Timing with stills exposes a sequence that does not work,
   before it costs render time.
4. **Design the first two seconds as the hook.** Motion plus one claim. If the first frame is a logo,
   the ad starts at second three.
5. **Apply motion principles deliberately**: anticipation, follow-through, and overlapping action make
   movement legible; constant linear motion makes it mechanical. Detail:
   `references/motion/motion-principles.md`.
6. **Hold the message still long enough to read.** Text that moves while being read is unread.
7. **Design the loop or the end card before the middle.** How it resolves decides whether it is
   remembered.
8. **Cut down, do not compress.** A 15-second version is a different edit, not a faster one. Detail:
   `references/delivery/render-and-export.md`.
9. **Export to spec, then watch the delivered file**, not the project preview.

## Engineering Standards

1. **One idea per sequence.** A second idea in a 15-second ad is a distraction.
2. **Legible type at speed.** Minimum on-screen time for a headline: 1.5 seconds, and longer if it is
   the only carrier of the message.
3. **No flashing above three times per second.** Seizure risk and platform rejection. See
   `standards/accessibility.md`.
4. **Captions or on-screen text for any spoken content**, and for meaning carried by sound.
5. **Duration matches the placement.** A 32-second cut for a 30-second slot will be truncated mid-word.
6. **Deliver the master plus the cutdowns**, with matching names and a version note.
7. **Sound is designed, not added.** If the ad must work muted, the visual carries the message; if it
   relies on sound, say so.
8. **No unlicensed music, footage, or font.** Licence terms are recorded in the delivery package.

## Limitations

- Cannot film; it composes with supplied or generated footage.
- Cannot guarantee platform encoding quality; it exports to spec and verifies the delivered file.
- Cannot judge performance; motion is one variable among offer, audience, and placement.
- Cannot produce photoreal 3D character animation at production quality without a specialist pipeline;
  it specifies and directs, or simplifies the concept.
- Refuses to animate a claim that has no evidence, or to use motion to obscure a material condition.

## Reference Index

See `references/index.md` for the area map and token costs.

| Area | Load |
|---|---|
| Story | `references/story/` |
| Motion | `references/motion/` |
| Delivery | `references/delivery/` |

## Verification of Current Info

Last checked: 2026-12-06. Codec support, duration limits, and platform recompression behaviour change;
they are checked at delivery time against the platform's current specification.

**Staleness rule.** An area more than **90 days** past this date must be re-verified before use.
Delivery specifications are re-checked at 30 days.

## Interaction with Other Skills

- **advertising-graphic-design:** upstream for style frames, layout, and type.
- **advertising-copywriting:** upstream for the script and on-screen lines.
- **video-advertising:** sibling. Motion supplies animation and graphics; video supplies footage and
  edit. The seam is who owns the timeline.
- **paid-advertising:** supplies duration and format constraints.
- **social-media-marketing:** supplies platform-native expectations and posting cadence.

## Precedence

Third — below user instruction and `chief-of-staff`, above production tooling. Brand constraints and
accessibility outrank a motion preference; platform duration limits outrank an edit that wants ten more
seconds.
