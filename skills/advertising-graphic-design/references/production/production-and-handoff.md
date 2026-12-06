# Production and Handoff

## The handoff package

A deliverable is not a folder of images. It is a package someone else can use without asking a
question.

```markdown
### Package: [campaign] v[n]
Assets:         [count] files, [ratios], [formats]
Source files:   [link], organised by master and variant
Specs:          [platform, dimensions, file size, colour space]
Copy:           [headline, subhead, CTA per variant, with claim sources]
Licences:       [imagery, fonts, stock — with terms and expiry]
Usage notes:    [where each asset may and may not run]
QA:             [checklist results, date, reviewer]
```

## Templates

A template is worth building when a team will produce more than ten variants.

| Template element | Rule |
|---|---|
| Text layers | Named by role (`headline`, `subhead`, `cta`), not by content |
| Auto-layout | Text boxes grow; the layout does not break when the copy changes |
| Constraints | Pinned to safe-area guides, not absolute pixels |
| Colour | Brand tokens as styles, not painted values |
| Placeholder imagery | Labelled `[REPLACE — licence required]` |
| Locked layers | Logo and guides locked to prevent drift |

A template that breaks when the headline grows by two words is a mock-up, not a template.

## Versioning

| Change | Version step |
|---|---|
| Copy fix, same concept | v1.1 |
| Layout change, same concept | v2.0 |
| New concept | new name, not a version |
| Platform spec change | v2.x, with the spec change noted |

Keep superseded versions. A creative that ran for three months is a record of what was live, and
sometimes the only evidence in a dispute.

## QA checklist

- [ ] Dimensions match the current placement spec, verified today
- [ ] Safe areas respected on every variant
- [ ] Headline legible at the smallest delivered size
- [ ] Contrast passes against the actual background
- [ ] Brand mark correct proportions, correct colourway, consistent position
- [ ] No stretched, recoloured, or reconstructed logo
- [ ] No unlicensed imagery, font, or icon
- [ ] Claims in visuals match the approved copy and carry evidence
- [ ] No competitor mark used to imply endorsement
- [ ] File format, colour space, and size within limits
- [ ] Naming convention applied
- [ ] Source files archived with the delivered assets
- [ ] Text that must be selectable is real text, not raster

## Accessibility

| Requirement | Applies to |
|---|---|
| Contrast 4.5:1 for body text, 3:1 for large text | All creative with text |
| Alt text describing the message, not the image | Every published image |
| No meaning conveyed by colour alone | Charts, badges, status |
| Captions for any spoken content | Video, see `video-advertising` |
| Text not baked into an image when it could be HTML | Landing pages, email |

Alt text is part of the deliverable, not the publisher's problem. Write it with the copy.

## Common production failures

| Failure | Cost | Prevention |
|---|---|---|
| Designed at 1080, delivered at 300 | Unreadable ad, wasted spend | Design at final size |
| Text baked into an image | Unsearchable, untranslatable, uneditable | Real text layers |
| Missing safe area | Headline under the platform's CTA | Guides in the template |
| Wrong colour space | Dull or shifted colour in print | sRGB for digital, CMYK for print |
| No source files | Every future edit is a rebuild | Archive with the package |
| Unlicensed font | Legal exposure and rework | Licence recorded in the package |
