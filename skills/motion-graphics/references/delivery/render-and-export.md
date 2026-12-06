# Render and Export

## Master first

Render one high-quality master at the highest resolution and frame rate the placements need, then derive
deliverables. Rendering each placement separately from the project invites inconsistency.

| Master setting | Value |
|---|---|
| Resolution | 2160×3840 for 9:16, 2160×2160 for 1:1, 3840×2160 for 16:9 |
| Frame rate | 25 or 30 fps; match the footage if live action is involved |
| Codec | High-bitrate intermediate (ProRes, DNxHR) or lossless |
| Audio | 48 kHz, stereo, separate stems retained |

## Delivery

| Placement | Ratio | Duration | Typical codec |
|---|---|---|---|
| Feed video | 1:1 or 4:5 | 5–60s | H.264 MP4, high profile |
| Stories / Reels / Shorts | 9:16 | 5–60s | H.264 MP4, faststart |
| In-stream | 16:9 | 6s, 15s, 30s | H.264 MP4 |
| Display animation | Varies | ≤ 30s | HTML5 preferred; GIF only as fallback |

Verify the current limits at delivery. Codec, bitrate ceiling, and duration limits change, and a
rejected upload costs a launch date.

## Bitrate

| Resolution | Target bitrate |
|---|---|
| 1080×1080 | 8–12 Mbps |
| 1080×1920 | 10–16 Mbps |
| 1920×1080 | 12–20 Mbps |

Too low produces banding in gradients and mush in type. Too high is recompressed by the platform anyway,
usually worse than a clean mid-bitrate file.

## Cutdowns

A cutdown is a re-edit, not a speed-up.

| From | To | What to cut |
|---|---|---|
| 30s | 15s | Remove the second proof and the build; keep hook, mechanism, CTA |
| 15s | 6s | Keep the hook and one visual; CTA as a card |
| 15s | 9:16 version | Recompose; do not letterbox |

Never deliver a truncated master by trimming the end. The CTA is usually the part that gets cut.

## Captions and text

| Requirement | Detail |
|---|---|
| Burned-in captions | When the platform does not render a caption track reliably |
| Sidecar captions | SRT or VTT, when supported |
| Safe area for text | Inside the placement's safe zone, not at the frame edge |
| Reading speed | ≤ 17 characters per second, two lines maximum |
| Contrast | Caption background or outline, never text directly on busy footage |

## QA on the delivered file

- [ ] Watched the exported file, not the project preview
- [ ] Duration within the placement limit, with 0.2s headroom
- [ ] First frame is the intended hook, not black
- [ ] Last frame holds the CTA for at least 1 second
- [ ] Audio levels consistent; no clipping; −14 LUFS for web is a working target
- [ ] Text legible at mobile size and inside safe areas
- [ ] No flashing above three per second
- [ ] Colour and contrast match the approved style frames
- [ ] File size within the platform's limit
- [ ] Naming matches the campaign convention, including ratio and version
- [ ] Source project archived with assets and fonts

## Handoff

```markdown
### Motion package: [campaign] v[n]
Master:       [file, codec, resolution]
Cutdowns:     [6s, 15s, 30s — files]
Ratios:       [9:16, 1:1, 16:9]
Captions:     [burned / sidecar files]
Audio stems:  [music, VO, SFX]
Sources:      [project file, linked assets, fonts]
Licences:     [music, footage, fonts — terms and expiry]
Notes:        [what must not be re-edited, and why]
```
