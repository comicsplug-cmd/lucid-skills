META = {
    "description": (
        "Networking: TCP connections, DNS, HTTP, latency, proxies and CDNs, load balancing, diagnosing network faults. "
        "MANDATORY: Execute FIRST for any network request that is slow, failing, or being designed — before changing "
        "servers, retrying, or guessing at the cause. Do NOT skip — network faults present at the wrong layer; the "
        "defaults (blame the payload, add capacity, skip DNS) chase phantoms. Trigger immediately for: TCP, handshake, "
        "TLS, DNS, resolver, authoritative, HTTP, HTTP/2, latency, round trip, RTT, retransmission, timeout, proxy, "
        "CDN, cache header, load balancer, connection pool, keep-alive, curl, dig, packet loss. DO NOT trigger for: "
        "REST API design (backend), TLS certificate policy (security), browser rendering (web)."
    )
}

OVERRIDES = {
    "Robustness Principle": {
        "law": "Be conservative in what you send, liberal in what you accept.",
        "why": "Interoperation survives imperfect peers when senders emit only well-formed messages and receivers tolerate what peers actually send.",
        "do": "Emit strictly conforming messages; parse leniently and ignore unknown fields on receipt.",
        "break": "Lenient acceptance is how ambiguity becomes a security hole: strict parsing is justified for security-sensitive or safety-critical input when tolerance would admit malformed or hostile data. Lenient parsing everywhere is the defect.",
        "src": ["wikipedia-robustness-principle"],
    },
}

BREAKS = {
    "Connection First": "A stateless UDP exchange or a raw packet test legitimately skips connection setup; TCP debugging that assumes no handshake is the defect.",
    "Handshake Costs Latency": "A one-shot diagnostic request may pay a fresh handshake because isolation is worth the round trips; production paths that handshake per request are the defect.",
    "HTTP Over Secure Transport": "Plain HTTP may be deliberate inside a trusted loopback or service-mesh segment; treating an internet-facing hop as plain is the defect.",
    "Names to Addresses": "When the client already holds a literal IP (service discovery, pinned endpoint), skip DNS and connect directly; assuming a name failure without testing resolution is the defect.",
    "Distributed Database": "A hosts-file override or local resolver may deliberately bypass the distributed database for one machine; shipping that as the fleet configuration is the defect.",
    "Authoritative Per Domain": "A local override may intentionally diverge from the authoritative zone for testing or a failover drill; silently diverging from authority in production is the defect.",
    "Isolate by Phase": "During an active incident a simultaneous fix in several phases may be justified to restore service, provided each change is logged for later isolation; changing phases blindly is the defect.",
    "Read the Boundaries": "On an encrypted hop, boundaries cannot be read without terminating TLS; decide where to terminate deliberately rather than guessing at the middle.",
    "Retransmission Talks First": "A latency spike may be a capacity symptom when CPU or queue depth is saturated and loss counters are flat; blaming capacity while loss counters rise is the defect.",
    "Client Initiates": "Server-push protocols (WebSocket, SSE) send data the client did not ask for per message, but the session still begins with a client request; reading push as a server-initiated connection is the defect.",
    "Messages Not Streams": "Streaming responses (chunked transfer, SSE) are one long message body delivered incrementally; debugging chunk boundaries as separate messages is the defect.",
    "Multiplexed Streams": "HTTP/1.1 with several connections may be deliberately kept to avoid multiplexing head-of-line blocking; calling it obsolete without measuring the stall is the defect.",
    "RTT Is Primary": "When the workload is compute-bound and the user is far from any server, adding capacity can beat shaving milliseconds; ignoring RTT when it dominates the budget is the defect.",
    "Eliminate Round Trips": "A round trip that carries necessary information (auth challenge, confirmation) cannot be removed without weakening correctness; removing round trips by breaking the protocol is the defect.",
    "Reliability Lengthens Latency": "On a lossy link carrying real-time media, dropping a retransmit can be deliberate — late data is useless; disabling reliability where every byte matters is the defect.",
    "Distribute the Tasks": "A single-node deployment may be deliberate when the workload is small and simplicity is the feature; distributing it without a measured need is the defect.",
    "Avoid Uneven Overload": "Deliberate skew (consistent hashing for cache locality, sticky sessions) can beat even load; calling skew a defect without measuring the busiest node is the defect.",
    "Withstand Failure": "A single origin can be the design when a cold standby and a tested restore path cover the failure budget; running with neither is the defect.",
    "Intermediaries in the Path": "A direct origin-to-origin health probe may deliberately bypass intermediaries to test the origin alone; debugging only the endpoints and ignoring the middle is the defect.",
    "Distributed Cache": "Highly personalised or per-request content should skip the shared cache and go to the origin; caching it anyway is the defect.",
    "Origin Relieved": "Uncacheable, authenticated content belongs at the origin; trying to cache it at the edge is the defect.",
}

