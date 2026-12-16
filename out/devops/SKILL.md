---
name: devops
lucid: domain
agent_created: true
description: |
  DevOps: cloud cost, configuration, containers, disaster recovery, IaC, incident response, monitoring, pipelines and rollout. MANDATORY: consult before changing infrastructure, deployment or rollout procedure. Trigger immediately for: cost budgets, tagging, config drift, container images, RTO/RPO, infrastructure as code, incident commander, postmortems, monitoring pages, DORA metrics, deployment gates. DO NOT trigger for: writing application code (programming), schema design (database), UI layout (ui).
---

devops | laws per component | guide lookup: lucid guide show devops/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Cloud Cost: Tag, Total, Second-Largest, Reserved, Halts
Config: Environment Config, Required Config, Artifact Config, Console Drift
Containers: Rootless Process, Immutable Image, Layer Cache, Toolchain Pinned
Disaster Recovery: RTO, RPO, Failover Half, Path Recovery, Unmeasured DR
Iac: Code Not Console, Stateful Module, Immutable Servers, Laptop Parity
Incident Response: Commander, Declaring Incident, Recovery Path, Postmortem, Memory Aid
Monitoring: Symptom Pages, Page Budget, Dashboard Rule, Wrong Pages
Pipelines: Delivery Metrics, Green Means Deployable, Keyed Pipeline, Rebuilding Stages
Rollout: Blast Radius, Rollback Moved, Deploy ≠ Release, Rollout Gate

GUIDES
cloud-cost/tag-total-reserved = Tag everything, report unit cost, right-size reserved capacity
config/validate-at-startup = Validate config at startup; fail fast on missing required values
containers/rootless-immutable-pinned = Run rootless, build immutable images, pin toolchains
disaster-recovery/rto-rpo-tested = Measure RTO and RPO; test the disaster recovery plan
iac/code-not-console = Route infrastructure changes through code; pin modules and images
incident-response/commander-postmortem = Declare early, name a commander, own every postmortem action
monitoring/page-on-symptoms = Page on customer symptoms; own the page budget; use dashboards to investigate
pipelines/dora-keyed-gated = Measure DORA keys; key pipelines to content; gate before deployable
rollout/limit-blast-radius-gate-every-change = Limit blast radius; gate every change; roll back to the previous digest

PAYLOADS
lucid laws devops/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show devops/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
