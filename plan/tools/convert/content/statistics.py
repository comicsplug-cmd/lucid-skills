META = {
    "description": (
        "Statistics and data analysis: study design, power, sampling, distributions, probability, inference, "
        "regression, causation. MANDATORY: Execute FIRST for any statistical claim, experiment design, survey, "
        "A/B test or data-analysis decision — before choosing a test or reporting a p-value, an estimate or a trend. "
        "Do NOT skip — defaults (bare means, misread p-values, underpowered designs, pooled rates) are how false "
        "findings get published. Trigger immediately for: p-value, confidence interval, margin of error, sample size, "
        "power, significance, A/B test, stopping rule, regression, correlation, causation, Simpson's paradox, "
        "survivorship bias, sampling, pseudoreplication, normal distribution, probability, base rate, estimator, "
        "hypothesis test. DO NOT trigger for: SQL query tuning (database), chart visual design (ui), arithmetic, "
        "model training (machine-learning)."
    )
}

BREAKS = {
    "Relationship Is Not Mechanism": (
        "A randomised experiment earns the causal verb without adjustment; observational data may speak causally "
        "only when a stated mechanism and ruled-out confounders carry it. Otherwise the verb is borrowed, not earned."
    ),
    "Simpson's Paradox": (
        "A pooled number can be the headline when the groups are exchangeable and no confounder differs between "
        "them — say that check out loud. Reporting the aggregate over a known confounded split is the defect."
    ),
    "False Positives Multiply": (
        "A single pre-registered test needs no adjustment; exploratory screens may report unadjusted p-values only "
        "as hypothesis generators. Calling a screened hit confirmatory is the defect."
    ),
    "Correlation Found by Searching": (
        "An explicit fishing expedition is legitimate when every cast is reported and labelled exploratory. "
        "Presenting the catch as a pre-committed finding is the defect."
    ),
    "Name the Shape": (
        "A mean may stand alone when the shape was already established and the decision is known to be insensitive "
        "to it — say so. Quoting the mean into a skewed tail is the defect."
    ),
    "Binomial by Normal": (
        "Skip the approximation when the count is small and exact binomial probabilities are computable; the normal "
        "shortcut is for large counts. Using it where it fails is the defect."
    ),
    "Standard Normal Reference": (
        "Raw units may be compared directly when both measures share the same scale and unit; standardising is for "
        "comparisons across different scales. Standardising to hide a unit difference is the defect."
    ),
    "Power Factors Planned": (
        "A pilot or feasibility study may run underpowered by design when its declared purpose is to estimate "
        "variance for the real trial, not to test. Reporting its null result as evidence of no effect is the defect."
    ),
    "Stopping Rules Declared": (
        "A pre-declared interim analysis with a spending rule is a deliberate early stop and stays valid; stopping "
        "at the first glimpse of significance without a rule is the defect."
    ),
    "Enough Data or Missed Effects": (
        "A study may accept low power when the effect sought is large or the cost of a false positive is high — "
        "declare that trade. Reading non-significance as proof of absence is the defect."
    ),
    "Estimate With Margin": (
        "A point estimate may stand alone in a table whose sampling error is reported in the same row — cite it. "
        "Quoting the point in a decision without its margin is the defect."
    ),
    "P-Value as Defined": (
        "A p-value may be reported one-sided when the direction was pre-specified before the data; choosing the "
        "side after seeing the data is the defect."
    ),
    "Survivorship": (
        "Survivor data alone are valid when the selection process is the subject of study — the selection is then "
        "the finding. Treating the survivors as the population is the defect."
    ),
    "Not the Chance of the Claim": (
        "A Bayesian posterior may state the probability a claim is true when priors are declared; reading that "
        "probability out of a p-value is the defect."
    ),
    "Chance Under a Model": (
        "Model-free language is allowed when reporting observed frequencies, not probabilities; a probability claim "
        "must name the model it is computed under. Presenting a model-bound number as an observed fact is the defect."
    ),
    "Conditional Reading": (
        "An unconditional rate is the right number when the decision is made for the whole population without "
        "subgroup action. Using it to judge a subgroup is the defect."
    ),
    "No Memory in Chance": (
        "Chance is not memoryless when the process is sampling without replacement or the trials are physically "
        "dependent — then condition on what has been drawn. Treating independent and dependent draws alike is the defect."
    ),
    "Describe the Relationship": (
        "A regression may be read as predictive when the goal is forecasting and the fit is validated out of sample. "
        "Presenting a prediction as a mechanism is the defect."
    ),
    "Linear Fit Predicts": (
        "A linear fit may be extrapolated a short distance past the observed range when the local relationship is "
        "checked; extrapolating far outside the data is the defect."
    ),
    "Regression Toward the Mean": (
        "An extreme group may be compared over time when a control group is measured in parallel; crediting the "
        "treated group's softening without a control is the defect."
    ),
    "Independent Units Count": (
        "A repeated-measures design may count measurements as the sample when the analysis models within-unit "
        "correlation (mixed model, GEE) — then the unit count is the clusters. Counting them as independent is the defect."
    ),
    "Pseudoreplication Refused": (
        "Subsample measurements are valid replicates when the treatment is randomised at the subsample level; using "
        "them as replicates of a unit-level treatment is the defect."
    ),
    "Sampling Distribution of the Mean": (
        "The normal approximation may be skipped when the sample is small and the population is far from normal — "
        "use exact or resampling methods instead. Trusting the CLT where it does not yet hold is the defect."
    ),
}


