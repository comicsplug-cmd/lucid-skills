---
name: media
lucid: domain
description: |
  Media engineering: codecs and containers, streams and transcoding, frame timing and timestamps, pipelines of sources filters and sinks, audio-video synchronization, and delivery formats. Use when building or debugging audio video processing, converters, players, or streaming. Not for: browser rendering (web), graphics (graphics), or audio content creation.
agent_created: true
---

# Media

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [Codecs](Codecs/Codecs.md) | 3 | 2 |
| [Containers](Containers/Containers.md) | 3 | 2 |
| [Streams](Streams/Streams.md) | 3 | 2 |
| [Timing](Timing/Timing.md) | 4 | 3 |
| [Pipelines](Pipelines/Pipelines.md) | 3 | 2 |
| [Synchronization](Synchronization/Synchronization.md) | 3 | 2 |
| [Delivery](Delivery/Delivery.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where the standard transcode-or-copy decision fits, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
