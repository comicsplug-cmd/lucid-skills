---
type: principle
priority: consult
---

# Default

**The average media pipeline rewrites every stream on every pass and synchronizes by arrival order.**

The first media pipeline that comes to mind rewrites every stream on every pass, treats the container as the codec, and lines audio and video up by the order they happen to arrive. Name that default in one line before building. Then name its well-known opposite — stream-copy everything, touch nothing, ship the source bitrates and hope — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any converter, and it fails the same way. Move instead to a third answer from a fact of this case: which streams must change, which must not, and what clock they answer to. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where copying a stream untouched is correct it passes silently. A pipeline whose every stream decision and timestamp is deliberate is the goal; a pipeline that rewrites by reflex is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different converter? Is this transcoding everything again? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Codecs](Codecs/Codecs.md) | Every stream re-encoded on every pass | Transcode by decision; copy by exception
| [Containers](Containers/Containers.md) | Container and codec named as one thing | Container holds streams; codec compresses them
| [Streams](Streams/Streams.md) | Inputs assumed files, mappings implicit | Sources, filters and sinks linked explicitly
| [Timing](Timing/Timing.md) | Arrival order mistaken for presentation time | Timestamps and durations in microseconds
| [Pipelines](Pipelines/Pipelines.md) | One monolithic processing graph | Elements as building blocks; bins as logical units
| [Synchronization](Synchronization/Synchronization.md) | Audio and video lined up by arrival | Streams aligned on a shared timestamp clock
| [Delivery](Delivery/Delivery.md) | Output format chosen by habit | Format chosen for the consumer at the end

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Media](SKILL.md).
