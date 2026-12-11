---
type: principle
priority: consult
---

# Default

**The default answer is the average answer, and the average answer is not shipped.**

The first answer that comes to mind is the average of everything already made in this craft, and it feels right because it is familiar. Name that default in one line before acting. Then name its well-known opposite: that is the second answer, and it is a default too. Refuse both unless the case truly asks for one, and move instead to a third answer that comes from a fact of this case — its project, audience, constraints or odd details. A choice that could only belong here is the goal; a choice that could belong anywhere is the default wearing new clothes. Do not swap one cliche for its opposite, and do not treat the escape as a habit: if the move you are making is the move you made last time, it is a default now. This loop governs only choices left open. Where no choice is open, or the user asked for the plain standard version, it passes silently. In this domain the loop is consulted at judgement points, above the floors named in the table below. The principles are divided between floors, which are never traded away, and guidance, which describes the standard treatment. Where a choice is genuinely open, name the default in one line, check it against the facts of this case, and move only where a case reason says to; concluding that the standard choice is right is a valid outcome when the reason is this case's, stated in one sentence.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Agent Safety](Agent Safety/Agent Safety.md) | The standard treatment (Credential: The credential is the blast radius.) — until the bend: The model can reach a tool with side effects — permissions bound nothing when the tool is the authority. | The component's floors; its bend states where the standard gives |
| [Agent Tracing](Agent Tracing/Agent Tracing.md) | The standard treatment (Latency: Cost and latency belong to the step, not the request.) — until the bend: The trace store becomes a second copy of every prompt, so redaction is a retention obligation and not a nicety. | The component's floors; its bend states where the standard gives |
| [Client AI](Client AI/Client AI.md) | The standard treatment (Availability: Availability is a runtime fact, not a browser name.) — until the bend: The device has no accelerator and the weights must download — the fallback is then the only path, and the one tested least. | The component's floors; its bend states where the standard gives |
| [Context Budget](Context Budget/Context Budget.md) | The standard treatment (Agent: An agent loop pays for its own history.) — until the bend: The provider bills cached tokens differently from fresh ones — a budget in tokens is not a budget in money. | The component's floors; its bend states where the standard gives |
| [Cost Latency](Cost Latency/Cost Latency.md) | The standard treatment (Cache: A cache that misses on every call is a surcharge.) — until the bend: The prompt prefix changes per request — caching then costs more than it saves. | The component's floors; its bend states where the standard gives |
| [Evaluation](Evaluation/Evaluation.md) | The standard treatment (Assertion: An assertion on prose asserts nothing stable.) — until the bend: The judge shares a family with the model being judged — it prefers its own outputs and reports a score users never see. | The component's floors; its bend states where the standard gives |
| [Guardrails](Guardrails/Guardrails.md) | The standard treatment (Category: A category without an action is not a policy.) — until the bend: The legitimate query is rare and looks like the harmful one — a filter tuned for recall blocks the medical question too. | The component's floors; its bend states where the standard gives |
| [Memory](Memory/Memory.md) | The standard treatment (Access: An access control in the prompt is not an access control.) — until the bend: The user expects to be forgotten — memory that survives a deletion request is a compliance failure, not a feature. | The component's floors; its bend states where the standard gives |
| [Model Selection](Model Selection/Model Selection.md) | The standard treatment (Eval: An eval smaller than the gap cannot separate the candidates.) — until the bend: The eval set is smaller than the gap between two models — the measurement cannot separate them and the choice is noise. | The component's floors; its bend states where the standard gives |
| [Orchestration](Orchestration/Orchestration.md) | The standard treatment (Free-text: A free-text handoff drops its contract exactly when it matters.) — until the bend: The sub-tasks are not independent — parallel agents duplicate work or contradict each other, and the merge is the real problem. | The component's floors; its bend states where the standard gives |
| [Retrieval](Retrieval/Retrieval.md) | The standard treatment (Embeddings: Embeddings match paraphrase, not identifiers.) — until the bend: The answer is absent from the corpus — better retrieval returns the nearest wrong chunk and the model grounds on it. | The component's floors; its bend states where the standard gives |
| [Structured Output](Structured Output/Structured Output.md) | The standard treatment (Constrained: Constrained decoding guarantees a shape, not a fact.) — until the bend: The schema admits a value the model cannot know — strict mode guarantees the shape, never the truth. | The component's floors; its bend states where the standard gives |
| [Tool Design](Tool Design/Tool Design.md) | The standard treatment (Description: The description is the whole documentation.) — until the bend: The tool's error body is the model's only feedback — a bare 500 is an unrecoverable loop. | The component's floors; its bend states where the standard gives |

→ Consult this principle at every judgement point in this domain: name the default, check it against the floors below and the facts of this case, and keep or move from it for a stated case reason.

Stated by [AI Engineering](SKILL.md).
