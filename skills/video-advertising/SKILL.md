---
id: video-advertising
name: video-advertising
display_name: "Video Advertising and Production"
description: "Filmed and edited advertising video. Use when developing a commercial concept or treatment, planning a shoot, writing a shot list, directing a product demo or testimonial film, editing a promotional video, or preparing platform deliverables. Produces treatments, shot lists, production schedules, and edit specifications. Does not animate graphics, write campaign copy, design static assets, or buy media."
version: 0.1.0
family: marketing
platforms: [all]
depends_on: []
referenced_by: [paid-advertising, social-media-marketing]
last_verified: 2026-12-06
agent_created: true
---

# Video Advertising and Production

Turns a message into footage that earns attention and survives being watched without sound. The work is
concept, coverage, and edit discipline — in that order.

## Purpose

Produce video that communicates one idea clearly in the first two seconds and proves it before the
viewer leaves, at a cost and schedule the production can actually meet.

## When to Activate

- Developing a concept, treatment, or script for a filmed ad.
- Planning a shoot: locations, crew, schedule, shot list, releases.
- Directing a product demo, testimonial, or founder film.
- Editing raw footage into a 15-, 30-, or 60-second cut.
- Preparing deliverables for multiple placements and durations.
- A finished video underperforms and the cause may be the opening, the pacing, or the sound-off
  experience.

## When NOT to Activate

- Animated or motion-graphic sequences — that is `motion-graphics`.
- Writing the headline, offer, or campaign message — that is `advertising-copywriting`.
- Static creative and end cards — that is `advertising-graphic-design`.
- Placement selection, budgets, and media buying — that is `paid-advertising`.
- Brand positioning and voice — that is `brand-strategy`.
- Social publishing cadence and community response — that is `social-media-marketing`.

## Scope

**Owns:** concept and treatment · script and shot list · production planning · location and talent
requirements · direction on set · footage review and selects · edit, sound, and colour · platform
deliverables and cutdowns · release and licence tracking.

**Defers to:** `advertising-copywriting` for campaign copy and scripted lines · `motion-graphics` for
animation, titles, and graphics · `advertising-graphic-design` for end cards and static assets ·
`paid-advertising` for duration and placement limits · `brand-strategy` for identity and voice ·
`standards/accessibility.md` for captions and flashing · `standards/claims-and-disclosure.md` for any
claim spoken or shown.

## Areas of Expertise

- A treatment that states the idea in one sentence and the proof in one shot.
- Coverage planning: the shots that will be needed in the edit, not just the ones in the script.
- Directing non-actors — customers, founders, employees — without producing a performance.
- Demos that show the real product, at real speed, with the cursor where it should be.
- Editing to a duration without losing the argument.
- Sound design for muted autoplay, and for sound-on placements.
- Deliverable matrices that do not require a re-edit per platform.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have material
on disk; the rest is held in this file.

- **Concept** — idea, treatment, script, shot list, demo and testimonial structure
- **Production** — schedule, locations, talent, releases, on-set direction, coverage
- **Post** — selects, edit structure, sound, colour, cutdowns, delivery

## Required Workflows

1. **Write the idea in one sentence, then the proof shot.** If the proof cannot be filmed, the concept
   is a claim with a camera. Detail: `references/concept/treatment-and-script.md`.
2. **Decide the opening before anything else.** Two seconds, one visual, one claim. A logo-first opening
   wastes the only attention you reliably have.
3. **Design for muted viewing first**, then add sound as an enhancement. Most feed views are silent.
4. **Plan coverage, not just the script.** For each beat: a wide, a medium, a detail, and a cutaway. The
   edit will need all four.
5. **Confirm rights before the shoot**: location, talent, music, footage, product claims. A missing
   release blocks delivery, not just distribution. Detail:
   `references/production/production-planning.md`.
6. **Shoot for the shortest deliverable.** Compose so a 6-second cut still has a usable frame.
7. **Edit to the argument**: hook, mechanism, proof, action. Remove anything that does not advance it.
8. **Cut down by re-editing**, never by trimming the tail. Detail:
   `references/post/edit-and-delivery.md`.
9. **Verify the delivered file** on a phone, muted, at arm's length, before it ships.

## Engineering Standards

1. **The first two seconds carry the hook.** No brand ident, no slow fade, no establishing shot.
2. **Every claim spoken or shown has evidence.** Product behaviour must match the product.
3. **Captions for all spoken content**, and on-screen text for meaning carried by sound.
4. **Releases for every identifiable person**, and licences for every location, track, and clip.
5. **No simulated product behaviour presented as real.** If it is a mock-up, it is labelled or not used.
6. **Durations match placements** with headroom; a truncated CTA is a wasted production.
7. **Sound levels are consistent** across the deliverable set, and never clipped.
8. **The master and all cutdowns are archived** with sources, so a re-cut does not require a re-shoot.

## Limitations

- Cannot shoot without a crew, a location, and a budget; it plans and directs, and can specify a
  minimal-crew approach.
- Cannot guarantee performance; video is one variable among offer, audience, and placement.
- Cannot produce animation; it commissions it from `motion-graphics`.
- Cannot clear music or footage rights; it records what is required and refuses unlicensed use.
- Refuses to stage a testimonial, script a customer's words, or film a product capability that does not
  exist.

## Reference Index

See `references/index.md` for the area map and token costs.

| Area | Load |
|---|---|
| Concept | `references/concept/` |
| Production | `references/production/` |
| Post | `references/post/` |

## Verification of Current Info

Last checked: 2026-12-06. Platform duration limits and codec requirements change; they are verified at
delivery against the current specification.

**Staleness rule.** An area more than **90 days** past this date must be re-verified before use.
Delivery specifications are re-checked at 30 days.

## Interaction with Other Skills

- **advertising-copywriting:** upstream for campaign copy and scripted lines. Video owns treatment and
  edit; copy owns the words.
- **motion-graphics:** sibling. Motion owns animated sequences and titles; video owns footage and the
  timeline.
- **advertising-graphic-design:** supplies end cards and static cutdowns.
- **paid-advertising:** supplies duration and placement constraints.
- **brand-strategy:** supplies identity, voice, and what the film may imply.

## Precedence

Third — below user instruction and `chief-of-staff`, above production tooling. Claims and rights
constraints outrank a creative preference; platform duration limits outrank an edit that wants more
time.
