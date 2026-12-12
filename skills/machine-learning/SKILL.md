---
name: machine-learning
lucid: domain
description: |
  Training and evaluating classical machine learning models: dataset splits, generalization, overfitting and validation loss, evaluation metrics and thresholds, features, regularization, error analysis, and deployment monitoring and drift. Use when building, training, judging, or shipping a predictive model. Not for: LLM features in products (ai-engineering), product measurement (analytics), or statistics theory (statistics).
agent_created: true
---

# Machine Learning

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [Datasets and Splits](Datasets and Splits/Datasets and Splits.md) | 3 | 2 |
| [Generalization and Overfitting](Generalization and Overfitting/Generalization and Overfitting.md) | 3 | 2 |
| [Evaluation Metrics](Evaluation Metrics/Evaluation Metrics.md) | 3 | 2 |
| [Features and Data](Features and Data/Features and Data.md) | 3 | 2 |
| [Regularization](Regularization/Regularization.md) | 3 | 2 |
| [Error Analysis](Error Analysis/Error Analysis.md) | 3 | 2 |
| [Deployment and Monitoring](Deployment and Monitoring/Deployment and Monitoring.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where a standard training recipe is correct for the data at hand, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
