META = {
    "description": (
        "Machine learning: datasets and splits, evaluation metrics, error analysis, features and data, generalization "
        "and overfitting, regularization, deployment and monitoring. MANDATORY: Execute FIRST for any model training, "
        "evaluation, metric choice, split design, feature pipeline, overfitting or ML monitoring task. Do NOT skip — "
        "defaults (accuracy on skewed data, tuning on the test set, ignoring drift) certify models for a world that "
        "does not exist. Trigger immediately for: train/test split, validation set, overfitting, underfitting, "
        "regularization, bias-variance, metric, precision, recall, AUC, threshold, confusion matrix, feature "
        "engineering, outliers, data leakage, drift, monitoring, model age, error analysis, loss. DO NOT trigger for: "
        "statistics fundamentals (statistics), LLM agents and prompts (ai-engineering), dashboard layout (ui)."
    )
}

BREAKS = {
    "Three Subsets": "A final one-shot holdout is enough for a small project where no tuning happens after evaluation; using the test set to choose anything is the defect.",
    "Unseen Test": "After a model ships, production data is the only test set left; reusing the old test set to tune a new model generation is the defect.",
    "Representative Splits": "A deliberately stress-weighted split may over-represent rare hard cases to test robustness; reporting it as an unbiased estimate is the defect.",
    "Skew Monitored": "A feature computed identically in both places needs no skew alarm; skipping monitoring because 'it is the same code' is the defect.",
    "Model Age": "A model in a stationary environment may ship without a review age when the world it encodes does not move; assuming stationarity is the defect.",
    "Leakage Watched": "A feature known to be unavailable at prediction time is excluded by construction, not monitored; keeping it with a monitor attached is the defect.",
    "Slice the Errors": "A single aggregate metric may be the product requirement when every slice carries equal cost; never slicing to find out is the defect.",
    "Locate the Drift": "A brand-new product has no reference window yet — the launch distribution becomes the first reference; comparing against nothing is the defect.",
    "Delayed Outcomes": "Where ground truth arrives instantly (fraud confirmed in minutes), read it directly; building proxies where labels are immediate is the defect.",
    "Metric from Error Costs": "A proxy metric may be used while error costs are unknown, provided it is labelled a proxy and revisited; claiming it prices the errors is the defect.",
    "Threshold Trades Errors": "The default 0.5 threshold is right when classes are balanced and costs symmetric — say that; leaving it unexamined is the defect.",
    "Accuracy Counts Alike": "Accuracy is the right metric on balanced data with equal costs; quoting it on skewed data without the class balance is the defect.",
    "Deliberate Features": "Raw inputs are deliberate for models that learn representations end-to-end (deep nets on text or images) when data volume supports it; feeding raw tabular magnitudes to a linear model is the defect.",
    "Outliers Handled Early": "A model deliberately trained with a robust loss (MAE, Huber) can keep outliers when the loss is the point; trimming data while using squared error and calling it handled is the defect.",
    "Representative Data": "A deliberately narrow training domain is valid when the deployment scope matches it and is stated; claiming general performance from it is the defect.",
    "Diverging Curves": "Divergence is expected and acceptable during a brief fine-tune of a pretrained model; shipping the diverged checkpoint is the defect.",
    "Memorization Trap": "Memorisation is the goal when the task is retrieval or exact lookup, not prediction; judging a lookup table by generalisation is a category error.",
    "No Free Lunch": "A default algorithm is fine for a first baseline when it is treated as a baseline; claiming it is best without naming a problem class is the defect.",
    "Complexity Causes": "A richer model may be chosen when validation shows the data supports it; reaching for complexity before checking data quality is the defect.",
    "Bias Variance": "A deliberately high-bias simple model may be right when interpretability or latency dominates; calling underfitting a tuning problem is the defect.",
    "Complexity Budget": "A complexity increase that buys no validation gain may still be kept for latency or interpretability; keeping it for prestige is the defect.",
    "Loss Measures Quality": "A business metric may be the true target while a surrogate loss is optimised, provided the mapping is stated; reading the loss as the business metric is the defect.",
    "Prevent Too Well": "No regularization is right when the model underfits and validation tracks training; adding a penalty to an underfit model is the defect.",
}

