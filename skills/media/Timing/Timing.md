---
type: component
domain: media
---

# Timing

## Principles (4)

- [Timestamp in Microseconds](Principles/Timestamp in Microseconds.md)
- [Duration Is Display Time](Principles/Duration Is Display Time.md)
- [Timestamps Present Frames](Principles/Timestamps Present Frames.md)

- [Sampling Rate](Principles/Sampling Rate.md)

## Knowledge


### Standards

- [MDN: VideoFrame](Knowledge/Standards/mdn-videoframe.md)
- [MDN: WebCodecs API](Knowledge/Standards/mdn-webcodecs.md)

- [Wikipedia: Nyquist–Shannon Sampling Theorem](Knowledge/Practitioner/wikipedia-nyquist-shannon.md)

## Where this bends

Variable-frame-rate sources bend fixed-duration assumptions; the per-frame timestamps carry the truth and the average frame rate is a statistic, not a schedule.

→ [MDN: VideoFrame](Knowledge/Standards/mdn-videoframe.md)

