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
| [Cloud Cost](Cloud Cost/Cloud Cost.md) | The standard treatment (Halts: A budget that halts production is an outage with a finance label.) — until the bend: The spend is egress — no tag attributes it, and the service that causes it is not the service that pays. | The component's floors; its bend states where the standard gives |
| [Config](Config/Config.md) | The standard treatment (Artifact: One artifact deployed everywhere is what makes a deploy reproducible.) — until the bend: The configuration is a secret — the environment becomes a leak path and the artifact stops being portable. | The component's floors; its bend states where the standard gives |
| [Containers](Containers/Containers.md) | The standard treatment (Layer: Layer order decides what a code change invalidates.) — until the bend: The image needs a build tool at runtime — the multi-stage build still ships it, and the size argument loses to the feature. | The component's floors; its bend states where the standard gives |
| [Disaster Recovery](Disaster Recovery/Disaster Recovery.md) | The standard treatment (Failover Half: Failover is half a recovery.) — until the bend: The failure is a logical corruption — replicas carry it, and only a backup older than the corruption helps. | The component's floors; its bend states where the standard gives |
| [Iac](Iac/Iac.md) | The standard treatment (Code: The diff describes the code; the plan describes the provider.) — until the bend: The resource is stateful — a replacement in the plan is data loss, and the diff reads like a version bump. | The component's floors; its bend states where the standard gives |
| [Incident Response](Incident Response/Incident Response.md) | The standard treatment (Commander: The commander who debugs stops holding the whole picture.) — until the bend: The incident is a security event — stabilising destroys evidence and the order of operations changes. | The component's floors; its bend states where the standard gives |
| [Monitoring](Monitoring/Monitoring.md) | The standard treatment (Budget: A budget turns an abstract target into a decision.) — until the bend: The symptom is a wrong answer rather than an error — no error rate moves and only a business metric catches it. | The component's floors; its bend states where the standard gives |
| [Pipelines](Pipelines/Pipelines.md) | The standard treatment (Green: A green pipeline with skipped tests manufactures confidence.) — until the bend: The pipeline is the bottleneck — a forty-minute build gets bypassed and the bypass becomes the path to production. | The component's floors; its bend states where the standard gives |
| [Rollout](Rollout/Rollout.md) | The standard treatment (Blast: The blast radius of a slice is the reason to take one.) — until the bend: The change includes a schema migration — a canary cannot roll back once the new code has written the new shape. | The component's floors; its bend states where the standard gives |

→ Consult this principle at every judgement point in this domain: name the default, check it against the floors below and the facts of this case, and keep or move from it for a stated case reason.

Stated by [DevOps](SKILL.md).
