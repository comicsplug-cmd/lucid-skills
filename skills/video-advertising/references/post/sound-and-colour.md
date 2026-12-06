# Sound and Colour

## Sound is half the message and the first thing skipped

| Element | Job | Failure |
|---|---|---|
| Voiceover | Carries the argument | Recorded on a laptop mic, room echo |
| Music | Sets pace and mood | Fights the beat structure |
| Sound design | Marks cuts and actions | A whoosh on every transition |
| Room tone | Makes edits invisible | Missing, so cuts sound like dropouts |
| Silence | Emphasis before a claim | Never used |

## Levels

| Target | Value | Why |
|---|---|---|
| Integrated loudness | −14 LUFS (web) | Platform normalisation |
| True peak | ≤ −1 dBTP | Prevents clipping after encoding |
| Dialogue vs music | Music 12–18 dB under voice | Intelligibility |
| Noise floor | Below −50 dB | Room tone, not hiss |

Measure with a loudness meter on the exported file, not the timeline.

## Voiceover

| Rule | Reason |
|---|---|
| Recorded separately, treated room | Camera audio is a compromise |
| One take per sentence, then comp | Easier to fix a single line |
| Pace 140–160 wpm | Faster is unintelligible at 1.5× |
| Numbers spelled for the ear | "Four point seven million", not "4.7m" |
| Breath left in | Removing all breaths sounds synthetic |

## Sound design

| Moment | Sound | Restraint |
|---|---|---|
| Cut between scenes | Nothing, usually | Cuts do not need whooshes |
| Product action | A soft confirmation | Borrowed from the product, not invented |
| Emphasis | One accent, once | Twice is decoration |
| Transition to CTA | A change in music, or silence | Silence is stronger |

## Muted-first design

1. Watch with sound off. Does the argument survive?
2. If not, add on-screen text for the claim — not for the narration.
3. Add captions for speech.
4. Then mix the sound.

## Colour

| Step | Do | Check |
|---|---|---|
| Balance | Neutralise white balance across shots | Skin tones |
| Match | Match interview and b-roll | Same room should look the same |
| Grade | Apply the brand's look | Style frames |
| Product accuracy | Verify product colour against reality | A colour-shifted product is a misrepresentation |
| Deliver | sRGB / Rec.709 for web | Not CMYK |

## Skin tones and product colour

The two things a grade must not distort:

- **Skin** — an off-tone face reads as amateur or unwell.
- **Product** — a recoloured product is a claim about what the buyer receives.

Check both on a calibrated display, and again on a phone.

## Delivery specs

| Deliverable | Loudness | Colour |
|---|---|---|
| Web / social | −14 LUFS, −1 dBTP | Rec.709 |
| Broadcast | Per territory spec | Per territory spec |
| Cinema | Per festival spec | DCI-P3 |

## QA

- [ ] Loudness measured on the export, not the timeline
- [ ] No clipping on peaks
- [ ] Dialogue intelligible on a phone speaker
- [ ] Music ducked under voice
- [ ] Captions timed to the mix
- [ ] Skin tones consistent across shots
- [ ] Product colour matches reality
- [ ] Muted version still communicates