OVERRIDES = {
    "Simpson's Paradox": {
        "why": "A trend that holds in every group can vanish or reverse once groups are pooled through a confounder; the aggregate is not the average of the truths beneath it.",
        "do": "Stratify before aggregating; report per-group trends beside any combined number before a causal conclusion.",
        "break": "A pooled number can be the headline when the groups are exchangeable and no confounder differs — say so. Reporting an aggregate over a known confounded split is the defect.",
    },
    "Survivorship": {
        "why": "Concentrating on entities that passed a selection process ignores those that did not; the missing cases are evidence the selection destroyed, not neutral absences.",
        "break": "Survivor data are valid when the selection process is the study's subject — the selection is then the finding. Treating survivors as the population is the defect.",
    },
}

GUIDES = [
    {
        "id": "causation/stratify-before-aggregating",
        "component": "Causation",
        "title": "Check a pooled trend for Simpson's paradox before reporting it",
        "description": "Compare pooled and per-group rates so a reversal hidden by aggregation cannot reach a conclusion.",
        "when": [
            "a pooled rate or correlation surprises or reverses when split by a subgroup",
            "aggregating event data across groups before a causal claim",
            "a dashboard number is quoted as the effect of a treatment",
        ],
        "do": [
            "List the groups a treatment was assigned to or that differ in exposure — cohort, device, region, week.",
            "Compute the pooled rate and the per-group rates side by side before any causal wording.",
            "If the direction differs between pooled and stratified, report both and name the confounder.",
            "Count the comparisons you ran; adjust the threshold or label exploratory hits as hypotheses.",
            "Pre-commit the analysis to a written plan before the next dataset is touched.",
        ],
        "code": [
            ("python",
             "import pandas as pd\n\n"
             "counts = pd.DataFrame(\n"
             "    [(\"small\", \"A\", 81, 87), (\"small\", \"B\", 234, 270),\n"
             "     (\"large\", \"A\", 192, 263), (\"large\", \"B\", 55, 80)],\n"
             "    columns=[\"group\", \"treatment\", \"successes\", \"n\"],\n"
             ")\n"
             "counts[\"rate\"] = counts[\"successes\"] / counts[\"n\"]\n\n"
             "per_group = counts.pivot(index=\"group\", columns=\"treatment\", values=\"rate\")\n"
             "pooled = counts.groupby(\"treatment\")[[\"successes\", \"n\"]].sum()\n"
             "pooled[\"rate\"] = pooled[\"successes\"] / pooled[\"n\"]\n\n"
             "print(per_group.round(3))   # A beats B in both groups\n"
             "print(pooled.round(3))      # A looks worse when the groups are pooled"),
        ],
        "pitfalls": [
            "Reporting only the pooled rate → the aggregate flips the sign of a per-group effect.",
            "Stratifying after seeing the pooled result and calling it confirmation → post-hoc subgroups are hypotheses.",
            "Cherry-picking the one subgroup that looks significant → every split is another lottery ticket.",
            "Using causal wording where only description exists → correlation language is not a mechanism.",
        ],
        "verify": [
            "Pooled and per-group tables both appear in the report; a reader can see whether directions agree.",
            "The confounder is named in the same sentence as the combined number.",
            "An analysis plan predates the data query (pre-registration, dated note or commit).",
            "The number of comparisons is printed beside any adjusted threshold.",
        ],
        "sources": ["wikipedia-simpson-paradox", "sdw-introduction", "ose-bivariate"],
    },
    {
        "id": "distributions/describe-shape-before-mean",
        "component": "Distributions",
        "title": "Describe the shape of a distribution before quoting its mean",
        "description": "Plot and measure shape — skew, tails, modes — before a mean or standard deviation is allowed to stand alone.",
        "when": [
            "a mean or standard deviation is about to be quoted for a variable",
            "a metric is skewed by outliers or a long tail",
            "choosing between mean and median for a dashboard or report",
        ],
        "do": [
            "Plot the variable — histogram or density — before computing any summary number.",
            "Report n, mean, median, standard deviation and the interquartile range side by side.",
            "When mean and median diverge by more than a few percent, state that the shape is skewed.",
            "Convert to standard units before comparing tails or extremes across different scales.",
            "Use a normal approximation only after checking the count or sample is large enough for it.",
        ],
        "code": [
            ("python",
             "import numpy as np\n"
             "import pandas as pd\n\n"
             "rng = np.random.default_rng(7)\n"
             "wait = pd.Series(rng.exponential(scale=12, size=500).round(1))\n\n"
             "summary = {\n"
             "    \"n\": len(wait), \"mean\": wait.mean(), \"median\": wait.median(),\n"
             "    \"std\": wait.std(), \"q25\": wait.quantile(0.25), \"q75\": wait.quantile(0.75),\n"
             "    \"skew\": wait.skew(),\n"
             "}\n"
             "print({k: round(float(v), 2) for k, v in summary.items()})\n"
             "print(\"mean/median:\", round(float(wait.mean() / wait.median()), 2))  # > 1.1 -> skewed, report median"),
        ],
        "pitfalls": [
            "A mean of a skewed variable hides the tail → report the median and quartiles beside it.",
            "Standard deviation on a bimodal variable → two peaks average into a valley nobody has.",
            "Comparing raw-unit spreads across scales → convert to standard units first.",
            "Using the normal approximation for small binomial counts → check the expected counts first.",
        ],
        "verify": [
            "A histogram or density plot sits next to every table of means.",
            "Mean and median are both reported; a gap above 10% is labelled skewed.",
            "Standard units are stated whenever distributions on different scales are compared.",
            "Any normal approximation names the count or sample size that justifies it.",
        ],
        "sources": ["ose-normal-distribution", "ose-sampling-distributions"],
    },
    {
        "id": "experiments/plan-power-before-collecting",
        "component": "Experiments",
        "title": "Compute power and declare stopping rules before collecting data",
        "description": "Size the study from effect size, variation and alpha, and write the stopping rule down before the first observation.",
        "when": [
            "designing an A/B test or experiment",
            "deciding how many subjects or samples a study needs",
            "an underpowered result is about to be reported as no effect",
        ],
        "do": [
            "State the smallest effect worth detecting and the variation you expect before collecting data.",
            "Compute the required sample size for the chosen alpha and power (conventionally 0.80).",
            "Write the stopping rule down: fixed n, or an interim analysis with a spending rule.",
            "Report the power of the design beside every non-significant result.",
            "Treat an underpowered pilot as variance estimation for the real trial, never as evidence of no effect.",
        ],
        "code": [
            ("python",
             "from math import ceil, sqrt\n"
             "from statistics import NormalDist\n\n"
             "def sample_size_per_arm(p1: float, p2: float, alpha: float = 0.05, power: float = 0.80) -> int:\n"
             "    z_a = NormalDist().inv_cdf(1 - alpha / 2)\n"
             "    z_b = NormalDist().inv_cdf(power)\n"
             "    pbar = (p1 + p2) / 2\n"
             "    num = (z_a * sqrt(2 * pbar * (1 - pbar)) + z_b * sqrt(p1 * (1 - p1) + p2 * (1 - p2))) ** 2\n"
             "    return ceil(num / (p1 - p2) ** 2)\n\n"
             "print(sample_size_per_arm(0.10, 0.12))  # baseline 10% vs target 12% -> 3840 per arm\n"
             "print(sample_size_per_arm(0.10, 0.15))  # a 5-point lift needs far fewer"),
        ],
        "pitfalls": [
            "Skipping the power calculation → an underpowered study cannot tell no effect from no data.",
            "Stopping when the result looks significant → early-stopped estimates carry the luck as effect size.",
            "Peeking repeatedly without a spending rule → each look inflates the false-positive rate.",
            "Reading non-significance as proof of absence → it is absence of evidence at this sample size.",
        ],
        "verify": [
            "The power calculation and its inputs (effect, variation, alpha) are in the plan.",
            "The stopping rule is written before data collection and the analysis follows it.",
            "Every non-significant result carries the study's power or minimum detectable effect.",
            "Interim looks, if any, are counted and the threshold is adjusted for them.",
        ],
        "sources": ["ose-power", "sdw-power", "sdw-stopping-rules"],
    },
    {
        "id": "inference/report-estimate-with-margin",
        "component": "Inference",
        "title": "Report every estimate with its margin of error",
        "description": "Attach a confidence interval or margin of error to each point estimate and read p-values as defined.",
        "when": [
            "a proportion, mean or lift is quoted as a single number",
            "a result is called significant or not significant",
            "writing the results section of a study or experiment report",
        ],
        "do": [
            "Report the point estimate and its interval together — never the point alone in a decision.",
            "Compute the interval from the sampling distribution of the statistic (Wilson for proportions).",
            "Read a p-value only as P(data at least this extreme | no effect); never as P(claim is true).",
            "Ask what missing cases would have shown before trusting a survivor-only sample.",
            "Bring base rates explicitly when someone asks how likely the claim is to be true.",
        ],
        "code": [
            ("python",
             "from math import sqrt\n"
             "from statistics import NormalDist\n\n"
             "def wilson_interval(successes: int, n: int, confidence: float = 0.95) -> tuple[float, float]:\n"
             "    z = NormalDist().inv_cdf(1 - (1 - confidence) / 2)\n"
             "    p = successes / n\n"
             "    denom = 1 + z * z / n\n"
             "    centre = (p + z * z / (2 * n)) / denom\n"
             "    half = z * sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / denom\n"
             "    return round(centre - half, 4), round(centre + half, 4)\n\n"
             "s, n = 53, 100\n"
             "lo, hi = wilson_interval(s, n)\n"
             "print(f\"{s}/{n} = {s/n:.2f} (95% CI {lo:.2f}-{hi:.2f})\")  # 0.53 (0.43-0.63)"),
        ],
        "pitfalls": [
            "A bare 0.53 with no interval → the margin is about 7 points; the decision may flip inside it.",
            "Reading p = 0.03 as a 97% chance the effect is real → that inverts the conditional.",
            "Concluding from survivors only → the selection process is the real subject.",
            "Treating p above 0.05 as proof of no effect → it is not evidence of absence.",
        ],
        "verify": [
            "Every estimate in the report has an interval or margin beside it.",
            "Each p-value is stated as a probability of the data under the null, not of the hypothesis.",
            "The sample's missing or excluded cases are named and their likely effect discussed.",
            "Any 'probability the claim is true' is backed by base rates or a declared prior.",
        ],
        "sources": ["ose-estimation", "sdw-p-value", "wikipedia-survivorship"],
    },
    {
        "id": "probability/condition-on-the-group",
        "component": "Probability",
        "title": "Condition probabilities on the group the decision faces",
        "description": "State the chance model, condition on the right group, and refuse memory in independent trials.",
        "when": [
            "a base rate or risk figure is quoted for a subgroup",
            "a positive test result is being interpreted",
            "someone invokes a streak or a 'due' outcome",
        ],
        "do": [
            "State the chance model — null hypothesis, sampling scheme, independence — before any probability.",
            "Condition on the group the decision faces: a whole-population rate misleads every subgroup.",
            "For a positive test, compute P(condition | positive) from sensitivity, specificity and base rate.",
            "Treat independent trials as fresh; a streak changes nothing about the next draw.",
            "Check the independence assumption first — sampling without replacement is not memoryless.",
        ],
        "code": [
            ("python",
             "def posterior(prior: float, sensitivity: float, specificity: float) -> float:\n"
             "    \"\"\"P(condition | positive test) from the base rate and test accuracy.\"\"\"\n"
             "    p_pos_given_cond = sensitivity\n"
             "    p_pos_given_well = 1 - specificity\n"
             "    p_pos = prior * p_pos_given_cond + (1 - prior) * p_pos_given_well\n"
             "    return prior * p_pos_given_cond / p_pos\n\n"
             "print(round(posterior(prior=0.01, sensitivity=0.99, specificity=0.95), 3))  # 0.167, not 0.99"),
        ],
        "pitfalls": [
            "Reading P(positive | condition) as P(condition | positive) → the base rate decides the difference.",
            "Quoting a population rate for a subgroup → condition on the group the decision faces.",
            "Believing a streak makes an outcome due → independent trials have no memory.",
            "Using a probability without naming its model → the assumptions stay hidden.",
        ],
        "verify": [
            "The chance model is stated before the first probability in the write-up.",
            "Subgroup claims use rates conditioned on that subgroup.",
            "A test interpretation shows the base rate, sensitivity and specificity.",
            "Independence or dependence of trials is stated and justified.",
        ],
        "sources": ["ose-probability", "sdw-p-value"],
    },
    {
        "id": "regression/check-regression-to-the-mean",
        "component": "Regression",
        "title": "Separate regression to the mean from a real effect",
        "description": "Design a control group and re-measure extremes so ordinary softening is not credited to an intervention.",
        "when": [
            "an intervention targets the worst-performing units or patients",
            "before/after numbers improve after selecting extreme cases",
            "fitting and interpreting a regression line",
        ],
        "do": [
            "Describe the bivariate relationship before fitting a line or making a prediction.",
            "When units were selected for being extreme, re-measure them and a comparable control group.",
            "Predict only inside the range of the fitted data; state that range with the line.",
            "Credit an intervention only with improvement beyond the control group's own softening.",
            "Use the regression line for description or prediction — a mechanism needs a separate design.",
        ],
        "code": [
            ("python",
             "import numpy as np\n\n"
             "rng = np.random.default_rng(3)\n"
             "true_score = rng.normal(50, 10, 10_000)\n"
             "first = true_score + rng.normal(0, 8, 10_000)\n"
             "second = true_score + rng.normal(0, 8, 10_000)   # no intervention at all\n\n"
             "selected = first < 30                              # worst performers on measurement 1\n"
             "print(\"first mean (selected):\", round(float(first[selected].mean()), 1))\n"
             "print(\"second mean, no treatment:\", round(float(second[selected].mean()), 1))  # rises toward 50\n"
             "control = first >= 30\n"
             "print(\"control change:\", round(float(second[control].mean() - first[control].mean()), 1))"),
        ],
        "pitfalls": [
            "Before/after on the worst cases with no control → the softening looks like a cure.",
            "Extrapolating the line past the observed range → a linear fit describes only where it was fitted.",
            "Reading a regression coefficient as a mechanism → it describes association, not cause.",
            "Ignoring a confounder that predicts group membership → the pooled line mixes two relationships.",
        ],
        "verify": [
            "A control group is re-measured alongside the selected group.",
            "The fitted line is plotted over its data range; predictions outside it are flagged.",
            "The report states whether the design supports description, prediction or causation — one of them.",
            "The before/after change is compared with the control's change, not with zero.",
        ],
        "sources": ["ose-regression", "ose-bivariate", "sdw-stopping-rules"],
    },
    {
        "id": "sampling/count-independent-units",
        "component": "Sampling",
        "title": "Count independent units, not rows, as your sample size",
        "description": "Name the unit that was independently treated or sampled and size the analysis on it, not on repeated measurements.",
        "when": [
            "stating the sample size of a study with repeated measurements",
            "the same subject, batch or cluster is measured many times",
            "a p-value came out significant from a small number of independent units",
        ],
        "do": [
            "Name the independent unit — patient, batch, cluster — and the level it was assigned at.",
            "Count that unit for sample size; repeated measures of one unit are one sample.",
            "If subsamples are used, model the within-unit correlation (mixed model, GEE) or average them first.",
            "Judge estimates by the sampling distribution of the statistic, with its standard error attached.",
            "Declare the unit before analysis; changing it after seeing significance is pseudoreplication.",
        ],
        "code": [
            ("python",
             "import numpy as np\n"
             "import pandas as pd\n\n"
             "rng = np.random.default_rng(11)\n"
             "rows = []\n"
             "for well in range(12):                      # 6 treated + 6 control wells\n"
             "    arm = \"treated\" if well < 6 else \"control\"\n"
             "    well_effect = rng.normal(10.0 if arm == \"treated\" else 10.8, 0.6)\n"
             "    for rep in range(4):                    # 4 technical replicates of the same well\n"
             "        rows.append({\"well\": f\"W{well}\", \"arm\": arm, \"rep\": rep,\n"
             "                     \"value\": well_effect + rng.normal(0, 0.2)})\n"
             "df = pd.DataFrame(rows)\n\n"
             "naive_se = df.groupby(\"arm\")[\"value\"].sem()\n"
             "unit = df.groupby([\"well\", \"arm\"], as_index=False)[\"value\"].mean()\n"
             "unit_se = unit.groupby(\"arm\")[\"value\"].sem()\n"
             "print(\"rows:\", len(df), \"| independent units:\", df[\"well\"].nunique())\n"
             "print(\"naive SE:\", naive_se.round(3).to_dict())\n"
             "print(\"unit-level SE:\", unit_se.round(3).to_dict())  # about 2x larger: sqrt(4 replicates)"),
        ],
        "pitfalls": [
            "Treating technical replicates as independent subjects → the p-value is computed on a sample that does not exist.",
            "Reporting n = 48 wells when only 12 were independently treated → the real sample is 12.",
            "Switching the unit after seeing significance → that is pseudoreplication.",
            "Averaging subsamples without saying so → the model should state the unit it counts.",
        ],
        "verify": [
            "The independent unit is named and its count matches the stated sample size.",
            "Replicates are averaged or modelled with their correlation; rows ≠ n in the report.",
            "The standard error comes from the sampling distribution of the independent-unit statistic.",
            "The unit was declared before the analysis ran (plan, protocol or commit).",
        ],
        "sources": ["sdw-pseudoreplication", "ose-sampling-distributions"],
    },
]

