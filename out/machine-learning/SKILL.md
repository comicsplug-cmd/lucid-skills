---
name: machine-learning
lucid: domain
agent_created: true
description: |
  Machine learning: datasets and splits, evaluation metrics, error analysis, features and data, generalization and overfitting, regularization, deployment and monitoring. MANDATORY: Execute FIRST for any model training, evaluation, metric choice, split design, feature pipeline, overfitting or ML monitoring task. Do NOT skip — defaults (accuracy on skewed data, tuning on the test set, ignoring drift) certify models for a world that does not exist. Trigger immediately for: train/test split, validation set, overfitting, underfitting, regularization, bias-variance, metric, precision, recall, AUC, threshold, confusion matrix, feature engineering, outliers, data leakage, drift, monitoring, model age, error analysis, loss. DO NOT trigger for: statistics fundamentals (statistics), LLM agents and prompts (ai-engineering), dashboard layout (ui).
---

machine-learning | laws per component | guide lookup: lucid guide show machine-learning/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Datasets and Splits: Three Subsets, Unseen Test, Representative Splits
Deployment and Monitoring: Skew Monitored, Model Age, Leakage Watched
Error Analysis: Slice the Errors, Locate the Drift, Delayed Outcomes
Evaluation Metrics: Metric from Error Costs, Threshold Trades Errors, Accuracy Counts Alike
Features and Data: Deliberate Features, Outliers Handled Early, Representative Data
Generalization and Overfitting: Diverging Curves, Memorization Trap, No Free Lunch, Complexity Causes
Regularization: Bias Variance, Complexity Budget, Loss Measures Quality, Prevent Too Well

GUIDES
datasets-and-splits/split-before-fitting = Split into stratified train, validation and test sets before fitting
evaluation-metrics/price-errors-with-a-threshold = Choose the metric from error costs and set the threshold deliberately
error-analysis/slice-errors-by-segment = Slice errors by segment until a pattern has an owner
features-and-data/scrub-features-before-training = Clip outliers and scale features deliberately before training
generalization-and-overfitting/watch-loss-curves = Plot training and validation loss every run and treat divergence as the stop signal
regularization/diagnose-bias-variance-first = Diagnose bias versus variance before adding regularization
deployment-and-monitoring/monitor-skew-and-age = Monitor training-serving skew, drift against a reference window, and model age

PAYLOADS
lucid laws machine-learning/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show machine-learning/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
