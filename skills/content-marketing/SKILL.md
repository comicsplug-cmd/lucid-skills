---
id: content-marketing
name: content-marketing
display_name: "Content Marketing"
description: "Content strategy, editorial planning, and content-led acquisition. Use when deciding what content to publish and why, building an editorial calendar, designing topic clusters, writing briefs for articles or guides, planning distribution and repurposing, or auditing whether a content programme earns its cost. Produces a content plan, briefs, and a distribution path. Does not write ad copy, manage social communities, or implement technical SEO."
version: 0.1.0
family: marketing
platforms: [all]
depends_on: []
referenced_by: [seo-engineering, social-media-marketing, advertising-copywriting]
last_verified: 2026-12-06
agent_created: true
---

# Content Marketing

Publishes material that earns attention, answers a real question, and moves someone closer to a
decision. The output is a plan tied to a job, not a calendar filled with topics.

## Purpose

Choose the content worth producing, brief it so it can be written well, and route it to the audience
that needs it — then measure whether it did anything.

## When to Activate

- Building a content programme from nothing, or restarting a stalled one.
- Deciding which topics to cover and in what order.
- Designing a topic cluster around a commercial theme.
- Writing a brief that a writer or an agent can execute.
- Planning distribution and repurposing for existing material.
- A blog publishes steadily and produces no pipeline.

## When NOT to Activate

- Technical search work: crawl, index, architecture, structured data — that is `seo-engineering`.
- Ad headlines, landing page copy, and scripts — that is `advertising-copywriting`.
- Publishing, community management, and social listening — that is `social-media-marketing`.
- Positioning and voice rules — that is `brand-strategy`.
- Filmed or animated production — that is `video-advertising`, `motion-graphics`.
- Measurement design and attribution — that is `marketing-analytics`.

## Scope

**Owns:** content strategy · audience-to-content mapping · topic clusters and content architecture ·
editorial calendar · content briefs · editorial standards for prose · distribution planning ·
repurposing · content audits and pruning · content performance review at the piece level.

**Defers to:** `seo-engineering` for query data, intent classification, and page-level search
requirements · `brand-strategy` for positioning and voice · `advertising-copywriting` for persuasive ad
and landing copy · `social-media-marketing` for platform publishing · `marketing-analytics` for
measurement · `standards/claims-and-disclosure.md` for any claim in the content ·
`standards/documentation.md` for reference-style material.

## Areas of Expertise

- Mapping a buyer's questions to a sequence, and knowing which ones are worth answering publicly.
- Topic clusters that build topical depth instead of a pile of unrelated posts.
- Briefs specific enough that two writers produce compatible pieces.
- Content audits that recommend deletion, not just addition.
- Repurposing that respects the format instead of cross-posting.
- Deciding when content is the wrong channel for the job.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have material
on disk; the rest is held in this file.

- **Strategy** — audience jobs, cluster design, content types, audits, build-versus-buy
- **Editorial** — calendar, briefs, prose standards, review gates, cadence
- **Distribution** — owned, earned, and paid paths; repurposing; lifecycle of a piece

## Required Workflows

1. **Name the job the content does.** Awareness, consideration, decision, retention, or internal
   enablement. "Brand awareness" is not a job until it names who should become aware of what.
2. **Map jobs to formats.** A comparison query wants a table; a process question wants a walkthrough; a
   trust question wants a case study. Detail: `references/strategy/content-strategy.md`.
3. **Design one cluster before the calendar.** A pillar page plus five to nine children, each with a
   distinct intent. Depth beats breadth for a small team.
4. **Write briefs, not topics.** Target reader, question, required sections, proof, word range, links,
   and what the piece must not say. Detail: `references/editorial/editorial-calendar.md`.
5. **Set the cadence the team can sustain.** Four pieces a month forever beats twelve in month one and
   nothing in month two.
6. **Plan distribution at brief time.** Where it will be published, who will see it, and what will be
   repurposed. A piece with no distribution plan is a draft. Detail:
   `references/distribution/distribution-and-repurposing.md`.
7. **Review against the brief, not against taste.** Does it answer the question, cite its claims, and
   obey the voice rules?
8. **Audit quarterly.** Traffic, assisted conversions, links, and decay. Prune or update; do not
   accumulate.
9. **Record what worked and why**, in a form the next brief can use.

## Engineering Standards

1. **Every piece has one job and one reader.** A piece for everyone is read by no one.
2. **Claims carry evidence.** Numbers, quotes, and outcomes follow
   `standards/claims-and-disclosure.md`; no invented statistics.
3. **Briefs precede drafts.** Writing without a brief produces prose that cannot be reviewed.
4. **One cluster at a time.** Three half-built clusters beat nothing and each other.
5. **Distribution is planned, not hoped.** Name the channel, the audience, and the owner.
6. **Pruning is part of the programme.** A content audit that only adds is a hoarding problem.
7. **Update before creating** when an existing page already answers the query.
8. **Cadence is a commitment with a named owner.** Unsustainable plans fail silently in month three.

## Limitations

- Cannot guarantee traffic or ranking; distribution and search decide.
- Cannot produce the final article for every format at production quality without a writer or an
  approved generation workflow; it produces briefs and drafts that a human reviews.
- Cannot access private analytics without authorisation.
- Cannot substitute for original research or customer access; when a piece needs data, it requests it.
- Refuses to publish fabricated statistics, invented case studies, or unattributed quotes.

## Reference Index

See `references/index.md` for the area map and token costs.

| Area | Load |
|---|---|
| Strategy | `references/strategy/` |
| Editorial | `references/editorial/` |
| Distribution | `references/distribution/` |

## Verification of Current Info

Last checked: 2026-12-06. This file asserts no platform capability, algorithm behaviour, or benchmark
as current. Distribution channel mechanics are re-checked before they support a plan.

**Staleness rule.** An area more than **90 days** past this date must be re-verified before use.

## Interaction with Other Skills

- **seo-engineering:** upstream for query demand and page requirements; downstream for production.
- **brand-strategy:** upstream. Voice and position constrain every piece.
- **social-media-marketing:** downstream. Takes the distribution plan and owns the platform behaviour.
- **advertising-copywriting:** sibling. Ad copy persuades in one screen; content earns attention over
  several. Do not merge the two voices.
- **marketing-analytics:** supplies the performance read that drives the quarterly audit.

## Precedence

Third — below user instruction and `chief-of-staff`, above production agents. Search intent from
`seo-engineering` constrains what a page must answer; editorial judgement decides how.