FIXES = {
    "causation/stratify-before-aggregating": [("python", '''counts = [
    ("small", "A", 81, 87), ("small", "B", 234, 270),
    ("large", "A", 192, 263), ("large", "B", 55, 80),
]

per_group = {}
pooled = {"A": [0, 0], "B": [0, 0]}
for group, arm, successes, n in counts:
    per_group.setdefault(group, {})[arm] = round(successes / n, 3)
    pooled[arm][0] += successes
    pooled[arm][1] += n

print("per group:", per_group)  # A beats B in both groups
print("pooled:", {k: round(s / n, 3) for k, (s, n) in pooled.items()})  # B beats A when pooled''')],
    "distributions/describe-shape-before-mean": [("python", '''import random
import statistics as st

random.seed(7)
wait = sorted(round(random.expovariate(1 / 12), 1) for _ in range(500))
q = st.quantiles(wait, n=4)

summary = {
    "n": len(wait), "mean": st.mean(wait), "median": st.median(wait),
    "std": st.stdev(wait), "q25": q[0], "q75": q[2],
}
print({k: round(v, 2) for k, v in summary.items()})
print("mean/median:", round(st.mean(wait) / st.median(wait), 2))  # > 1.1 -> skewed, report median''')],
    "sampling/count-independent-units": [("python", '''import random
import statistics as st

random.seed(11)
rows = []
for well in range(12):                      # 6 treated + 6 control wells
    arm = "treated" if well < 6 else "control"
    well_effect = random.gauss(10.0 if arm == "treated" else 10.8, 0.6)
    for rep in range(4):                    # 4 technical replicates of the same well
        rows.append({"well": well, "arm": arm, "rep": rep,
                     "value": well_effect + random.gauss(0, 0.2)})

def sem(values):
    return st.stdev(values) / len(values) ** 0.5

unit = {}
for r in rows:
    unit.setdefault((r["well"], r["arm"]), []).append(r["value"])
unit_means = [{"arm": arm, "value": st.mean(vals)} for (_, arm), vals in unit.items()]

print("rows:", len(rows), "| independent units:", len(unit))
print("naive SE:", round(sem([r["value"] for r in rows if r["arm"] == "treated"]), 3),
      "| unit-level SE:", round(sem([u["value"] for u in unit_means if u["arm"] == "treated"]), 3))  # about 2x larger''')],
    "experiments/plan-power-before-collecting": [("python", '''from math import ceil, sqrt
from statistics import NormalDist

def sample_size_per_arm(p1: float, p2: float, alpha: float = 0.05, power: float = 0.80) -> int:
    z_a = NormalDist().inv_cdf(1 - alpha / 2)
    z_b = NormalDist().inv_cdf(power)
    pbar = (p1 + p2) / 2
    num = (z_a * sqrt(2 * pbar * (1 - pbar)) + z_b * sqrt(p1 * (1 - p1) + p2 * (1 - p2))) ** 2
    return ceil(num / (p1 - p2) ** 2)

print(sample_size_per_arm(0.10, 0.12))  # baseline 10% vs target 12% -> 3841 per arm
print(sample_size_per_arm(0.10, 0.15))  # a 5-point lift needs far fewer''')],
    "inference/report-estimate-with-margin": [("python", '''from math import sqrt
from statistics import NormalDist

def wilson_interval(successes: int, n: int, confidence: float = 0.95) -> tuple[float, float]:
    z = NormalDist().inv_cdf(1 - (1 - confidence) / 2)
    p = successes / n
    denom = 1 + z * z / n
    centre = (p + z * z / (2 * n)) / denom
    half = z * sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / denom
    return round(centre - half, 4), round(centre + half, 4)

s, n = 53, 100
lo, hi = wilson_interval(s, n)
print(f"{s}/{n} = {s/n:.2f} (95% CI {lo:.2f}-{hi:.2f})")  # 0.53 (0.43-0.62)''')],
}
for g in GUIDES:
    if g["id"] in FIXES:
        g["code"] = FIXES[g["id"]]
