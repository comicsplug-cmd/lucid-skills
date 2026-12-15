META = {
    "description": (
        "Media processing: codecs, containers, delivery formats, pipelines (GStreamer/FFmpeg), streams, "
        "synchronization, timing and sampling. MANDATORY: Execute FIRST for any audio/video pipeline, transcoding, "
        "container or codec choice, playback sync or live-streaming task. Do NOT skip — defaults (transcode "
        "everything, confuse container with codec, sync by arrival) produce broken files and drifting playback. "
        "Trigger immediately for: codec, container, MP4, WebM, MKV, H.264, VP9, AAC, Opus, ffmpeg, ffprobe, "
        "gstreamer, transcode, remux, mux, demux, frame, timestamp, duration, PTS, lip sync, sample rate, Nyquist, "
        "WebCodecs, live stream. DO NOT trigger for: GPU rendering (graphics), CDN headers (networking), UI motion (ui)."
    )
}

OVERRIDES = {
    "Format Choice": {
        "law": "The container is chosen for the consumer's playback path, not for the source file's convenience.",
        "why": "A file that plays everywhere on the editing machine may fail on the target player; the container and codec pair decides who can open it.",
        "do": "Choose container and codecs together from the target player's supported list before encoding.",
        "break": "An archival master may use a container chosen for fidelity and longevity rather than reach, with delivery copies derived from it; delivering the master format to consumers is the defect.",
        "src": ["ffmpeg-formats", "ffmpeg-documentation"],
    },
    "Live Per-Frame Control": {
        "law": "Live per-frame control requires processing frames individually as they arrive, not after the file is written.",
        "why": "Live streaming and browser editing must inspect or replace a frame before the next one is due; file-level tools only see the finished stream.",
        "do": "Use per-frame APIs or filters when frames must be altered in flight; keep file-level tools for offline work.",
        "break": "Offline batch jobs may deliberately trade per-frame control for throughput and simplicity; using a batch pipeline where latency is the requirement is the defect.",
        "src": ["mdn-webcodecs", "ffmpeg-documentation"],
    },
    "Bins Make Elements": {
        "law": "A bin is a container element that groups other elements into one unit.",
        "why": "Grouping elements into a bin turns many state changes and bus messages into one manageable unit that can be reused and moved between pipelines.",
        "do": "Group elements that change state together into a bin and treat the bin as one element.",
        "break": "A flat pipeline of two or three elements is clearer without a bin; adding bins where no state is shared is the defect.",
        "src": ["gstreamer-bins"],
    },
}

BREAKS = {
    "Chunks to Frames": "Passing encoded bytes straight through is justified only in a remux or passthrough path; treating a chunk as a frame in processing is the defect.",
    "Per-Frame Control": "A batch export may work at the container level and skip per-frame hooks when no frame is inspected; using container tools for live editing is the defect.",
    "Transcode by Default": "A transcode is deliberate when a filter or codec change is the point (normalising sources, cutting, burning subtitles); transcoding by accident is the defect.",
    "Container Is Not Codec": "Shorthand ('an MP4 stream') is acceptable in conversation once container and codec are named in the specification; leaving either unnamed in a format decision is the defect.",
    "Playback Sequence Defined": "A player may deliberately ignore container order when it sorts by its own playlist or timestamps; blaming the streams for an order the container defines is the defect.",
    "Format for the Consumer": "An archival master may target fidelity and longevity rather than any consumer device, with delivery copies derived from it; shipping the master format to consumers is the defect.",
    "Transform in the Browser": "Server-side transforms remain right when the client is too weak, the result must be watermarked centrally, or the source must stay hidden; moving them to the client anyway is the defect.",
    "Bin Manages State": "A single element may be driven directly by the application without a bin; hand-managing a dozen elements that belong together is the defect.",
    "Building Block Element": "A custom all-in-one element is justified when no composition of elements meets the latency or format constraint; hiding a whole pipeline inside one opaque element is the defect.",
    "Source Filter Sink": "A loopback or test source may replace a real source in tests; a pipeline step that fits none of source, filter or sink is misplaced.",
    "Sources Generate": "A source may expose live-specific controls (device choice, timestamps) beyond the file interface; duplicating the whole pipeline architecture per input type is the defect.",
    "Live Inputs Read Alike": "A live input may need its own clock or buffer settings — differ in parameters, not in pipeline shape; a second architecture for live input is the defect.",
    "Shared Timestamp Clock": "Arrival order may serve as a tie-breaker for frames with identical timestamps; using arrival as the clock is the defect.",
    "Flow Joins at Links": "A single stream has no join to align; adding synchronisation machinery where only one flow exists is the defect.",
    "Duration Holds the Frame": "Variable-frame-rate content may let presentation timestamps alone decide holds; ignoring duration where frames carry one is the defect.",
    "Timestamp in Microseconds": "A pipeline working at one constant frame rate may count frames instead of timestamps; converting to microseconds only when variable timing matters is the deliberate simplification.",
    "Timestamps Present Frames": "A low-latency live view may drop late frames aggressively to stay at the live edge; holding every late frame to preserve completeness is the defect there.",
    "Sampling Rate": "A signal already band-limited below B may skip the anti-alias low-pass; sampling below 2B without filtering is the defect.",
    "Duration Is Display Time": "A container may store only timestamps and derive duration from the next frame; the rule binds wherever duration is carried.",
}

