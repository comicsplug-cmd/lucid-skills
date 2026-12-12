---
type: principle
priority: consult
---

# Default

**The average model is trained on whatever data was nearby and judged by whatever number was handy.**

The first model that comes to mind is trained on the data at hand and reported with the first metric at hand — accuracy on the training set, a single number, no held-out data. Name that default in one line before training. Then name its well-known opposite — the maximally complex model, tuned until the leaderboard moves, regularization refused as cowardice — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any dataset, and it fails the same way. Move instead to a third answer from a fact of this case: the cost of each kind of error, the size and representativeness of the data, the drift rate of the world it will predict. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where the standard recipe is correct it passes silently. A model whose evaluation was designed before it was trained is the goal; a model fitted to whatever was nearby is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different dataset? Is this the handy metric again? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Datasets and Splits](Datasets and Splits/Datasets and Splits.md) | Train and test on the same handy data | Three splits, three jobs; test set untouched
| [Generalization and Overfitting](Generalization and Overfitting/Generalization and Overfitting.md) | Fit the training set as closely as possible | Judged on unseen data; loss curves watched
| [Evaluation Metrics](Evaluation Metrics/Evaluation Metrics.md) | Accuracy, reported alone, on any class balance | Metric chosen from error costs before training
| [Features and Data](Features and Data/Features and Data.md) | Raw arrival format fed to the model as-is | Scaling, binning and cleaning by design
| [Regularization](Regularization/Regularization.md) | Complexity unlimited, or regularization refused | Complexity spent only where validation pays it back
| [Error Analysis](Error Analysis/Error Analysis.md) | One aggregate number, errors unread | Errors sliced until a pattern has an owner
| [Deployment and Monitoring](Deployment and Monitoring/Deployment and Monitoring.md) | Ship and forget; the world holds still | Skew, drift and outcomes monitored in production

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Machine Learning](SKILL.md).
