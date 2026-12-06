# Motion Principles

## Timing

Timing is the message. The same elements at different speeds read as different brands.

| Duration | Use |
|---|---|
| 80–120ms | Micro-feedback, hover, tap response |
| 150–250ms | Element entering or leaving |
| 300–500ms | Panel or scene transition |
| 600–900ms | Deliberate reveal, product settling |
| 1,000ms+ | Only for emphasis, and only once |

Rules:

- Fast in, slower out. Arrival should feel decisive; departure can be graceful.
- The most important element moves first, or moves alone.
- Nothing should move at the same speed as everything else; uniform speed reads as a slideshow.
- A hold is a beat. Do not fill it.

## Easing

| Curve | Feels | Use |
|---|---|---|
| Ease-out | Arriving, settling | Elements entering |
| Ease-in | Leaving, accelerating away | Elements exiting |
| Ease-in-out | Considered, mechanical | Camera moves, transitions |
| Spring / overshoot | Playful, physical | Product UI, consumer brands |
| Linear | Mechanical, endless | Progress bars, tickers, backgrounds only |

Linear motion for anything that represents a physical object is the most common tell of amateur work.

## Hierarchy in motion

| Rule | Reason |
|---|---|
| One thing moves at a time, or one group moves together | Competing motion has no focal point |
| Background moves slowest, foreground fastest | Parallax reads as depth |
| Text arrives after the object it describes | The eye needs the referent first |
| The CTA settles last, and then stops | A moving CTA is a missed tap |

## Kinetic typography

| Technique | Legible when | Fails when |
|---|---|---|
| Word-by-word reveal | Reading pace matches speech | Words arrive faster than reading |
| Masked slide | One line at a time, generous spacing | Multiple lines sliding simultaneously |
| Scale emphasis | One word, one moment | Every word scales |
| Type on path | Short phrases, simple curves | Long sentences on tight curves |
| Scramble / decode | Decorative, brief | Used for the actual message |

Minimum hold for a headline: 1.5 seconds, plus 0.2 seconds per additional word. A three-word headline
needs about 2 seconds of stillness.

## Transitions

| Transition | Means | Overuse |
|---|---|---|
| Cut | A new idea | None — cuts are the default |
| Match cut | Continuity of shape or motion | Forced matches look clever, not clear |
| Wipe / mask | A change of state | Becomes decoration |
| Zoom | Emphasis or immersion | Nauseating at speed |
| Glitch | Error, disruption | Dates the work within a year |

The best transition is usually a cut. Effects should be used when they carry meaning.

## Product animation

| Goal | Approach |
|---|---|
| Show a workflow | Screen recording, sped up, with cursor emphasis |
| Show a mechanism | Exploded view or schematic, not a literal screenshot |
| Show speed | Real time, then a cut to result — never a fake progress bar |
| Show data | Animate the change, not the numbers spinning |

A simulated interface must match the real product. An animated UI that does not exist is a claim, and a
deceptive one.

## Accessibility

- No more than three flashes per second; below five is still uncomfortable for some viewers.
- Avoid large-area strobing and rapid high-contrast alternation.
- Provide captions for spoken content, and on-screen text for meaning carried by sound.
- Respect reduced-motion preferences in any interactive placement.

See `standards/accessibility.md`.

## Review questions

1. Cover the sound. Does the message survive?
2. Watch at 2× speed. Does the sequence still read, or does it collapse?
3. Pause on any frame. Is it a frame worth pausing on?
4. Remove the transition. Is anything lost? If not, remove it permanently.
