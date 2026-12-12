---
type: principle
priority: consult
---

# Default

**The average analysis reports a significant p-value and calls the correlation a cause.**

The first analysis that comes to mind tests everything collected, reports the smallest p-value found, and narrates the strongest correlation as a cause. Name that default in one line before analysing. Then name its well-known opposite — no test is ever trusted, every claim dissolved into 'more research is needed' — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any dataset, and it fails the same way. Move instead to a third answer from a fact of this case: how the data was actually sampled, what was decided before seeing it, and what error would cost. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where the standard method's assumptions hold it passes silently. An analysis whose sampling and stopping rules were decided before the data arrived is the goal; a significance hunt dressed as discovery is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different dataset? Is this the handy metric again? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Probability](Probability/Probability.md) | Intuition about chance, updated by vibes | Probability stated under an explicit chance model
| [Distributions](Distributions/Distributions.md) | Averages quoted with no shape attached | Distribution named; standard units for comparison
| [Sampling](Sampling/Sampling.md) | Repeated measures counted as independent samples | Independent units counted; pseudoreplication refused
| [Inference](Inference/Inference.md) | Point estimates quoted bare, p-values misread | Estimates with margins; p-values read as defined
| [Regression](Regression/Regression.md) | Lines fitted and extrapolated without examination | Relationship described; regression to the mean expected
| [Experiments](Experiments/Experiments.md) | Studies run until significance appears | Power planned and stopping rules declared in advance
| [Causation](Causation/Causation.md) | Correlation narrated as mechanism | Relationship described; cause earned by design

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Statistics](SKILL.md).