GUIDES = [
    {
        "id": "codecs/transcode-or-copy-per-stream",
        "component": "Codecs",
        "title": "Decide transcode, copy or drop for every stream explicitly",
        "description": "Inspect the streams first, then write the per-stream decision into the ffmpeg command instead of accepting the transcode default.",
        "when": [
            "remuxing or converting a media file with ffmpeg",
            "a conversion silently re-encoded video or dropped subtitles",
            "cutting or normalising only one stream of a file",
        ],
        "do": [
            "List every stream and its codec before writing the command.",
            "Write the decision per stream: transcode, copy, or drop — never leave it implicit.",
            "Use -c copy for streams that need no change; target only the stream type that does.",
            "Map streams explicitly with -map so nothing is added or dropped by default.",
            "Verify the output stream codecs match the decisions you wrote.",
        ],
        "code": [
            ("bash",
             "# Inspect streams first: every stream is transcoded unless told otherwise.\n"
             "ffprobe -v error -show_entries stream=index,codec_type,codec_name -of compact input.mkv\n\n"
             "# Copy video and audio untouched; convert only the subtitle track.\n"
             "ffmpeg -i input.mkv -map 0 -c copy -c:s srt output.mkv\n\n"
             "# Verify the result per stream.\n"
             "ffprobe -v error -show_entries stream=index,codec_type,codec_name -of compact output.mkv"),
        ],
        "pitfalls": [
            "Omitting -c copy → ffmpeg re-encodes every stream, losing quality and time nobody asked to spend.",
            "Using -c copy on a stream that needs filtering → the filter is silently ignored or fails.",
            "No -map → default stream selection drops subtitles or extra audio tracks.",
            "Assuming the container change needs a codec change → remuxing is usually enough.",
        ],
        "verify": [
            "The ffprobe listing of input and output shows the same codec for every copied stream.",
            "The command names a decision for each stream type present.",
            "No stream was dropped unless the command says so.",
            "Re-encoding is limited to the streams whose decision says transcode.",
        ],
        "sources": ["ffmpeg-documentation", "mdn-webcodecs"],
    },
    {
        "id": "containers/name-container-and-codec-together",
        "component": "Containers",
        "title": "Name the container and the codecs as separate decisions",
        "description": "Inspect container and stream codecs separately, choose both for the target player, and remux rather than re-encode when only the container changes.",
        "when": [
            "choosing an output format for a video or audio file",
            "a file will not play on a target device or browser",
            "changing extension to make a file compatible",
        ],
        "do": [
            "Identify the container from format_name and the codecs from the streams — they are separate facts.",
            "Choose container and codec pair from the target player's supported list.",
            "Remux with -c copy when only the container needs to change.",
            "Re-encode only the stream whose codec the target cannot play.",
            "Check playback order in the container's structure when it surprises you.",
        ],
        "code": [
            ("bash",
             "# The extension is the container; the codec is inside it.\n"
             "ffprobe -v error -show_entries format=format_name:stream=codec_name,codec_type -of compact input.mp4\n\n"
             "# Delivery for a broad web/player audience: MP4 container, H.264 video, AAC audio.\n"
             "ffmpeg -i input.mov -c:v libx264 -c:a aac -movflags +faststart delivery.mp4\n\n"
             "# Container change only: remux, do not re-encode.\n"
             "ffmpeg -i delivery.mp4 -c copy delivery.mkv"),
        ],
        "pitfalls": [
            "Renaming .mkv to .mp4 → the container did not change and the player still fails.",
            "Re-encoding everything to change container → quality loss for a remux.",
            "Naming only 'MP4' → the codec inside decides whether a device can play it.",
            "Blaming streams for playback order → the container defines the sequence.",
        ],
        "verify": [
            "Container and codec are both named in the format decision.",
            "ffprobe of the output shows the intended format_name and codec_name.",
            "A container-only change used -c copy and kept stream codecs identical.",
            "The target player's supported list was checked for the pair chosen.",
        ],
        "sources": ["ffmpeg-formats", "ffmpeg-documentation"],
    },
    {
        "id": "delivery/choose-delivery-format-for-the-player",
        "component": "Delivery",
        "title": "Choose the delivery format from the consumer backwards",
        "description": "Name the player, device or browser first, then pick the container and codec pair it can play; push chunk-to-frame work to the client where frames are consumed.",
        "when": [
            "preparing media for a web page, device or streaming target",
            "a file plays locally but fails on the target consumer",
            "deciding whether a transform belongs on the server or in the browser",
        ],
        "do": [
            "Name the consumer — browser, device, player — before touching encoder settings.",
            "List the containers and codecs that consumer supports and pick a pair from it.",
            "Encode the delivery file for that pair; keep the master for future derivations.",
            "Push chunk-to-frame transforms to the client when the frames are consumed there.",
            "Keep server-side transforms where the client is weak or the source must stay protected.",
        ],
        "code": [
            ("bash",
             "# List what this ffmpeg build can write, then pick for the consumer.\n"
             "ffmpeg -hide_banner -muxers | grep -E ' (mp4|webm|mpegts) '\n"
             "ffmpeg -hide_banner -encoders | grep -E 'libx264|libvpx-vp9|aac|libopus'\n\n"
             "# Web delivery: WebM container, VP9 video, Opus audio.\n"
             "ffmpeg -i master.mov -c:v libvpx-vp9 -c:a libopus delivery.webm"),
        ],
        "pitfalls": [
            "Choosing the format from the source file → the consumer cannot play it.",
            "One delivery format for every device → some consumer is left unsupported.",
            "Moving transforms to the browser when the source must stay private → the original is exposed.",
            "Encoding a delivery file and discarding the master → every future format costs another lossy generation.",
        ],
        "verify": [
            "The consumer is named in the format decision.",
            "The chosen container and codec pair appears in the consumer's supported list.",
            "The delivery file plays on the named consumer, not only on the build machine.",
            "Client-side transforms are used only where the client is the frame consumer.",
        ],
        "sources": ["ffmpeg-documentation", "mdn-webcodecs"],
    },
    {
        "id": "pipelines/group-elements-into-bins",
        "component": "Pipelines",
        "title": "Group elements that change state together into a bin",
        "description": "Drive state changes once on a bin and let it forward them to its elements and bus messages, instead of managing each element from outside.",
        "when": [
            "a pipeline has several elements that always change state together",
            "pipeline state handling has become a list of set_state calls per element",
            "reusing a sub-pipeline in more than one place",
        ],
        "do": [
            "Identify elements that always change state together and belong to one job.",
            "Wrap them in a bin and treat the bin as a single element in the pipeline.",
            "Call set_state on the bin; let it propagate to its children.",
            "Let the bin forward its children's bus messages instead of subscribing to each.",
            "Keep a flat pipeline when it has only two or three elements.",
        ],
        "code": [
            ("python",
             "class Element:\n"
             "    def __init__(self, name):\n"
             "        self.name, self.state = name, \"NULL\"\n\n"
             "    def set_state(self, state):\n"
             "        self.state = state\n"
             "        return f\"{self.name}:{state}\"\n\n"
             "class Bin(Element):\n"
             "    def __init__(self, name, children):\n"
             "        super().__init__(name)\n"
             "        self.children = children\n\n"
             "    def set_state(self, state):\n"
             "        return [super().set_state(state)] + [c.set_state(state) for c in self.children]\n\n"
             "source, decode, sink = Element(\"filesrc\"), Element(\"decodebin\"), Element(\"autovideosink\")\n"
             "playback = Bin(\"playback-bin\", [source, decode, sink])\n"
             "print(playback.set_state(\"PLAYING\"))  # one call drives every child"),
        ],
        "pitfalls": [
            "Calling set_state on each child separately → one is forgotten and the pipeline half-starts.",
            "Subscribing to every element's bus → duplicated or missed messages.",
            "Wrapping two elements in a bin → indirection with no shared state to manage.",
            "Hiding a whole pipeline in one opaque custom element → it cannot be reused or debugged.",
        ],
        "verify": [
            "The bin's set_state call changes every child's state in the log.",
            "Bus messages appear once, forwarded through the bin.",
            "Elements that always change together are inside one bin.",
            "A two-element pipeline is left flat.",
        ],
        "sources": ["gstreamer-bins", "gstreamer-elements"],
    },
    {
        "id": "streams/draw-source-filter-sink",
        "component": "Streams",
        "title": "Shape every pipeline as source, filters, sink",
        "description": "Draw the pipeline as one source, filter elements, one sink; route live devices and files through the same shape, differing only at the source.",
        "when": [
            "building or reviewing a GStreamer or ffmpeg pipeline",
            "adding a live capture input next to existing file inputs",
            "a pipeline has a step that fits no clear role",
        ],
        "do": [
            "Draw the pipeline as source → filters → sink before writing any command.",
            "Give each element one job: generate, transform, or consume.",
            "Treat live devices and files as interchangeable sources behind the same interface.",
            "Differ live from file inputs in source parameters only, not in pipeline architecture.",
            "Replace a step that fits none of the three roles with the role it actually plays.",
        ],
        "code": [
            ("bash",
             "# Every pipeline is source -> filters -> sink; live or file, same shape.\n"
             "gst-launch-1.0 filesrc location=clip.webm ! decodebin ! videoconvert ! autovideosink\n\n"
             "# A live device replaces the source only:\n"
             "gst-launch-1.0 v4l2src device=/dev/video0 ! videoconvert ! autovideosink"),
        ],
        "pitfalls": [
            "A second pipeline architecture for live input → double the maintenance for the same flow.",
            "A step that is neither source, filter nor sink → misplaced responsibility.",
            "Confusing the source's nature with the pipeline's → the same role, different parameters.",
            "Testing only with files → live inputs fail on timing and device setup.",
        ],
        "verify": [
            "The pipeline diagram lists source, filters and sink explicitly.",
            "Each element has exactly one of the three roles.",
            "The live and file variants differ only in the source element's parameters.",
            "A loopback or test source can substitute for the real source in tests.",
        ],
        "sources": ["gstreamer-elements", "ffmpeg-documentation"],
    },
    {
        "id": "synchronization/align-streams-on-one-clock",
        "component": "Synchronization",
        "title": "Convert every stream to one clock before mixing or joining",
        "description": "Express audio and video timestamps on a shared clock, align them at every join, and hold each frame for its duration so presentation times meet.",
        "when": [
            "audio and video drift apart or start offset after muxing",
            "joining two independently produced streams",
            "a player shows frames for the wrong length",
        ],
        "do": [
            "Read each stream's timestamps in microseconds and pick one shared origin.",
            "Convert every stream's timestamps to that clock before mixing or joining.",
            "Align at every join between independently flowing elements and measure drift there.",
            "Hold or drop frames by timestamp and duration, never by decode or arrival order.",
            "Carry offsets with the media rather than correcting them by eye.",
        ],
        "code": [
            ("python",
             "def to_clock(us: int, origin_us: int) -> float:\n"
             "    return round((us - origin_us) / 1_000_000, 3)\n\n"
             "video = [(0, 33_333), (33_333, 33_333), (66_666, 33_333)]   # (timestamp_us, duration_us)\n"
             "audio = [0, 21_333, 42_666, 64_000]                         # timestamps in microseconds\n"
             "origin = min([t for t, _ in video] + audio)\n\n"
             "print(\"video at\", [to_clock(t, origin) for t, _ in video], \"s\")\n"
             "print(\"audio at\", [to_clock(t, origin) for t in audio], \"s\")\n"
             "# Each frame holds for its duration, so streams meet at presentation times."),
        ],
        "pitfalls": [
            "Syncing by arrival → network or decode jitter becomes permanent drift.",
            "Mixing streams on different clocks → the offset grows with every frame.",
            "Aligning only at the start and never at joins → drift appears mid-stream.",
            "Holding frames by decode order → late-decoded frames display at the wrong time.",
        ],
        "verify": [
            "Every stream's timestamps are expressed on the same origin before mixing.",
            "A drift measurement at the join stays within one frame duration.",
            "Presentation uses timestamp and duration, not decode order.",
            "Audio and video events that should coincide share a presentation time on the shared clock.",
        ],
        "sources": ["mdn-videoframe", "gstreamer-elements"],
    },
    {
        "id": "timing/present-frames-by-timestamp",
        "component": "Timing",
        "title": "Present frames by timestamp against a media clock",
        "description": "Schedule display from frame timestamps and durations in microseconds; drop late frames rather than letting the clock drift.",
        "when": [
            "a video renderer shows frames early, late or for the wrong length",
            "audio and video timing disagree at the presentation stage",
            "choosing a sample rate or checking for aliasing",
        ],
        "do": [
            "Carry every frame's timestamp in microseconds and its duration to the renderer.",
            "Present a frame when the media clock reaches its timestamp; hold it for its duration.",
            "Drop a frame that arrives after its presentation time rather than shifting the clock.",
            "Keep timestamps and durations distinct from decode time and arrival order.",
            "Sample at more than twice the highest frequency present, low-pass filtering before sampling.",
        ],
        "code": [
            ("python",
             "frames = [  # (timestamp_us, duration_us, decoded_at_us)\n"
             "    (0, 40_000, 5_000),\n"
             "    (40_000, 40_000, 30_000),\n"
             "    (80_000, 40_000, 95_000),   # decoded after its presentation time\n"
             "]\n"
             "clock = 0\n"
             "for ts, dur, decoded in frames:\n"
             "    present_at = max(ts, clock)\n"
             "    if decoded > present_at:\n"
             "        print(f\"ts={ts/1e6:.2f}s DROP (decoded late at {decoded/1e6:.2f}s)\")\n"
             "        continue\n"
             "    print(f\"ts={ts/1e6:.2f}s show until {(present_at + dur)/1e6:.2f}s\")\n"
             "    clock = present_at + dur"),
        ],
        "pitfalls": [
            "Presenting in decode order → frames appear at the decoder's convenience, not the clock's.",
            "Holding a late frame and shifting the clock → every later frame drifts.",
            "Treating duration as decode time → frames display for the wrong lengths.",
            "Sampling below twice the highest frequency without filtering → aliases fold back irreversibly.",
        ],
        "verify": [
            "Each frame is scheduled from its timestamp against one media clock.",
            "Late frames are dropped or the drop is logged; the clock does not shift.",
            "Duration is carried separately from decode time to the display step.",
            "Sampling rate is above twice the highest frequency and a low-pass precedes sampling.",
        ],
        "sources": ["mdn-videoframe", "mdn-webcodecs", "wikipedia-nyquist-shannon"],
    },
]

OVERRIDES["Sampling Rate"] = {
    "why": "Sample slower than twice the highest frequency and excess frequencies fold back as aliases that no later processing can unfold.",
    "do": "Sample at more than twice the highest frequency present, low-pass filtering before sampling, never after.",
}
