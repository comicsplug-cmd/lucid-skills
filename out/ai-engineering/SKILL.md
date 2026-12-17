---
name: ai-engineering
lucid: domain
agent_created: true
description: |
  AI engineering: agent safety, tracing, client AI, context budget, cost and latency, evaluation, guardrails, memory, model selection, orchestration, retrieval, structured output, prompt structure, and tool design. MANDATORY: consult before building or reviewing LLM features, agents, RAG pipelines, prompts, model casts, or AI evals. Trigger immediately for: prompt injection and least privilege, OpenTelemetry GenAI spans, on-device inference and fallback, context rot and prompt caching, token pricing and latency budgets, LLM-judge calibration, input/output guardrails, scoped memory and expiry, pinned model snapshots, durable orchestration and step budgets, chunking and reranking, JSON Schema outputs, delimited prompts and few-shot examples, and agent tool descriptions. DO NOT trigger for: general REST API design (backend), SQL and query tuning (database), browser styling (ui), statistics foundations (statistics), or ML training maths (machine-learning).
---

ai-engineering | laws per component | guide lookup: lucid guide show ai-engineering/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Agent Safety: Least Privilege, Instruction Boundary, Unbounded Action, Credential Isolation
Agent Tracing: Uniform Spans, Trace Storage, Wrong-Success Detection, Latency Attribution
Client AI: Local First, No-Model Fallback, Weights Budget, Availability Contract
Context Budget: Context Budget, Lost in the Middle, Prefix Reuse, Retrieval Budget, Context Scope
Cost Latency: Input Cost, Cache Reuse, Failed-Call Cost, Latency Budget
Evaluation: End-to-End Eval, Assertion Check, Judge Calibration, Invented Metric Guard
Guardrails: Harm Taxonomy, Filter Before Model, Harm Escalation, Refusal Next Step
Memory: Access Control, Fact vs Window, Forgetting Policy, Memory Scope
Model Selection: Eval-Decided Choice, Floating Model Risk, Public Benchmark Trap, Task-Specific Model
Orchestration: Structured Handoff, Parallel Fan-Out, Step Budget, Stopping Rule
Retrieval: Passage Granularity, Index Freshness, Recall First, Embedding Limits
Structured Output: Constrained Decoding, Schema Is the Contract, Wide vs Strict, JSON-Mode Limits
Prompt Structure: Checkable, Contract, Delimiters, Example, Position
Tool Design: Description Is the API, Error Contract, Exposed Surface, Tool Granularity

GUIDES
agent-safety/safety-bounds = Bound credentials and untrusted input
agent-tracing/trace-spans = Uniform spans and outcome
client-ai/local-fallback = Local first with fallback
context-budget/token-budget = Smallest high-signal context
cost-latency/spend-budget = Meter spend and latency
evaluation/eval-loop = Assertions, then calibrated judge
guardrails/input-escalation = Filter input and escalate
memory/scoped-memory = Scoped memory with expiry
model-selection/pinned-models = Eval-decided pinned models
orchestration/bounded-run = Bounded workflow with checkpoints
retrieval/hybrid-rerank = Chunk, hybrid search, rerank
structured-output/schema-strict = Strict schema and stop reasons
prompt-structure/prompt-contract = Delimited contract and examples
tool-design/tool-surface = Purpose-built tools and errors

PAYLOADS
lucid laws ai-engineering/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show ai-engineering/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
