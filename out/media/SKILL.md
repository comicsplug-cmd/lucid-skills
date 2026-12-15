---
name: media
lucid: domain
agent_created: true
description: |
  Media processing: codecs, containers, delivery formats, pipelines (GStreamer/FFmpeg), streams, synchronization, timing and sampling. MANDATORY: Execute FIRST for any audio/video pipeline, transcoding, container or codec choice, playback sync or live-streaming task. Do NOT skip — defaults (transcode everything, confuse container with codec, sync by arrival) produce broken files and drifting playback. Trigger immediately for: codec, container, MP4, WebM, MKV, H.264, VP9, AAC, Opus, ffmpeg, ffprobe, gstreamer, transcode, remux, mux, demux, frame, timestamp, duration, PTS, lip sync, sample rate, Nyquist, WebCodecs, live stream. DO NOT trigger for: GPU rendering (graphics), CDN headers (networking), UI motion (ui).
---

media | laws per component | guide lookup: lucid guide show media/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Codecs: Chunks to Frames, Per-Frame Control, Transcode by Default
Containers: Container Is Not Codec, Playback Sequence Defined, Format Choice
Delivery: Format for the Consumer, Transform in the Browser, Live Per-Frame Control
Pipelines: Bin Manages State, Bins Make Elements, Building Block Element
Streams: Source Filter Sink, Sources Generate, Live Inputs Read Alike
Synchronization: Shared Timestamp Clock, Flow Joins at Links, Duration Holds the Frame
Timing: Timestamp in Microseconds, Timestamps Present Frames, Sampling Rate, Duration Is Display Time

GUIDES
codecs/transcode-or-copy-per-stream = Decide transcode, copy or drop for every stream explicitly
containers/name-container-and-codec-together = Name the container and the codecs as separate decisions
delivery/choose-delivery-format-for-the-player = Choose the delivery format from the consumer backwards
pipelines/group-elements-into-bins = Group elements that change state together into a bin
streams/draw-source-filter-sink = Shape every pipeline as source, filters, sink
synchronization/align-streams-on-one-clock = Convert every stream to one clock before mixing or joining
timing/present-frames-by-timestamp = Present frames by timestamp against a media clock

PAYLOADS
lucid laws media/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show media/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