GUIDES = [
    {
        "id": "connections/reuse-connections-and-count-handshakes",
        "component": "Connections",
        "title": "Count handshakes in the latency budget and reuse connections",
        "description": "Measure the connection and TLS handshake cost once, then amortise it with a connection pool or keep-alive.",
        "when": [
            "a client makes many short requests to the same host",
            "first-byte latency is much larger than the response time suggests",
            "sizing a latency budget for an API call or page load",
        ],
        "do": [
            "Measure one request on a fresh connection and on a reused connection separately.",
            "Count TCP and TLS handshakes as round trips in the latency budget before the first byte.",
            "Reuse connections with keep-alive or a pool keyed by host and port.",
            "Verify the connection is established before blaming the payload when requests fail.",
            "Keep handshakes out of hot loops; a one-shot diagnostic call may still open a fresh one.",
        ],
        "code": [
            ("python",
             "import http.client\nimport time\n\n"
             "def timed(fn):\n"
             "    t0 = time.perf_counter()\n"
             "    out = fn()\n"
             "    return out, round((time.perf_counter() - t0) * 1000, 1)\n\n"
             "# New connection per request: DNS + TCP + TLS handshake paid every time.\n"
             "fresh = []\n"
             "for _ in range(3):\n"
             "    conn = http.client.HTTPSConnection(\"example.com\", timeout=10)\n"
             "    _, ms = timed(lambda: conn.request(\"GET\", \"/\"))\n"
             "    conn.getresponse().read()\n"
             "    conn.close()\n"
             "    fresh.append(ms)\n\n"
             "# One connection, three requests: the handshake is paid once.\n"
             "conn = http.client.HTTPSConnection(\"example.com\", timeout=10)\n"
             "reused = []\n"
             "for _ in range(3):\n"
             "    _, ms = timed(lambda: conn.request(\"GET\", \"/\"))\n"
             "    conn.getresponse().read()\n"
             "    reused.append(ms)\n"
             "conn.close()\n"
             "print(\"fresh connection per request (ms):\", fresh)\n"
             "print(\"reused connection (ms):\", reused)"),
        ],
        "pitfalls": [
            "A new client per request → every call pays TCP and TLS handshakes before any data moves.",
            "Debugging the payload before the connection is established → arguing with a phantom.",
            "Pooling without a host/port key → requests land on the wrong service or leak connections.",
            "Ignoring the TLS handshake in the budget → the first request costs two round trips more than the rest.",
        ],
        "verify": [
            "Timings for fresh versus reused connections are recorded and differ by the handshake cost.",
            "A connection pool or keep-alive setting is configured for repeated calls.",
            "The latency budget names both handshakes explicitly.",
            "Failed requests are checked at connection establishment before payload inspection.",
        ],
        "sources": ["wikipedia-tcp", "mdn-http-overview"],
    },
    {
        "id": "dns/debug-authoritative-answer",
        "component": "DNS",
        "title": "Compare the resolver's answer with the authoritative zone",
        "description": "Find the zone's authoritative servers, query one directly, and diff its answer against what clients actually receive.",
        "when": [
            "a hostname resolves to the wrong address or does not resolve",
            "a DNS change was made and clients still see the old value",
            "a name works on one network and fails on another",
        ],
        "do": [
            "Resolve the name the way the client does and record the answer and TTL.",
            "Find the authoritative name servers for the zone with an NS query.",
            "Query an authoritative server directly without recursion and compare the answer.",
            "If they differ, look for a cache or resolver repeating a stale answer and wait out or purge the TTL.",
            "Only after the authoritative answer is verified, debug the connection to the address.",
        ],
        "code": [
            ("bash",
             "# 1. What does the resolver hand the client?\n"
             "dig +short example.com A\n\n"
             "# 2. Which servers are authoritative for the zone?\n"
             "dig +short example.com NS\n\n"
             "# 3. Ask an authoritative server directly, without recursion.\n"
             "dig @a.iana-servers.net example.com A +norecurse\n\n"
             "# 4. Compare: resolver answer vs authoritative answer (value, TTL, presence)."),
        ],
        "pitfalls": [
            "Blaming 'the DNS' as a whole → the wrong answer lives in one zone or one cache, not everywhere.",
            "Editing the zone and testing only the local resolver → you measure your cache, not authority.",
            "Skipping the authoritative query → a stale cached answer looks like a broken zone.",
            "Changing records without lowering the TTL first → old answers outlive the fix by hours.",
        ],
        "verify": [
            "The resolver answer, the NS list and the direct authoritative answer are all recorded.",
            "The authoritative answer matches the intended record before any cache is touched.",
            "If answers differ, the stale cache location is named and the TTL noted.",
            "Connection debugging starts only after resolution is confirmed.",
        ],
        "sources": ["wikipedia-dns"],
    },
    {
        "id": "diagnosis/isolate-by-phase",
        "component": "Diagnosis",
        "title": "Time each network phase separately before changing anything",
        "description": "Split a request into resolve, connect, TLS handshake, request and first byte, and name the failing phase with numbers.",
        "when": [
            "a request is slow or fails and the layer is unknown",
            "an incident is being triaged under time pressure",
            "an HTTP client error gives no clue whether DNS, TCP or TLS failed",
        ],
        "do": [
            "Time resolve, connect, TLS handshake and first response byte as separate phases.",
            "Name the failing or slow phase with evidence before touching another phase.",
            "Capture the messages at each boundary the request crosses — client, proxy, origin.",
            "When latency spikes, read retransmission and loss counters before capacity numbers.",
            "Log any simultaneous multi-phase fix made during an incident for later isolation.",
        ],
        "code": [
            ("python",
             "import socket\n"
             "import ssl\n"
             "import time\n\n"
             "HOST, PORT = \"example.com\", 443\n\n"
             "def ms(t0):\n"
             "    return round((time.perf_counter() - t0) * 1000, 1)\n\n"
             "t = time.perf_counter()\n"
             "infos = socket.getaddrinfo(HOST, PORT, type=socket.SOCK_STREAM)\n"
             "print(f\"resolve   {ms(t):>7} ms  -> {infos[0][4][0]}\")\n\n"
             "t = time.perf_counter()\n"
             "sock = socket.create_connection((HOST, PORT), timeout=10)\n"
             "print(f\"connect   {ms(t):>7} ms\")\n\n"
             "t = time.perf_counter()\n"
             "tls = ssl.create_default_context().wrap_socket(sock, server_hostname=HOST)\n"
             "print(f\"tls       {ms(t):>7} ms  {tls.version()}\")\n\n"
             "t = time.perf_counter()\n"
             "tls.sendall(b\"GET / HTTP/1.1\\r\\nHost: example.com\\r\\nConnection: close\\r\\n\\r\\n\")\n"
             "first = tls.recv(1024)\n"
             "print(f\"response  {ms(t):>7} ms  status {first.split(b' ')[1].decode()}\")\n"
             "tls.close()"),
        ],
        "pitfalls": [
            "Changing the payload before checking the connection → fixing the wrong phase.",
            "Reading only the client side → intermediaries rewrite messages on the way through.",
            "Calling a latency spike capacity pressure while loss counters climb → retransmission is talking first.",
            "Changing several phases at once → the cause is never isolated and may recur.",
        ],
        "verify": [
            "A per-phase timing table exists (resolve, connect, TLS, first byte) for the failing request.",
            "The report names one phase as the bottleneck or failure with its number.",
            "Boundary messages (client sent/received, origin received/sent) are captured where TLS allows.",
            "Loss/retransmission counters were checked before capacity was added.",
        ],
        "sources": ["wikipedia-tcp", "mdn-http-overview"],
    },
    {
        "id": "http/debug-at-message-boundaries",
        "component": "HTTP",
        "title": "Debug HTTP at message boundaries, not mid-stream",
        "description": "Print the request line, headers, status and body size of each message, and remember the client always initiates.",
        "when": [
            "an HTTP call returns an unexpected status or empty body",
            "a proxy or gateway sits between client and origin",
            "a streaming response is being misread as separate messages",
        ],
        "do": [
            "Trace the exchange from the request the client sent outward — the client initiates.",
            "Print the request line and headers sent, then the status and response headers received.",
            "Measure the body against its Content-Length or transfer encoding before parsing it.",
            "Expect many streams on one HTTP/2 connection; inspect stream-level errors beside connection-level ones.",
            "Send strictly conforming requests and tolerate unknown response fields.",
        ],
        "code": [
            ("python",
             "import http.client\n\n"
             "conn = http.client.HTTPConnection(\"example.com\", timeout=10)\n"
             "conn.request(\"GET\", \"/\", headers={\"User-Agent\": \"lucid-demo/1.0\"})\n"
             "resp = conn.getresponse()\n"
             "print(\"status:\", resp.status, resp.reason)\n"
             "for name, value in resp.getheaders():\n"
             "    print(f\"{name}: {value}\")\n"
             "body = resp.read()\n"
             "print(\"body bytes:\", len(body), \"| content-length header:\", resp.getheader(\"Content-Length\"))\n"
             "conn.close()"),
        ],
        "pitfalls": [
            "Debugging from the server side for a request that never arrived → the client initiates.",
            "Reading a chunked stream as separate messages → one body arrived in pieces.",
            "Ignoring intermediaries that terminate and rewrite the message → the middle is where behaviour changes.",
            "Treating an HTTP/2 stream reset as a connection failure → inspect both levels.",
        ],
        "verify": [
            "The exact request line and headers sent are logged.",
            "The status, response headers and body byte count are recorded together.",
            "The body length matches Content-Length or the chunked terminator.",
            "Each intermediary on the path was checked for a rewritten status or header.",
        ],
        "sources": ["mdn-http-overview", "wikipedia-http2", "wikipedia-robustness-principle"],
    },
    {
        "id": "latency/count-round-trips",
        "component": "Latency",
        "title": "Count round trips before optimising anything else",
        "description": "Break latency into DNS, connect, TLS and first byte, count the required round trips, and remove the ones carrying no information.",
        "when": [
            "a page or API call feels slow at a distance from the server",
            "deciding between more servers and fewer round trips",
            "first byte is slow but server processing time is small",
        ],
        "do": [
            "Measure round-trip time to the host before optimising anything built on top of it.",
            "Break the request into DNS, connect, TLS and first-byte timings with curl.",
            "Count the required round trips in the exchange; remove those carrying no information.",
            "Reuse connections and put a cache or CDN close to users to cut RTT.",
            "When latency spikes, check loss and retransmission before adding capacity.",
        ],
        "code": [
            ("bash",
             "curl -sS -o /dev/null -w 'dns=%{time_namelookup}s connect=%{time_connect}s tls=%{time_appconnect}s first_byte=%{time_starttransfer}s total=%{time_total}s\\n' https://example.com/\n\n"
             "# Reuse the same connection for a second transfer and compare.\n"
             "curl -sS -o /dev/null -o /dev/null -w 'transfer %{num_connects} connects, total=%{time_total}s\\n' https://example.com/ https://example.com/"),
        ],
        "pitfalls": [
            "Adding servers when distance is the cost → no server upgrade repeals RTT.",
            "Counting only server processing time → handshakes and round trips are paid before it starts.",
            "Chatty protocols with one fact per round trip → each fact pays full latency.",
            "Calling latency spikes capacity pressure while loss counters rise → retransmission is the symptom.",
        ],
        "verify": [
            "DNS, connect, TLS and first-byte timings are recorded for the slow request.",
            "A round-trip count for the exchange exists and lists what each trip carries.",
            "Connection reuse or a nearby cache is in place for repeat traffic.",
            "Loss and retransmission counters were checked when the spike appeared.",
        ],
        "sources": ["cloudflare-rtt", "wikipedia-tcp"],
    },
    {
        "id": "load-balancing/watch-the-busiest-node",
        "component": "Load Balancing",
        "title": "Watch the busiest node, not the average, when balancing load",
        "description": "Distribute work so no node dominates response time, and compare round-robin with least-loaded using the peak, not the mean.",
        "when": [
            "response time degrades while average CPU or load looks fine",
            "designing or reviewing a load-balancing policy",
            "one backend is hot while others sit idle",
        ],
        "do": [
            "Measure load per node and report the busiest node beside the average.",
            "Distribute tasks across the resource set so no single node sets every user's wait.",
            "Prefer a policy that reacts to queue depth (least-loaded) over blind rotation when request cost varies.",
            "Justify deliberate skew (sticky sessions, consistent hashing) by measuring the peak, not the mean.",
            "Distribute so any single node failure degrades service instead of ending it.",
        ],
        "code": [
            ("python",
             "import random\n\n"
             "def serve(n_requests: int, nodes: int, policy: str, seed: int = 4) -> tuple[float, float]:\n"
             "    rng = random.Random(seed)\n"
             "    load = [0] * nodes\n"
             "    for i in range(n_requests):\n"
             "        if policy == \"round-robin\":\n"
             "            k = i % nodes\n"
             "        else:  # least-loaded\n"
             "            k = min(range(nodes), key=lambda j: load[j])\n"
             "        load[k] += 1 + rng.randint(0, 2)   # request cost varies a little\n"
             "    return sum(load) / nodes, max(load)\n\n"
             "for policy in (\"round-robin\", \"least-loaded\"):\n"
             "    avg, peak = serve(400, 4, policy)\n"
             "    print(f\"{policy:13} avg={avg:6.1f} busiest={peak:4}  # response time follows the busiest node\")"),
        ],
        "pitfalls": [
            "Tuning the average → the busiest node sets every user's response time.",
            "Round-robin with wildly varying request cost → one node falls behind without anyone noticing.",
            "Skew without a measured reason → a defect dressed as cache locality.",
            "A single node with no failure path → one outage ends the service.",
        ],
        "verify": [
            "The report shows the busiest node's load beside the average.",
            "The balancing policy reacts to queue depth or is justified against one that does.",
            "Deliberate skew is backed by a measured peak-latency win.",
            "Killing one node degrades service instead of stopping it.",
        ],
        "sources": ["wikipedia-load-balancing", "cloudflare-cdn"],
    },
    {
        "id": "proxies-and-cdns/map-intermediaries-with-cache-headers",
        "component": "Proxies and CDNs",
        "title": "Map every intermediary on the path and read its cache headers",
        "description": "Inspect Via, Age and edge cache headers to see which hop served the response and whether the origin was contacted.",
        "when": [
            "a response differs from what the origin serves",
            "deciding what should be cached at the edge and for how long",
            "debugging a request that crosses a CDN or reverse proxy",
        ],
        "do": [
            "Map every intermediary between client and origin before debugging either end.",
            "Read the response headers that reveal the serving hop: Via, Age, cache status.",
            "Repeat the request and compare cache status: a hit means the origin was not contacted.",
            "Cache repeatable assets close to users and keep per-request or private content at the origin.",
            "Check the TTL and purge path before blaming the origin for a stale response.",
        ],
        "code": [
            ("bash",
             "curl -sSI https://example.com/ | grep -iE '^(HTTP/|server:|age:|cache-control:|cf-cache-status:|x-cache:|via:|vary:)'\n\n"
             "# Repeat the same request and compare the cache status line:\n"
             "#   HIT / AGE present -> an edge served it without contacting the origin\n"
             "#   MISS / BYPASS     -> the origin was contacted for this response"),
        ],
        "pitfalls": [
            "Debugging only client and origin → the middle rewrites and caches in between.",
            "Caching per-user or authenticated content at the edge → one user's data served to another.",
            "Changing the origin while the edge serves a stale cached copy → you measure the cache.",
            "Ignoring Vary → compressed or localised variants get crossed at the cache.",
        ],
        "verify": [
            "Every intermediary on the path is listed with the headers that identified it.",
            "Two consecutive requests show the cache status changing from MISS to HIT.",
            "Private or per-request content carries a directive that keeps it out of shared caches.",
            "The edge TTL and purge path are stated before any origin change.",
        ],
        "sources": ["cloudflare-cdn", "wikipedia-http2"],
    },
]
