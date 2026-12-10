---
type: knowledge
kind: example
url: https://hasherezade.github.io/
---

# Worked example: an evidence log

```
Evidence log (one row per observation)

id   source                     hash / offset   tool     raw?
E1   libfoo.so, sha256:9f2c…    .text+0x1a40    objdump  yes
E2   E1 decoded -> "GET /v1"    -               manual   no  (decoded)
E3   traffic.pcap               sha256:77ab…    tcpdump  yes
```

The rule comes from this component's bend: a decoded or inferred artifact is
never recorded as the original source. E2 cites E1 as its parent and is marked
decoded, so a later reader can tell which row is evidence and which is
interpretation.

<https://hasherezade.github.io/>

Cited by [Evidence Capture](../../Evidence Capture.md).
