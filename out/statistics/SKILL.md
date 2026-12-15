---
name: statistics
lucid: domain
agent_created: true
description: |
  Statistics and data analysis: study design, power, sampling, distributions, probability, inference, regression, causation. MANDATORY: Execute FIRST for any statistical claim, experiment design, survey, A/B test or data-analysis decision — before choosing a test or reporting a p-value, an estimate or a trend. Do NOT skip — defaults (bare means, misread p-values, underpowered designs, pooled rates) are how false findings get published. Trigger immediately for: p-value, confidence interval, margin of error, sample size, power, significance, A/B test, stopping rule, regression, correlation, causation, Simpson's paradox, survivorship bias, sampling, pseudoreplication, normal distribution, probability, base rate, estimator, hypothesis test. DO NOT trigger for: SQL query tuning (database), chart visual design (ui), arithmetic, model training (machine-learning).
---

statistics | laws per component | guide lookup: lucid guide show statistics/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Causation: Relationship Is Not Mechanism, Simpson's Paradox, False Positives Multiply, Correlation Found by Searching
Distributions: Name the Shape, Binomial by Normal, Standard Normal Reference
Experiments: Power Factors Planned, Stopping Rules Declared, Enough Data or Missed Effects
Inference: Estimate With Margin, P-Value as Defined, Survivorship, Not the Chance of the Claim
Probability: Chance Under a Model, Conditional Reading, No Memory in Chance
Regression: Describe the Relationship, Linear Fit Predicts, Regression Toward the Mean
Sampling: Independent Units Count, Pseudoreplication Refused, Sampling Distribution of the Mean

GUIDES
causation/stratify-before-aggregating = Check a pooled trend for Simpson's paradox before reporting it
distributions/describe-shape-before-mean = Describe the shape of a distribution before quoting its mean
experiments/plan-power-before-collecting = Compute power and declare stopping rules before collecting data
inference/report-estimate-with-margin = Report every estimate with its margin of error
probability/condition-on-the-group = Condition probabilities on the group the decision faces
regression/check-regression-to-the-mean = Separate regression to the mean from a real effect
sampling/count-independent-units = Count independent units, not rows, as your sample size

PAYLOADS
lucid laws statistics/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show statistics/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
