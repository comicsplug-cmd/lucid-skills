# Proposed principles (laws of the craft) — all 34 domains

What a principle is: **the law a practitioner of that component thinks with** — the way
proximity, similarity, and common region are the laws a UI designer thinks with, or the way
authorship, currency, relevancy, accuracy, objectivity, and coverage are the laws a librarian
acquires by. A principle is not a tip and not a technique. It is a **criterion** that judges
how you go about the component's work, and it tells the model what to weigh when deciding.

Every principle is **breakable on purpose**: when a practitioner breaks proximity selectively
and intentionally, that break is itself a design decision — justified by a fact of the case.
An unintentional break is a defect. That distinction is the whole point of stating the law
by name.

This file is the law map: for every component, the named laws it should carry. Names already in
the corpus are kept where they read as laws; **`+` marks a law added from the component's
classic canon** (Gestalt laws, CRAAP acquisition criteria, Little's Law, etc.). Each law gets
the full record (law · why · how it guides · breaking it · guides · sources) during
conversion — two are written out in full at the end of this file.

---

## ai-engineering · 13 components · wave 2
- Agent Safety: Least Privilege · Instruction Boundary · Unbounded Action · Credential Isolation
- Agent Tracing: Uniform Spans · Trace Storage · Wrong-Success Detection · Latency Attribution
- Client AI: Local First · No-Model Fallback · Weights Budget · Availability Contract
- Context Budget: Context Budget · Lost in the Middle · Prefix Reuse · Retrieval Budget · Context Scope
- Cost Latency: Input Cost · Cache Reuse · Failed-Call Cost · Latency Budget
- Evaluation: End-to-End Eval · Assertion Check · Judge Calibration · Invented Metric Guard
- Guardrails: Harm Taxonomy · Filter Before Model · Harm Escalation · Refusal Next Step
- Memory: Access Control · Fact vs Window · Forgetting Policy · Memory Scope
- Model Selection: Eval-Decided Choice · Floating Model Risk · Public Benchmark Trap · Task-Specific Model
- Orchestration: Structured Handoff · Parallel Fan-Out · Step Budget · Stopping Rule
- Retrieval: Passage Granularity · Index Freshness · Recall First · Embedding Limits
- Structured Output: Constrained Decoding · Schema Is the Contract · Wide vs Strict · JSON-Mode Limits
- Prompt Structure (moved from language): Checkable · Contract · Delimiters · Example · Position
- Tool Design: Description Is the API · Error Contract · Exposed Surface · Tool Granularity

## analytics · 8 components · wave 2
- Attribution: Last-Touch Bias · Unobserved Channels · Model Choice · Late Conversions
- Consent: Consent Version · Withdrawal Symmetry · Consent Scope · Gate Before Collect
- Data Quality: Measured Rate · Raw vs Modelled · Pipeline Stopped · Data Freshness
- Event Tracking: Event Contract · Identity Resolution · Offline Events · Property Naming
- Experimentation: Randomisation Unit · Sample Size · Repeated Looks · Decision Rule
- Measurement Plan: Metric Definition · Goodhart's Law · Target vs Metric · Collected Data
- Modelling: Definition First · Fan-Out · Layer Contract · Source of Truth
- Reporting: Caveat Carried · Self-Service Limits · Week-on-Week Noise · Denominator Rule

## android · 14 components · wave 2
- Android Accessibility: Content Description · Reading Order · Touch Target · Text Scaling · Focus Order
- Android Testing: Coverage Illusion · Fake Over Mock · Flaky Quarantine · Uncontrolled Input
- App Security: Exported Components · Obfuscation Limits · Certificate Pinning · Secret Storage · Compromised Device
- App Size: Download Budget · Native Libraries · On-Demand Modules · Resource Shrinking
- Background: Work Constraints · Expedited Work · Queue Ownership · Retry Policy · Deferred Work
- Lifecycle: Rotation Survival · Saved State · ViewModel Scope · Process Death
- Nav Graph: Typed Arguments · Deep Link Destination · Result Passing · Back Stack · Start Destination
- Networking: Governed Client · Idempotent Retry · Timeout Budget · User-Visible Errors
- Notifications: Channel Design · Importance Levels · Permission Timing · Progress Notification · Tap Destination
- Permissions: Narrowest Permission · Denial Paths · Rationale Dialog · Grant Context
- Persistence: Schema Migration · Destructive Migration · Shape of Data · Settings Scope
- Platform: MinSdk Policy · Version Bump · Behaviour Change · Threshold Rule
- Recomposition: Stable Types · Lambda Stability · Frame Budget · Lazy List Keys · Skipped Recomposition
- State: Single Source of Truth · Immutable State · Lowest Common Owner · Separate UI State · Value Stability

## architecture · 11 components · wave 2
- ADR: Decision Record · Status Field · Supersession · Dated Decision · Selection Rationale
- Boundaries: Seam · Enforcement · Shared Writer · Proof by Replacement · Mirroring Cost · End-to-End Ownership
- Consistency Models: CAP Tradeoff · Consistency Scope · Duplicate Delivery · Self-Sequencing · Measured Convergence · Committed Publish
- Contracts: Tolerant Reader · Stated Failure · Compatibility Rule · Presence Rule · Contract Test
- Data Ownership: Single Writer · Derived Total · Cross-Join Cost · Stated Lag · Drift Detection
- Diagrams: One Question Per Diagram · Boundary First · Label Every Edge · Versioned Diagram · Model the Tool
- Evolution: Reversibility · Independent Rollback · Cutover Plan · End Date · Tested Property
- Failure Modes: Distributed Fallacies · Slow Failure · Shared Pool · Abort Condition · Graceful Degradation · Late Breaker
- Integration Style: Caller Need · Shared Database Ban · Chain Cost · Unknown Fields · Owner Decides
- Multi Tenancy: Tenant Key · Filter Forgotten · Noisy Tenant · Isolation Cost · Tenant Test
- Scaling: Unit Economics · Capacity Model · Right Resource · Cheap Levers · Negative Scaling

## backend · 14 components · wave 0 (pilot)
- Async Delivery: Backpressure · Dead Letter · Delivery Semantics · Dual Write · Per-Key Ordering
- Concurrency Control: Lost Update · Little's Law · Conflict Response · Orphaned Lock · Request Shape
- Errors: Stable Code · Status Line · Error Path · Ticket Reference
- File Transfers: Declared Type · Early Limit · Private Store · Bypass Pattern
- Filtering: Allowlisting · Filter Plan · Inherited Ordering · Rejected Filter
- HTTP Caching: Cache Key · Validator · Shared Cache · Purge Race
- Idempotency: Key Reuse · Shared Key Store · Stored Response · Unknown Attempt
- Observability: Cardinality Budget · Surviving Identifier · User Signal · Late Sample
- Pagination: Cursor · Tie Breaker · Opacity · Deferred Pagination
- Rate Limiting: Limited Unit · Local Counter · Retry Window · Traffic Shape
- Resilience: Backoff · Deadline · Retry Multiplication · Synchronised Wave
- Resources: Containment · Opaque Identifier · Predictable URL · Ruled Transition
- Status Codes: Existence Disclosure · Intermediary Rule · Next Question · Partial Outcomes
- Versioning: Compatibility Rule · End Date · Invisible Client · Visible Changelog

## cli · 7 components · wave 1
- Arguments: Flags Over Prompts · Required Means Guided · Version and Help · Env Precedence
- Automation: Never Require a Prompt · Force Flags for Danger · Consistency Compounds · Non-Interactive Default
- Command Design: Composable by Design · Guessable Patterns · Subcommand Help · Dry Run
- Exit Codes: Zero Is Success · Map Failure Modes · Signals Predictable · Documented Codes
- Help Text: Comprehensive Help · Examples Included · Errors Suggest Next Step
- Machine-Readable Output: Stable Format on Stdout · Decoration Opt-Out · Line Text Pipes · JSON Envelope
- Output Streams: Primary to Stdout · Messaging to Stderr · Clean Pipes

## code-review · 7 components · wave 2
- Author: Attention Budget · Diff Scope · Unanswered Comments · Self-Review First
- Feedback: Comment's Reason · Hanlon's Razor · Reasoning Shown · Actionable Ask
- Reading: Artefact First · Risk Order · Tests Read
- Risky Changes: Dangerous Property · Upgrade Risk · State and Money First
- Scope: Correct Scope · Dimensions · Mechanical Changes
- Size: Cognitive Load · Splitting · Change Size Budget
- Test Review: Assertions · Guard Tests · Snapshot Cost

## copywriting · 10 components · wave 3
- CTA: Label Reversibility · One Action · Surprise Cost · Equally Good Options
- Email: Single Ask · Message's Link · Sentence Length · Subject Specificity
- Headlines: Specificity · Reader's Words · Promise Kept · Curiosity Gap
- Hooks: First Line · Abstraction Cost · Agreement Trap · Ask Up Front
- Landing Pages: Cold Reader · Exit Path · Proof · Reader's Question
- Long Form: Topic Audit · Early Promise · Length Earned · Audit Pass
- Microcopy: Interface Voice · Failure Copy · Confirmation Copy · Questions Answered
- Naming: Heard Once · Search-Friendly · Pun Cost · Used in Speech
- Offer: Exchange Clarity · Guarantee · Objections · Unverifiable Claims
- Social: Cadence · Container Native · Feed Fit · Mere Exposure · Replies


## data-engineering · 8 components · wave 1
- Backfills and Idempotency: Rerun Safe · Bounded Backfill · Processed Window
- Batch and Streaming: Bounded Means Done · Incremental by Default · Same Shape
- Data Contracts: Declared Schema · Assertions at the Boundary · Freshness in the Contract
- Data Quality in Pipelines: Assertions Every Run · Fail Before Consumers · Stored Type Integrity
- Ingestion: Declared Sources · Bound Declared · Freshness Visible
- Orchestration: Declared Schedules · Explicit Graph · Materialized Assets
- Transformation: Models as Queries · Lineage by Reference · Window Shape
- Warehouse Modeling: Grain Declared · History Preserved · Stored Types Are Real

## database · 13 components · wave 2
- Backup: RPO · RTO · Restore Drill · Tested Window · Correlated Copies
- Data Retention: Deletion Deadline · Slowest Copy · Batched Delete · Metadata Deletion · Implicit Lifetime
- Full Text Search: Typed Query · Ranking · Stemmer · Approximate Matching · Scan Cost
- Indexing: Query Shape · Covering Index · Expression Index · Planner Check · Unread Index
- Migrations: Expand-Contract · Lock Duration · Batch · Rollback Plan · Both Schemas
- N Plus One: Query Count · Eager Loading · Aggregate · Round Trip · Correct Results
- Partitioning: Pruning · Literal Predicate · Default Partition · Partition Count · Metadata Deletion
- Pooling: Pool Size · Held Time · Sum of Pools · Long-Lived Process
- Query Plans: Deepest Node · Estimate vs Actual · Statistics · Hint Cost · Time Distribution
- Replication: Lag · Read-Your-Writes · Failover · Replica Slot
- Schema Design: Normalization · Foreign Key · Constraint Rule · Nullability · Spanning Invariant · Admitted Value
- Transactions: Isolation Boundary · Write Skew · Accepted Anomalies · Lock Latency · Serialization Failure
- Types: Decimal Precision · Currency Scale · Time Zone · Type Commitment · Filtered Field

## devops · 9 components · wave 2
- Cloud Cost: Tag · Total · Second-Largest · Reserved · Halts
- Config: Environment Config · Required Config · Artifact Config · Console Drift
- Containers: Rootless Process · Immutable Image · Layer Cache · Toolchain Pinned
- Disaster Recovery: RTO · RPO · Failover Half · Path Recovery · Unmeasured DR
- Iac: Code Not Console · Stateful Module · Immutable Servers · Laptop Parity
- Incident Response: Commander · Declaring Incident · Recovery Path · Postmortem · Memory Aid
- Monitoring: Symptom Pages · Page Budget · Dashboard Rule · Wrong Pages
- Pipelines: Delivery Metrics · Green Means Deployable · Keyed Pipeline · Rebuilding Stages
- Rollout: Blast Radius · Rollback Moved · Deploy ≠ Release · Rollout Gate

## graphics · 7 components · wave 1
- Context: Hardware Acceleration · Initialize Before Configure · Version Declared First
- Geometry: Primitives Drawn · Attribute Limits · Organization Specified
- Pipeline: Clipping Discards · Depth Precision · Managed Transformation · Two Large Parts
- Render Loop: Swap and Poll · Keep Drawing Until Stopped · Frame Budget
- Shaders: Attributes Are the Input · Vertex Transforms · Fragment Calculates Color
- Textures: Coordinates Zero to One · Linear Workflow · Sampling Told · Wrapping Repeats
- WebGL: Version 2 Broadens · Hardware Decides · Minimum Capability Mode · Browser Support

## ios · 7 components · wave 1
- API Design: Clarity at Use · Declared Once · Fluent Calls
- Lists: Profile First · Measure While Running · Fix Where Measured
- Navigation: Container Owns the Stack · Destination at the Link · Title States Place
- Persistence: Model Defines Data · Beyond Key-Value · Permanent Storage Shape
- State: One Shared Copy · Struct State Updates Views · Observable Classes · Single Source
- Swift: Language vs Toolkit · One Language Many Platforms · Variables or Constants
- SwiftUI Views: Body Describes State · Containers Compose · Dynamic Type · Interactivity Signalled

## language · 11 components · wave 3
- Ambiguity: Pronoun Ambiguity · Quantifier Ambiguity · Negation Scope · Comparative Ambiguity · Table Check
- Document Structure: Outline First · Lookup Path · Discovery Path · Length Budget
- Evaluation: Comprehension Check · Action Check · Failure Mode · Readability Mode
- Instruction English: Working Verbs · Subordinate Clause · Branch Rule · Instruction Order
- Normative Words: Modal Keyword · Requirement Ban · Legitimate Use
- Patterns: Pattern's Mistake · Product's Pattern · Set Rule · Zipf's Law
- Plain Language: Active Voice · Nominalisation Cost · Plain Term · Subject First
- Precision: Actor Named · Qualifier Scope · Modifier Attachment · Cooperative Maxims
- Register: Formality · Person · Warmth · Register Drift
- Translation: Market Distinction · Translation Sets · Design for Translation
- Voice: Voice Decay · Prohibitions · Reader's Voice · Simply Rule

## learning · 7 components · wave 1
- Concrete Examples: Specific First · Examples Show Essentials · Collect Many Examples
- Dual Coding: Combine Words and Visuals · Sketch to Retrieve · Find the Visuals
- Elaboration: Ask How and Why · Details Link Ideas · Explain With Details
- Feedback: Verify After Attempt · Errors Return Aggressively · Check for Accuracy
- Interleaving: Switch Between Ideas · Vary the Order · Link While Switching
- Retrieval Practice: Bring to Mind · Practice Bringing to Mind · Recall Then Check
- Spaced Practice: Forgetting Is the Mechanism · Space Out Studying · Difficulty Sets Frequency

## machine-learning · 7 components · wave 1
- Datasets and Splits: Three Subsets · Unseen Test · Representative Splits
- Deployment and Monitoring: Skew Monitored · Model Age · Leakage Watched
- Error Analysis: Slice the Errors · Locate the Drift · Delayed Outcomes
- Evaluation Metrics: Metric from Error Costs · Threshold Trades Errors · Accuracy Counts Alike
- Features and Data: Deliberate Features · Outliers Handled Early · Representative Data
- Generalization and Overfitting: Diverging Curves · Memorization Trap · No Free Lunch · Complexity Causes
- Regularization: Bias Variance · Complexity Budget · Loss Measures Quality · Prevent Too Well

## marketing · 8 components · wave 3
- Brand: Consistency · Loyalty · Built Not Bought
- Campaign: Named Belief · Distribution · Wasted Reach · Reports
- Channels: Owned Channel · Decision Channel · Signups
- Content Strategy: Authority · Calendar · Content Piece
- Lifecycle Stages: Activation · Averages vs Predictive · Comparison
- Messaging: Buyer's Words · Discounted Message · New Message
- Positioning: Five Questions · Choose Nothing · Positioning Statement
- Segmentation: Job · Exclusion · Segment Size

## media · 7 components · wave 1
- Codecs: Chunks to Frames · Per-Frame Control · Transcode by Default
- Containers: Container Is Not Codec · Playback Sequence Defined · Format Choice
- Delivery: Format for the Consumer · Transform in the Browser · Live Per-Frame Control
- Pipelines: Bin Manages State · Bins Make Elements · Building Block Element
- Streams: Source Filter Sink · Sources Generate · Live Inputs Read Alike
- Synchronization: Shared Timestamp Clock · Flow Joins at Links · Duration Holds the Frame
- Timing: Timestamp in Microseconds · Timestamps Present Frames · Sampling Rate · Duration Is Display Time

## networking · 7 components · wave 1
- Connections: Connection First · Handshake Costs Latency · HTTP Over Secure Transport
- DNS: Names to Addresses · Distributed Database · Authoritative Per Domain
- Diagnosis: Isolate by Phase · Read the Boundaries · Retransmission Talks First
- HTTP: Client Initiates · Messages Not Streams · Multiplexed Streams · Robustness Principle
- Latency: RTT Is Primary · Eliminate Round Trips · Reliability Lengthens Latency
- Load Balancing: Distribute the Tasks · Avoid Uneven Overload · Withstand Failure
- Proxies and CDNs: Intermediaries in the Path · Distributed Cache · Origin Relieved

## open-source · 7 components · wave 1
- Community: Health Files Present · First Issues Marked · Price's Law · Standards Enforced Alike
- Contributing: Guidelines Exist · Reviewable Size · Scan First
- Governance: Formal Rules · Roles Beyond Code · Access Earned · Dunbar Limit
- Licensing: License Decides Before Code · Copyleft Boundary · Notices Preserved
- Releases: Names Users Can Say · Notes for Humans · Packaged for Users
- Sustainability: Burnout Is a Risk · Robots for Repetition · Happiness Non-Negotiable
- Triage: Labels Organize · Duplicates Linked · Stale Closed

## paid-ads · 8 components · wave 3
- Bidding: Exactly · Full-Spend · Prediction · Restarts
- Budget: Daily Cap · Attributed Budget · Capped Budget
- Conversion Measurement: Platform vs Reality · Shorter Window · Trackers · Conversion Definition
- Creative: Auction Relevance · Click Quality · Container · Winner Iteration
- Feeds: Missing Data · Projection · Repairs · Title
- Retargeting: Pool Saturation · Converter Pool · Impression Cap
- Structure: Account Structure · Campaign Objective · Variable Structure
- Targeting: Audience Definition · Exclusions · Optimiser Signal

## product-management · 9 components · wave 3
- Appetite: Brooks's Law · Circuit Breaker · Unsolved Obligation · Converts
- Discovery: Opportunity Tree · Evidence · Outlives
- Outcomes: Baseline · Proxy · Written Outcome · Miss Rule
- Pricing & Packaging (merged with marketing/Pricing): Price · Tiers · Willingness · Ad-hoc · Unit · Tier · Customer · Discovered
- Prioritisation: Pareto Principle · Confidence · Score Override · Things
- Problem Framing: Circumstance · Latent Need · Solution Trap · Workaround
- Roadmap: Outcome Promise · Commitment · Roadmap Rule
- Specs: Acceptance · Open Questions · Boundary Shape · Out-list
- Stakeholders: Expectations · Trigger · Meeting Rule

## programming · 10 components · wave 1
- Abstraction: Concrete First · Duplication First · Hidden Inside · Smaller Problems
- Complexity: Growth Rate · Serial Fraction · Constants Lose Eventually
- Control Flow: Conditions in Problem Terms · Visible Exits · Outcomes Beside Conditions · Decisions as Branches
- Debugging: Reproduce First · Smallest Case · Breakpoint at Origin · State as Evidence
- Failure Handling: Nothing Swallowed · Repairable as Values · Specific Handling · Cleanup Guaranteed
- Naming: Readability · No Type Echo · One Convention · Scope Sized
- Refactoring: Behaviour Preserved · Always Working · Cheaper Next Change · Small Transformations
- State and Mutation: One Owner · Single Storage · Flat State · Ownership Rules
- Structure and Decomposition: One Task · Explicit Inputs · Composition · Reusable Units
- Types and Data Modeling: Impossible States · Closed Cases · Exhaustive Handling · Absence as Case

## qa-testing · 11 components · wave 2
- Accessibility Testing: Automated Tool's Limit · Sighted Check · Manual Check
- E2e: Selector · Assembly · Copy Test
- Exploratory: Charter · Unfamiliar Output · Output Note
- Flaky: Non-determinism · Repetition · Quarantine
- Integration: Real Dependency · Transaction · Dependency Boundary
- Performance Testing: Load Model · Threshold · Throughput
- Security Testing: Authorization · Malformed Input · System Boundary
- Strategy: Risk Bet · Domain · Measures
- Test Data: Per-test Fixture · Shared Fixture · Fixture Ownership
- Test Doubles: Fake's Contract · Interaction Check · Double Boundary
- Unit Tests: Equivalence Partitioning · Boundary Values · Determinism · Assumes

## reverse-engineering · 9 components · wave 3
- Coverage Audit: Declared Pass · Unpaired Is Unproven · **+ Gap Named**
- Cross Checking: Match Is Hypothesis · Absence Needs Completeness · **+ Independent Check**
- Evidence Capture: Capture Once · No Id No Finding · **+ Provenance Stated**
- Final Check: Evidence Closes the Question · Ended Is Not Covered · **+ Stop Condition**
- Question Framing: Observation First · Open Question Names Its Closer · **+ One Question**
- Target Decomposition: Analyze What the Question Names · Split Changes the Set · **+ One Question Per Piece**
- Tool Recovery: Name the Blocker · Refusal Is Not Absence · **+ Alternative Route**
- Tool Routing: Claim Decides Instrument · Cheapest Instrument · **+ Instrument Fit**
- Tool Use Discipline: Result Carries Its Limits · Batch Limit Stays With the Batch · **+ Limit Recorded**

## rust · 7 components · wave 1
- Borrowing: Borrow Before Clone · One Mutable Reference · References Stay Valid
- Concurrency: Independent Parts · Immutability Enables Safety · Spawned Closures
- Enums and Matching: Absence Encoded · One Variant · Exhaustive Matching
- Errors: Two Variants Handled · Interpretable Failures · Repairable Returns
- Lifetimes: Inferred by Default · Scope of Validity · Lifetimes Ensure Validity
- Ownership: One Owner · Immutable by Default · RAII · Shadowing Transforms
- Traits and Generics: Bounds Match Use · Restricted Parameters · Shared Behavior

## security · 12 components · wave 2
- Authentication: Enumeration · Hashing · Lockout · Session · Stolen Credentials
- Authorization: Least Privilege · Per-Item Check · Route Check · Absence · Client-Side Trap
- Cloud Identity: Trust · Permissions · Everywhere · Untested Advice
- Cryptography: Public Algorithm · Key Management · Primitive Choice · Password Hashing · Certification
- Dependency Risk: Unpinned · Install-Time · Severity · Static Check · Right Dependency
- Headers: CSP · Credentials · Global Header · Preload
- Input Validation: Trusted Boundary · Canonicalization · Sink · Deny-list · Validation Rule
- Output Encoding: Escaping by Context · Engine Determines · Types · URL Encoding
- Secrets: Git · Environments · Deploy · Publishable · Record Credential
- Security Logging: Log Identifiers · Volume · Access Log · Logging Rule
- Sessions: Fixation · Identifier Entropy · Idle-only · Logout · Signed Session
- Threat Modelling: Managed Threat · Checklist · Finding · After Change

## seo · 11 components · wave 2
- AI Visibility: Entity · Quotable · Link · Undercounts
- Content: First-hand · Depth · Withholds · Anonymous Content
- Intent: Intent Match · Results Below · Moving Intent
- International: Locale · Canonical · Alternate · Near-identical
- Keywords: Queries · Winnability · Sees · Decisions
- Links: Anchor · Internal · External · Navigation
- Local Search: Held · Hiding · Templated · Decides
- On Page: Prominent · Result's Promise · Link · Awkwardly
- Site Moves: Blanket Redirect · Hop Chain · Old URL · Deployment
- Structured Data: Vocabulary · Validity · Markup · Hard-coded
- Technical: Crawler · Gates · Canonicals · Passed

## statistics · 7 components · wave 1
- Causation: Relationship Is Not Mechanism · Simpson's Paradox · False Positives Multiply · Correlation Found by Searching
- Distributions: Name the Shape · Binomial by Normal · Standard Normal Reference
- Experiments: Power Factors Planned · Stopping Rules Declared · Enough Data or Missed Effects
- Inference: Estimate With Margin · P-Value as Defined · Survivorship · Not the Chance of the Claim
- Probability: Chance Under a Model · Conditional Reading · No Memory in Chance
- Regression: Describe the Relationship · Linear Fit Predicts · Regression Toward the Mean
- Sampling: Independent Units Count · Pseudoreplication Refused · Sampling Distribution of the Mean

## technical-documentation · 8 components · wave 3
- Docs Testing: Sample · Screenshot · Checks · Testing Rule
- Forms: Four Forms · Opening · Serves · Tutorial vs Reference
- Maintenance: Executable · Undated · See · Documentation Owner
- Reference: Uniformity · Incomplete · Difference · Looking Up
- Release Notes: Breaking · Note · Notice · Team vs User
- Structure: Four Kinds · Minutes · Page's Task · Visible
- Style: Imperatives · Limit · Check · Thing
- Tutorials: Arriving · Author's Expected · Reference

## technical-research · 12 components · wave 3
- Citation: Citation Instructions · Copied Citation · Date Claim
- Search Strategy: Question First · Body · Infinite Question
- Source Triage: **Authority · Currency · Relevancy · Accuracy · Objectivity · Coverage** · Reading
- Triangulation: Conflict · Instruments · Outranks · Independent · Lateral
- Synthesis: Disagreement · Populations · Silence
- Uncertainty: Four · Unknown · Wait
- Version Check: Behaviour · Current · Facts · Claim Version · Recheck Date
- Verify (from current-affairs): Primary Source · Quoted Claim · HARKing Guard · Lead Verification
- Acceptance (from current-affairs): Ownership · Owner Wrote · Rejection Path
- Consistency (from current-affairs): Declared API · Zero Promises Instability · **+ Stability Promise**
- Proposal (from current-affairs): Checker · Correction · Proposal Rule
- Sweep (from current-affairs): Manual Sweep · Unchanged Check · Sweep Date

## ui · 12 components · wave 1
- Colour: Contrast · Naming · Ramp · Redundancy · Elevation
- Colour Theory: Lightness · Chroma · Harmony · Convention · Perceptual Ramp · Vision Deficiency
- Components: States · Real Content · Stable Layout · Target Size · Focus · Composition
- Data Display: Encoding · Precision · Units · Zero · Empty State
- Design Systems: Generated Tokens · Layers · Scale Threshold · Versioning · Extension
- Iconography: Recognition · Family · Optical Centre · Small Size Detail · Source Grid · Labels
- Layout: Proximity · **+ Similarity · + Common Region · + Continuity · + Closure · + Alignment**
- Responsive Layout (split from Layout — 12 laws exceeded the cap): Breakpoints · One Grid · Scale · Overflow · Chrome Budget · Stacking Order
- Motion: Cause · Compositor · Duration · Easing · Reduced Motion
- Spacing: Proximity · Scale · Density · Dense Surfaces · Vertical Rhythm
- Theming: Contrast Transfer · Elevation · Persistence · Remapping · Theme Scope
- Typography: Type Scale · Modular Ratio · Measure · Leading · Rank · Script
- Visual Hierarchy: Rank · Proximity · Restraint · Von Restorff · No Primary · Norm

## ux · 9 components · wave 2
- Content Design: User's Words · Deleting · Empty · Stated
- IA: Signposts · Mobile Navigation · Card Sort · Before
- Inclusive Design: Edge · Middle · Simulation · Situational
- Interaction Design: Hick's Law · Jakob's Law · Tesler's Law · Response Time · Preventing · Because · Clears · Owes
- Journeys: Peak-End · Serial Position · Touchpoint · Service · Journey Numbers
- Metrics: Average · Entry · Participants · Self-report
- Prototyping: Fidelity · Lorem · Promoted · Prototype
- Research: Small · People · Method · Evidence
- Usability: Five · Control · Data · Instrument

## web · 17 components · wave 0 (pilot — see `example-web/`)
- Accessibility: Native Element · ARIA · Scanner · Standard
- Behaviour: Delegation · Layout Read · Listener Lifetime · Observation
- Client Resilience: Deadline · Failing Region · Failure Boundary · Idempotent Retry
- Client Routing: Back · Prefetching · Route Change · URL as Location
- Client Security: Header Policy · Inline Policy · Origin Check · Text Sink
- Form Semantics: Announced Error · First Blur · Input Type · Costly Role
- Hydration: Attachment · Placeholder · Suppression · Unknown Value
- I18n: Instant · Calendar Formatting · Locale Rules · String Fragment
- Media: Largest Element · Reserved Space · Sizing · Sizes Attribute
- Offline: Cache Name · Freshness Contract · Stale Read · Worker Update
- Performance: Thresholds · Percentile · Single Cause · Tail · Budget Enforced
- Presentation: Container Width · Layer Order · Custom Property · Graceful Syntax
- Privacy: Consent Symmetry · Consent Version · Refusal · Tag Itself
- Rendering Strategy: Double Paint · Strategy Choice · Mixed Strategy · Personalised Page
- Semantics: Element · Control Role · Outline Headings · Disagreement Element
- State and Data: Server Cache · Shareable URL · Single Ownership · Two Owners
- Storage: Client Secret · Client Store · Eviction · Reader Value

---

## Two laws written out in full (the format)

### Example 1 — `ui/Layout` · **Proximity**

```markdown
---
type: principle
name: Proximity
component: Layout
domain: ui
---

# Proximity

**Elements that belong together sit closer to each other than to anything else.**

The eye reads the gap before it reads the label. A smaller gap inside a group and a larger
gap between groups says what belongs together without a border, a card, or a heading — and it
is the cheapest grouping cue a layout has (one spacing token, no extra DOM).

**How it guides.** When two things feel unrelated, look at the gap before adding a divider.
When a section feels noisy, widen the gap between groups rather than shrinking type. On one
spacing scale, proximity is a ratio, not a value: the between-group gap is at least one step
larger than the within-group gap.

**Breaking it, on purpose.** Distance can be the message: the destructive action sits apart
from the primary action; a dense data table groups by column alignment, not by row
proximity. That is a design decision only when the reason comes from the case — and it is
said out loud. Unintentional crowding is a defect, not a style.

**Guides.** `layout/group-related-fields` · `layout/destructive-action-separation` (planned)

**Sourced from** [Wikipedia: Gestalt Psychology](../../sources/practitioner/wikipedia-gestalt.md)
```

### Example 2 — `technical-research/Source Triage` · **Authority, Currency, Relevancy, Accuracy, Objectivity, Coverage**

The acquisition laws, written the way a librarian runs them against a candidate item — each
one a criterion that judges whether the source is admitted:

| Law | The question it judges | Breaking it, on purpose |
|---|---|---|
| **Authority** (authorship) | Who wrote this, and what standing do they have on this question? | An anonymous first-hand account is admitted for what only a witness can report — and labeled as witness, not expert. |
| **Currency** | When was this written or checked, and does the claim change with time? | A dated classic is admitted as a primary source of its period, not as current fact. |
| **Relevancy** | Does this answer *this* question, at the level it is asked? | An adjacent field's answer is admitted as an analogy — labeled as analogy. |
| **Accuracy** | Can the claims be checked against evidence, and do they hold? | — (never deliberately broken; an unverifiable claim is marked unverified, not admitted) |
| **Objectivity** | Whose interest does the source serve, and does that bend the claim? | An interested source is admitted for facts it has no incentive to fake, not for its conclusions. |
| **Coverage** | What does it leave out, and how much of the question does it actually span? | Deliberate narrowness is admitted when the scope is stated and matches the question. |

Existing laws (`Independent`, `Lateral`, `Reading`) stay: they judge how the triage is
conducted. These six judge what gets admitted. Together they are the component's law.
