# Cutdowns and Ratios

## A cutdown is a re-edit

Trimming the tail removes the CTA. Speeding up the master makes every beat unreadable. Both are common
and both fail.

| From | To | Keep | Cut |
|---|---|---|---|
| 30s | 15s | Hook, one mechanism, proof, CTA | Second proof, build, transitions |
| 15s | 6s | Hook, one visual, CTA card | Mechanism detail |
| 30s | 10s | Hook, proof, CTA | Everything explanatory |
| Any | 9:16 | The message and the product | The composition, recomposed |

## Ratio conversion

| From → to | Method | Never |
|---|---|---|
| 16:9 → 9:16 | Recompose: stack message over product | Letterbox |
| 9:16 → 1:1 | Centre crop with the subject protected | Squash |
| 1:1 → 4:5 | Add vertical space, do not scale | Stretch |
| Any → 300×250 | Separate design, one message | Scale down |

Protect the subject during production: compose so a centre crop still contains the proof.

## Timing budget for a cutdown

| Element | 30s | 15s | 6s |
|---|---|---|---|
| Hook | 0–3 | 0–2 | 0–2 |
| Mechanism | 3–12 | 2–8 | — |
| Proof | 12–22 | 8–12 | 2–4 |
| CTA | 22–30 | 12–15 | 4–6 |

If the CTA has less than 1.5 seconds, it will not be read.

## What usually has to be rebuilt

| Element | Why |
|---|---|
| Opening frame | The 30s hook is too slow for 6s |
| On-screen text | Fewer words, larger type |
| Transitions | Time removed means transitions removed |
| Music edit | The track's structure no longer matches |
| End card | Needs to carry the whole message in 6s |

Budget one to two hours per cutdown. A cutdown that takes ten minutes is a trim.

## Deliverable matrix

| Deliverable | Ratio | Duration | Captions |
|---|---|---|---|
| Master | 16:9 | 30s | sidecar |
| Social portrait | 9:16 | 15s, 30s | burned |
| Feed square | 1:1 | 15s | burned |
| Bumper | 16:9 | 6s | burned |
| Story loop | 9:16 | 10s | burned |

## Naming

```
[campaign]_[market]_[theme]_[ratio]_[duration]_v[n].mp4
launch_uk_proof_1080x1920_15s_v3.mp4
```

Every file carries ratio and duration. A folder of files named `final` is a re-edit waiting to happen.

## QA per deliverable

- [ ] Duration within platform limit, 0.2s headroom
- [ ] First frame is the intended hook
- [ ] CTA holds ≥ 1s (≥ 1.5s for text)
- [ ] Text inside safe area
- [ ] Captions present and legible at mobile size
- [ ] Subject intact after crop
- [ ] Audio consistent across the set
- [ ] Naming matches the convention