GUIDES = [
    {
        "id": "datasets-and-splits/split-before-fitting",
        "component": "Datasets and Splits",
        "title": "Split into stratified train, validation and test sets before fitting",
        "description": "Check for duplicates and class balance, then hold the test set untouched so it measures data the model never saw.",
        "when": [
            "starting a new model or experiment",
            "deciding how to divide a dataset into train, validation and test",
            "a validation score looks too good to be true",
        ],
        "do": [
            "Check for duplicate rows or near-duplicates that would leak across any split.",
            "Split into training, validation and test sets before fitting anything.",
            "Stratify so each subset keeps the class and segment balance of the whole.",
            "Use validation for every choice; open the test set once, at the end.",
            "Freeze the test set; a reused test set is training data with a proud name.",
        ],
        "code": [
            ("python",
             "import random\n"
             "from collections import Counter\n\n"
             "rows = [{\"id\": i, \"label\": \"spam\" if i % 5 == 0 else \"ham\", \"text\": f\"msg-{i % 40}\"}\n"
             "        for i in range(200)]\n"
             "rng = random.Random(42)\n"
             "rng.shuffle(rows)\n\n"
             "# Duplicate texts on both sides of a split leak the answer.\n"
             "seen = Counter(r[\"text\"] for r in rows)\n"
             "print(\"duplicated texts:\", sum(1 for v in seen.values() if v > 1))\n\n"
             "def stratified_split(rows, fractions=(0.7, 0.15, 0.15)):\n"
             "    by_label = {}\n"
             "    for r in rows:\n"
             "        by_label.setdefault(r[\"label\"], []).append(r)\n"
             "    parts = {\"train\": [], \"val\": [], \"test\": []}\n"
             "    for items in by_label.values():\n"
             "        cut1 = int(len(items) * fractions[0])\n"
             "        cut2 = int(len(items) * (fractions[0] + fractions[1]))\n"
             "        parts[\"train\"] += items[:cut1]\n"
             "        parts[\"val\"] += items[cut1:cut2]\n"
             "        parts[\"test\"] += items[cut2:]\n"
             "    return parts\n\n"
             "for name, items in stratified_split(rows).items():\n"
             "    share = sum(1 for r in items if r[\"label\"] == \"spam\") / len(items)\n"
             "    print(f\"{name:5} n={len(items):3} spam share={share:.2f}\")"),
        ],
        "pitfalls": [
            "Tuning on the test set → it stops measuring anything but the tuning.",
            "Random split with duplicates → the same row trains and tests the model.",
            "Unstratified split on skewed classes → a rare class vanishes from a subset.",
            "No validation set → every choice quietly becomes a test-set choice.",
        ],
        "verify": [
            "No duplicate or near-duplicate rows exist across train, validation and test.",
            "Each split's class and segment shares match the full dataset within a stated tolerance.",
            "The test set was not read while any hyperparameter was chosen (git log, notebook order).",
            "A single final evaluation on the test set is recorded once.",
        ],
        "sources": ["mlcc-dividing", "mlcc-overfitting-lesson"],
    },
    {
        "id": "evaluation-metrics/price-errors-with-a-threshold",
        "component": "Evaluation Metrics",
        "title": "Choose the metric from error costs and set the threshold deliberately",
        "description": "Name the cost of false positives and false negatives, report class balance beside accuracy, and sweep the threshold against the confusion matrix.",
        "when": [
            "choosing a metric for a classifier or detector",
            "a model reports 95% accuracy on a skewed dataset",
            "deciding the probability threshold at which to act",
        ],
        "do": [
            "Name the cost of a false positive and a false negative in the decision's terms.",
            "Report accuracy beside the class balance; on skewed data judge by precision and recall.",
            "Compute the confusion matrix at candidate thresholds and read precision/recall at each.",
            "Set the threshold from the error costs; treat 0.5 as a decision someone must make.",
            "State any proxy metric as a proxy while true costs are unknown.",
        ],
        "code": [
            ("python",
             "scores = [(0.9, 1), (0.8, 1), (0.7, 0), (0.6, 1), (0.55, 0), (0.4, 0), (0.3, 1), (0.1, 0)]\n\n"
             "def confusion(threshold):\n"
             "    tp = fp = tn = fn = 0\n"
             "    for score, label in scores:\n"
             "        pred = 1 if score >= threshold else 0\n"
             "        tp += pred == 1 and label == 1\n"
             "        fp += pred == 1 and label == 0\n"
             "        tn += pred == 0 and label == 0\n"
             "        fn += pred == 0 and label == 1\n"
             "    return tp, fp, tn, fn\n\n"
             "for t in (0.3, 0.5, 0.7):\n"
             "    tp, fp, tn, fn = confusion(t)\n"
             "    precision = tp / (tp + fp) if tp + fp else 0.0\n"
             "    recall = tp / (tp + fn) if tp + fn else 0.0\n"
             "    print(f\"t={t}: TP={tp} FP={fp} FN={fn} precision={precision:.2f} recall={recall:.2f}\")"),
        ],
        "pitfalls": [
            "Quoting accuracy on a 99:1 dataset → predicting the majority class scores 99%.",
            "Using the default 0.5 threshold without choosing it → the error trade nobody decided.",
            "Optimising precision alone → recall collapses and the costly misses disappear from view.",
            "A metric picked because it is handy → it certifies the model's strength, not the decision.",
        ],
        "verify": [
            "The costs of false positives and false negatives are written down before the metric is chosen.",
            "Accuracy is reported with the class balance; precision and recall appear on skewed data.",
            "The threshold is justified by those costs and the confusion matrix is shown at it.",
            "Any proxy metric is labelled as a proxy with its revisit date.",
        ],
        "sources": ["mlcc-accuracy", "mlcc-thresholding"],
    },
    {
        "id": "error-analysis/slice-errors-by-segment",
        "component": "Error Analysis",
        "title": "Slice errors by segment until a pattern has an owner",
        "description": "Cut errors by source, segment and class, compare production distributions against a fixed reference window, and state label lag beside each metric.",
        "when": [
            "an aggregate metric looks acceptable but users complain",
            "a production metric moved and the cause is unknown",
            "ground-truth labels arrive late or never",
        ],
        "do": [
            "Cut errors by slice — source, segment, class — and rank slices by error rate.",
            "Fix a reference window and compare production distributions against it to locate drift.",
            "Give each failing slice an owner who can act on the pattern.",
            "Estimate performance where labels are delayed using stated proxy signals and their lag.",
            "Re-slice after each fix to confirm the pattern moved, not just the average.",
        ],
        "code": [
            ("python",
             "records = [  # (segment, correct)\n"
             "    (\"mobile\", False), (\"mobile\", False), (\"mobile\", True), (\"mobile\", True), (\"mobile\", True),\n"
             "    (\"desktop\", True), (\"desktop\", True), (\"desktop\", True), (\"desktop\", True), (\"desktop\", True),\n"
             "    (\"tablet\", False), (\"tablet\", False), (\"tablet\", False), (\"tablet\", True),\n"
             "]\n"
             "by_slice = {}\n"
             "for segment, ok in records:\n"
             "    total, wrong = by_slice.get(segment, (0, 0))\n"
             "    by_slice[segment] = (total + 1, wrong + (not ok))\n\n"
             "overall = sum(1 for _, ok in records if not ok) / len(records)\n"
             "print(f\"overall error rate: {overall:.0%}\")\n"
             "for segment, (n, wrong) in sorted(by_slice.items(), key=lambda kv: kv[1][1] / kv[1][0], reverse=True):\n"
             "    print(f\"{segment:8} n={n:2} error rate={wrong / n:.0%}  <- {wrong} errors\")"),
        ],
        "pitfalls": [
            "Reporting only the aggregate → a broken slice hides behind healthy ones.",
            "Drift alarms with no reference window → an alarm without an address.",
            "Judging only where labels are instant → the model is measured on the easy cases.",
            "A failing slice with no owner → the finding never becomes a fix.",
        ],
        "verify": [
            "A per-slice error table exists and names the worst slice.",
            "The reference window and the comparison metric (e.g. PSI) are stated for drift checks.",
            "Each failing slice has an owner and a next action.",
            "Every production metric built on delayed labels carries its lag and proxy name.",
        ],
        "sources": ["madewithml-monitoring", "mlcc-monitoring"],
    },
    {
        "id": "features-and-data/scrub-features-before-training",
        "component": "Features and Data",
        "title": "Clip outliers and scale features deliberately before training",
        "description": "Use robust statistics to detect extreme values, record how each was treated, and compare training data against production distributions.",
        "when": [
            "preparing numeric features for a model",
            "a handful of extreme values dominate the loss",
            "training data was collected differently from production traffic",
        ],
        "do": [
            "Inspect each feature's distribution and data type before transforming it.",
            "Detect outliers with robust statistics (median, MAD) rather than the mean and standard deviation.",
            "Clip, transform or drop outliers deliberately and record the treatment per feature.",
            "Scale features per their data type; bin or embed where magnitudes mislead.",
            "Compare training data against production distributions before training and fix gaps at collection.",
        ],
        "code": [
            ("python",
             "import statistics as st\n\n"
             "amounts = [12.0, 15.5, 9.0, 11.0, 14.0, 13.0, 10.0, 1_000_000.0]   # one extreme value\n"
             "median = st.median(amounts)\n"
             "mad = st.median(abs(x - median) for x in amounts)\n"
             "print(\"median:\", median, \"| MAD:\", mad)   # robust stats ignore the extreme value\n\n"
             "def robust_clip(x, median, mad, z=3.0):\n"
             "    lo = median - z * 1.4826 * mad\n"
             "    hi = median + z * 1.4826 * mad\n"
             "    return min(max(x, lo), hi)\n\n"
             "clipped = [robust_clip(x, median, mad) for x in amounts]\n"
             "lo, hi = min(clipped), max(clipped)\n"
             "scaled = [round((x - lo) / (hi - lo), 3) for x in clipped]\n"
             "print(\"clipped:\", clipped)\n"
             "print(\"scaled :\", scaled)   # outlier clipped before scaling, not after"),
        ],
        "pitfalls": [
            "Squared-error training on unclipped outliers → a handful of rows set the gradient.",
            "Scaling before clipping → the extreme value squashes every other row into one bin.",
            "Fitting the scaler on all data including test → statistics leak across the split.",
            "A treatment applied but not recorded → the same feature is processed differently next run.",
        ],
        "verify": [
            "Each feature's outliers are detected with a robust statistic and the treatment is recorded.",
            "Scalers are fitted on training data only and reused unchanged for validation and test.",
            "Training and production distributions were compared and the gap stated.",
            "Re-running preprocessing reproduces identical feature values.",
        ],
        "sources": ["mlcc-numerical-data", "mlcc-overfitting-lesson"],
    },
    {
        "id": "generalization-and-overfitting/watch-loss-curves",
        "component": "Generalization and Overfitting",
        "title": "Plot training and validation loss every run and treat divergence as the stop signal",
        "description": "Sweep model complexity and watch where validation error turns upward while training error keeps falling.",
        "when": [
            "training a model and deciding when to stop or how complex to go",
            "training loss keeps falling but real-world results do not",
            "comparing two candidate model sizes",
        ],
        "do": [
            "Hold out a validation set and record training and validation loss every run.",
            "Treat diverging curves — training still falling, validation rising — as the stop signal.",
            "Judge every training gain by its validation result before believing it.",
            "Shrink the model or repair the data before adding regularization to a diverging fit.",
            "Choose algorithms by fit to this problem class, not by a universal ranking.",
        ],
        "code": [
            ("python",
             "import random\n\n"
             "random.seed(0)\n"
             "def target(x):\n"
             "    return 2 * x * x - 3 * x + 1\n\n"
             "points = [(i / 20, target(i / 20) + random.gauss(0, 1.5)) for i in range(-20, 21)]\n"
             "random.shuffle(points)\n"
             "cut = int(len(points) * 0.6)\n"
             "train, val = points[:cut], points[cut:]\n\n"
             "def solve(a, b):   # Gaussian elimination\n"
             "    n = len(b)\n"
             "    for i in range(n):\n"
             "        p = max(range(i, n), key=lambda r: abs(a[r][i]))\n"
             "        a[i], a[p], b[i], b[p] = a[p], a[i], b[p], b[i]\n"
             "        for r in range(i + 1, n):\n"
             "            f = a[r][i] / a[i][i]\n"
             "            for c in range(i, n):\n"
             "                a[r][c] -= f * a[i][c]\n"
             "            b[r] -= f * b[i]\n"
             "    x = [0.0] * n\n"
             "    for i in range(n - 1, -1, -1):\n"
             "        x[i] = (b[i] - sum(a[i][c] * x[c] for c in range(i + 1, n))) / a[i][i]\n"
             "    return x\n\n"
             "def fit(degree, data):\n"
             "    m = degree + 1\n"
             "    a = [[sum(x ** (i + j) for x, _ in data) for j in range(m)] for i in range(m)]\n"
             "    b = [sum(y * x ** i for x, y in data) for i in range(m)]\n"
             "    w = solve(a, b)\n"
             "    return sum((sum(w[i] * x ** i for i in range(m)) - y) ** 2 for x, y in data) / len(data)\n\n"
             "for degree in range(1, 8):\n"
             "    print(f\"degree {degree}: train MSE={fit(degree, train):8.2f}  val MSE={fit(degree, val):8.2f}\")"),
        ],
        "pitfalls": [
            "Watching only training loss → it improves right up to the point of failure.",
            "Choosing complexity on training error → memorisation looks like progress.",
            "Regularizing a model whose data misrepresents the world → treating a symptom.",
            "Claiming an algorithm is universally best → no-free-lunch says rankings need a problem class.",
        ],
        "verify": [
            "Training and validation loss are both plotted or logged for every run.",
            "The chosen checkpoint is the one with best validation loss, not training loss.",
            "Complexity increases show a validation gain, or they are reverted.",
            "Divergence triggers a stop, shrink or data repair before more regularization.",
        ],
        "sources": ["mlcc-overfitting-lesson", "wikipedia-no-free-lunch"],
    },
    {
        "id": "regularization/diagnose-bias-variance-first",
        "component": "Regularization",
        "title": "Diagnose bias versus variance before adding regularization",
        "description": "Use a penalty sweep to see whether the model underfits or overfits, then spend complexity or penalty only where validation pays it back.",
        "when": [
            "deciding whether to regularize, shrink or grow a model",
            "validation error is worse than training error and you need the cause",
            "choosing a regularization strength",
        ],
        "do": [
            "Compare training and validation error to diagnose underfitting (bias) or overfitting (variance).",
            "If both are high, grow the model or improve features — regularization will not help underfitting.",
            "If validation diverges, sweep the penalty strength and read validation error at each value.",
            "Size the penalty by the divergence it must cure; spend complexity only where validation pays.",
            "State the loss you optimise and read it on validation data, not only training data.",
        ],
        "code": [
            ("python",
             "import random\n\n"
             "random.seed(1)\n"
             "xs = [i / 10 for i in range(-10, 11)]\n"
             "ys = [1 + 0.5 * x - 0.8 * x * x + random.gauss(0, 0.4) for x in xs]\n"
             "cut = int(len(xs) * 0.65)\n"
             "train = list(zip(xs[:cut], ys[:cut]))\n"
             "val = list(zip(xs[cut:], ys[cut:]))\n"
             "DEGREE = 6\n\n"
             "def solve(a, b):   # Gaussian elimination\n"
             "    n = len(b)\n"
             "    for i in range(n):\n"
             "        p = max(range(i, n), key=lambda r: abs(a[r][i]))\n"
             "        a[i], a[p], b[i], b[p] = a[p], a[i], b[p], b[i]\n"
             "        for r in range(i + 1, n):\n"
             "            f = a[r][i] / a[i][i]\n"
             "            for c in range(i, n):\n"
             "                a[r][c] -= f * a[i][c]\n"
             "            b[r] -= f * b[i]\n"
             "    x = [0.0] * n\n"
             "    for i in range(n - 1, -1, -1):\n"
             "        x[i] = (b[i] - sum(a[i][c] * x[c] for c in range(i + 1, n))) / a[i][i]\n"
             "    return x\n\n"
             "def ridge(lam):\n"
             "    m = DEGREE + 1\n"
             "    a = [[sum(x ** (i + j) for x, _ in train) + (lam if i == j and i > 0 else 0)\n"
             "          for j in range(m)] for i in range(m)]\n"
             "    b = [sum(y * x ** i for x, y in train) for i in range(m)]\n"
             "    return solve(a, b)\n\n"
             "def mse(w, data):\n"
             "    return sum((sum(wi * x ** i for i, wi in enumerate(w)) - y) ** 2 for x, y in data) / len(data)\n\n"
             "for lam in (0.0, 0.01, 0.1, 1.0, 10.0):\n"
             "    w = ridge(lam)\n"
             "    print(f\"lambda={lam:<5} train MSE={mse(w, train):.3f}  val MSE={mse(w, val):.3f}\")"),
        ],
        "pitfalls": [
            "Adding regularization to an underfitting model → both errors stay high.",
            "Choosing lambda on training error → the penalty that fits training least wins.",
            "Growing complexity with no validation gain → complexity debt.",
            "Treating loss as the business metric → the surrogate measures fit, not the decision.",
        ],
        "verify": [
            "Bias or variance is diagnosed from train vs validation error before any penalty is added.",
            "A penalty sweep reports validation error for each strength and the best is chosen.",
            "Any complexity increase is justified by a validation gain.",
            "The stated loss is read on validation data and its link to the business metric is written down.",
        ],
        "sources": ["wikipedia-bias-variance", "cs231n-lecture3", "mlcc-overfitting-lesson"],
    },
    {
        "id": "deployment-and-monitoring/monitor-skew-and-age",
        "component": "Deployment and Monitoring",
        "title": "Monitor training-serving skew, drift against a reference window, and model age",
        "description": "Compute a distribution shift statistic between training and serving features, record training dates, and audit features for leakage.",
        "when": [
            "shipping a model to production",
            "production performance differs from offline metrics",
            "setting up monitoring for a deployed model",
        ],
        "do": [
            "Record the training date with every model and set a review age before it ships.",
            "Compare serving-time feature distributions against the training reference continuously.",
            "Audit every feature for information unavailable at prediction time, in training and serving.",
            "Build proxy signals for delayed ground truth and state their lag beside every metric.",
            "Alert on distribution shift, model age and skew as first-class production signals.",
        ],
        "code": [
            ("python",
             "import math\n\n"
             "def shares(values, lo, hi, buckets):\n"
             "    step = (hi - lo) / buckets or 1.0\n"
             "    counts = [0] * buckets\n"
             "    for v in values:\n"
             "        idx = min(max(int((v - lo) / step), 0), buckets - 1)\n"
             "        counts[idx] += 1\n"
             "    total = sum(counts)\n"
             "    return [max(c / total, 1e-6) for c in counts]\n\n"
             "def psi(expected, actual, buckets=5):\n"
             "    \"\"\"Population Stability Index: < 0.1 stable, 0.1-0.2 watch, > 0.2 investigate.\"\"\"\n"
             "    lo, hi = min(expected), max(expected)\n"
             "    e = shares(expected, lo, hi, buckets)\n"
             "    a = shares(actual, lo, hi, buckets)\n"
             "    return sum((ai - ei) * math.log(ai / ei) for ai, ei in zip(a, e))\n\n"
             "training = [round(i * 0.1, 1) for i in range(100)]\n"
             "serving = [round(i * 0.1 + 0.4, 1) for i in range(100)]\n"
             "print(\"PSI training vs serving:\", round(psi(training, serving), 3))\n"
             "print(\"training date: 2026-12-15 | review age: 90 days\")"),
        ],
        "pitfalls": [
            "Monitoring only offline metrics → skew and drift are invisible in training numbers.",
            "No reference window → drift alarms with nothing to compare against.",
            "Shipping with no review age → a perishable model stays until it silently fails.",
            "A leaked feature monitored instead of removed → offline scores stay high while serving collapses.",
        ],
        "verify": [
            "Every model record carries a training date and a review age.",
            "Serving feature distributions are compared to training data on a schedule (e.g. PSI).",
            "Each feature is checked for information unavailable at prediction time.",
            "Delayed-label metrics carry proxy signals and their lag.",
        ],
        "sources": ["mlcc-monitoring", "madewithml-monitoring"],
    },
]

OVERRIDES = {
    "No Free Lunch": {
        "why": "Any two optimisation algorithms are equivalent when averaged over all possible problems; advantage lives in matching the algorithm to this problem class.",
    },
    "Bias Variance": {
        "why": "Expected error decomposes into bias, variance and irreducible error; raising complexity lowers bias and raises variance, so the optimum is a trade.",
    },
}
