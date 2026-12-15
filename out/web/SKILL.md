---
name: web
lucid: domain
agent_created: true
description: |
  Browser-side implementation: rendering, semantics, forms, client state, storage, performance, media, i18n, privacy and client security. MANDATORY: consult before any HTML, CSS or client-side JavaScript task, including hydration, routing, offline and Core Web Vitals work. Trigger immediately for: dialogs and popovers, forms and validation, focus and keyboard handling, container queries, hydration mismatches, client routing and URL state, service workers and caching, LCP/INP/CLS, images, dates and locales, consent, CSP and postMessage, client storage. DO NOT trigger for: visual design decisions (ui), user research and flows (ux), server API contracts (backend), native mobile (ios/android), infrastructure (devops).
---

web | laws per component | guide lookup: lucid guide show web/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Accessibility: Native Element, ARIA, Scanner, Standard
Behaviour: Delegation, Layout Read, Listener Lifetime, Observation
Client Resilience: Deadline, Failing Region, Failure Boundary, Idempotent Retry
Client Routing: Back, Prefetching, Route Change, URL as Location
Client Security: Header Policy, Inline Policy, Origin Check, Text Sink
Form Semantics: Announced Error, First Blur, Input Type, Costly Role
Hydration: Attachment, Placeholder, Suppression, Unknown Value
I18n: Instant, Calendar Formatting, Locale Rules, String Fragment
Media: Largest Element, Reserved Space, Sizing, Sizes Attribute
Offline: Cache Name, Freshness Contract, Stale Read, Worker Update
Performance: Thresholds, Percentile, Single Cause, Tail, Budget Enforced
Presentation: Container Width, Layer Order, Custom Property, Graceful Syntax
Privacy: Consent Symmetry, Consent Version, Refusal, Tag Itself
Rendering Strategy: Double Paint, Strategy Choice, Mixed Strategy, Personalised Page
Semantics: Element, Control Role, Outline Headings, Disagreement Element
State and Data: Server Cache, Shareable URL, Single Ownership, Two Owners
Storage: Client Secret, Client Store, Eviction, Reader Value

GUIDES
accessibility/native-elements = Native elements, verified by hand
behaviour/listeners-layout = Listeners, observers, batched layout
client-resilience/deadlines = Deadlines and failure boundaries
client-routing/url-scroll-focus = URL, scroll and focus on navigate
client-security/headers-text-sinks = Headers, origins and text sinks
form-semantics/blur-validation = Validate on blur; announce errors
hydration/match-server = Match server markup on hydration
i18n/locale-messages = Locale rules and whole messages
media/lcp-and-space = LCP first, space reserved, sized
offline/cache-freshness = Cache versions and freshness rules
performance/vitals-budgets = Vitals budgets and field data
presentation/layers-containers = Layers, containers and fallbacks
privacy/gate-tags = Gate tags; allow withdrawal
rendering-strategy/route-strategy = One rendering strategy per route
semantics/meaning-first = Elements and headings by meaning
state-and-data/one-owner = One owner per value; URL state
storage/store-by-reader = Store chosen by its reader

PAYLOADS
lucid laws web/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show web/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
