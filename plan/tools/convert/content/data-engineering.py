META = {
    "description": (
        "Data engineering: ingestion, batch and streaming, orchestration, transformation and modeling, data contracts, "
        "data quality, idempotent backfills, warehouse grain and history. MANDATORY: Execute FIRST for any pipeline, "
        "ETL/ELT, dbt model, backfill, warehouse table, data contract or data-quality task. Do NOT skip — defaults "
        "(append on retry, full refresh by default, undeclared schemas, overwriting history) turn one retry into "
        "duplicate rows and one schema change into a broken dashboard. Trigger immediately for: pipeline, ETL, ELT, "
        "dbt, Airflow, Dagster, Prefect, Spark, Beam, backfill, idempotent, incremental, batch, streaming, checkpoint, "
        "warehouse, grain, slowly changing dimension, snapshot, data contract, schema, freshness, assertion, data "
        "quality, lineage, window function, orchestration. DO NOT trigger for: query-plan tuning (database), ML "
        "monitoring (machine-learning), API pagination (backend)."
    )
}

OVERRIDES = {
    "Bounded Backfill": {
        "law": "A backfill is bounded: it names the date range and partitions it processes and touches nothing outside it.",
        "why": "An unbounded backfill over the whole history competes with production, breaks SLAs and cannot be resumed if it fails halfway.",
        "do": "Scope every backfill to an explicit start and end and run it in partition-sized chunks that can resume.",
        "break": "A small table may be fully rebuilt in one bounded run when it fits a single chunk; an unbounded rebuild of a large history in production is the defect.",
        "src": ["dbt-incremental"],
    },
}

BREAKS = {
    "Rerun Safe": "A one-shot exploratory load into a scratch table may append when the table is dropped first; appending to a production table on retry is the defect.",
    "Processed Window": "A full refresh deliberately ignores the processed window when it rebuilds everything as the recovery path; an incremental load that forgets its window is the defect.",
    "Bounded Means Done": "A bounded batch job may checkpoint too, for resumability; an unbounded job that claims to be 'done' is the defect.",
    "Incremental by Default": "A small lookup table may be fully refreshed every run when a full scan is cheaper than change tracking; defaulting a large history to full refresh is the defect.",
    "Same Shape": "A genuinely different processing model (e.g. windowed aggregation over infinite streams) may justify a separate shape when logic cannot be shared; duplicating logic for convenience is the defect.",
    "Declared Schema": "A schema-less landing zone may accept raw JSON before a declared staging model; letting downstream models read the undeclared landing table is the defect.",
    "Assertions at the Boundary": "A cheap structural check may run at the boundary while expensive semantic checks run after staging — both before consumers; checks only after consumption are the defect.",
    "Freshness in the Contract": "A historical archive or a slowly changing source may carry a long freshness threshold in the declaration; leaving freshness to prose is the defect.",
    "Assertions Every Run": "A one-off migration may run extra assertions only during the migration window; skipping standing assertions on normal runs is the defect.",
    "Fail Before Consumers": "A soft-fail warning is acceptable for low-severity checks explicitly marked non-blocking; publishing data past a failed blocking assertion is the defect.",
    "Stored Type Integrity": "A text column that is genuinely an identifier (postal code, phone) stays text; storing a numeric quantity as text is the defect.",
    "Declared Sources": "A direct read may be acceptable for a one-off investigation outside the pipeline; a production model reading a source system directly is the defect.",
    "Bound Declared": "An input may be treated as bounded when the caller supplies a finite snapshot and records that; leaving the bound unstated is the defect.",
    "Freshness Visible": "A source with no freshness expectation (static reference data) declares an infinite threshold; loading stale time-series data silently is the defect.",
    "Declared Schedules": "A manual trigger may be the declared schedule for pipelines that must not run automatically; a cron table hidden on one machine is the defect.",
    "Explicit Graph": "A sensor or event trigger may start a pipeline outside the graph when the trigger is declared as an input; waiting on an undeclared file is the defect.",
    "Materialized Assets": "A pure intermediate step may stay in memory when it is not a named asset and nothing downstream depends on it; hiding a shared output in job memory is the defect.",
    "Models as Queries": "A custom imperative step (e.g. model training or an API call) may be a job when its output is materialized as a declared asset; hidden writes around models are the defect.",
    "Lineage by Reference": "A dynamic table name may be needed for multi-tenant sharding when a declared macro generates the reference; copied literals are the defect.",
    "Window Shape": "A plain aggregate over the whole table may omit a frame clause when the whole-table window is the obvious intent; leaving partition or order unstated is the defect.",
    "Grain Declared": "A staging view may pass rows through without a grain declaration when it does not claim to be a table; joining it as if it had a grain is the defect.",
    "History Preserved": "A high-churn append-only log or a scratch table may overwrite state when history is kept elsewhere and declared; silently overwriting a status dimension is the defect.",
    "Stored Types Are Real": "Identifiers that look numeric (ZIP codes, phone numbers) are legitimately text; storing measures as text is the defect.",
}

GUIDES = [
    {
        "id": "backfills-and-idempotency/rerun-safe-load",
        "component": "Backfills and Idempotency",
        "title": "Make every load rerun-safe with a key and an upsert",
        "description": "Key rows on a natural key and merge or replace on rerun, with an explicit processed window and bounded backfill chunks.",
        "when": [
            "writing a load that may be retried after a failure",
            "a backfill or rerun produced duplicate rows",
            "designing an incremental model",
        ],
        "do": [
            "Key every load on a natural key so a rerun can merge or replace its rows.",
            "Never append blindly to a production table; use upsert or partition replace.",
            "Track the processed window per source and resume from it after failure.",
            "Scope a backfill to an explicit date range and run it in resumable chunks.",
            "Verify a second identical run leaves row counts and totals unchanged.",
        ],
        "code": [
            ("python",
             "import sqlite3\n\n"
             "db = sqlite3.connect(\":memory:\")\n"
             "db.execute(\"CREATE TABLE orders (id TEXT PRIMARY KEY, amount REAL, updated_at TEXT)\")\n\n"
             "def load(rows):\n"
             "    \"\"\"Rerun-safe: upsert on the natural key, never blind append.\"\"\"\n"
             "    db.executemany(\n"
             "        \"INSERT INTO orders (id, amount, updated_at) VALUES (?, ?, ?) \"\n"
             "        \"ON CONFLICT(id) DO UPDATE SET amount = excluded.amount, updated_at = excluded.updated_at\",\n"
             "        rows,\n"
             "    )\n"
             "    db.commit()\n\n"
             "batch = [(\"o-1\", 10.0, \"2026-12-15\"), (\"o-2\", 7.5, \"2026-12-15\")]\n"
             "load(batch)\n"
             "first = db.execute(\"SELECT COUNT(*), SUM(amount) FROM orders\").fetchone()\n"
             "load(batch)   # the retry\n"
             "second = db.execute(\"SELECT COUNT(*), SUM(amount) FROM orders\").fetchone()\n"
             "print(\"after first run:\", first, \"| after rerun:\", second)"),
        ],
        "pitfalls": [
            "Blind append on retry → every failure doubles the rows it loaded.",
            "No processed window → recovery reprocesses everything or skips unnamed data.",
            "Unbounded backfill → competes with production and cannot resume halfway.",
            "Upsert without a unique key → duplicates still land beside the originals.",
        ],
        "verify": [
            "Running the same load twice leaves COUNT(*) and the totals identical.",
            "The processed window is stored per source and read on the next run.",
            "A backfill command names its start and end dates.",
            "A failed chunk can be re-run without touching earlier chunks.",
        ],
        "sources": ["dbt-incremental"],
    },
    {
        "id": "batch-and-streaming/state-the-completion-rule",
        "component": "Batch and Streaming",
        "title": "State every pipeline's completion rule and keep one pipeline shape",
        "description": "Bounded pipelines declare when they are done; unbounded ones checkpoint; both share one pipeline shape over different input bounds.",
        "when": [
            "designing a pipeline and deciding how it ends",
            "a pipeline sits quiet and nobody knows if it is done or stuck",
            "adding a streaming version of an existing batch pipeline",
        ],
        "do": [
            "Classify every input as bounded or unbounded before reading it.",
            "State the completion rule: a final answer for bounded, continuous running with checkpoints for unbounded.",
            "Make the incremental path the default and keep full refresh as the recovery path.",
            "Share one pipeline shape between batch and streaming; switch the input bound, not the logic.",
            "Record the bound and checkpoint with every load.",
        ],
        "code": [
            ("python",
             "# Bounded input: the pipeline can say when it is done.\n"
             "def run_bounded(rows, batch_size=100):\n"
             "    processed = 0\n"
             "    for i in range(0, len(rows), batch_size):\n"
             "        processed += len(rows[i:i + batch_size])\n"
             "    return {\"done\": processed == len(rows), \"processed\": processed}\n\n"
             "# Unbounded input: checkpoints instead of an end.\n"
             "def run_unbounded(stream, every=100, stop_after=230):\n"
             "    checkpoint = 0\n"
             "    for n, _ in enumerate(stream, 1):\n"
             "        if n % every == 0:\n"
             "            checkpoint = n\n"
             "        if n >= stop_after:\n"
             "            break\n"
             "    return {\"done\": False, \"checkpoint\": checkpoint}\n\n"
             "print(run_bounded(list(range(250))))\n"
             "print(run_unbounded(iter(range(10 ** 9))))"),
        ],
        "pitfalls": [
            "No completion rule → quiet looks like done until someone checks.",
            "Full refresh as the default → cost grows with history on every run.",
            "Two shapes for one logical pipeline → the streaming copy drifts untested.",
            "Unbounded input without checkpoints → a restart loses all progress.",
        ],
        "verify": [
            "Every input is labelled bounded or unbounded in the pipeline definition.",
            "The bounded run reports done with the processed count; the unbounded run reports its last checkpoint.",
            "The incremental path is the default and the full refresh path is documented.",
            "Batch and streaming share the transformation logic (one function or model).",
        ],
        "sources": ["beam-batch-streaming", "beam-programming-guide"],
    },
    {
        "id": "data-contracts/declare-and-assert-at-the-boundary",
        "component": "Data Contracts",
        "title": "Declare the schema at the boundary and fail the load there",
        "description": "State columns, types and a freshness threshold where data enters, and assert them before any downstream model consumes it.",
        "when": [
            "a new external dataset enters the pipeline",
            "a schema change broke a downstream dashboard",
            "defining a source or model contract",
        ],
        "do": [
            "Declare columns and types at the boundary where data enters the pipeline.",
            "Assert shape and type invariants on arrival; fail the load, not the downstream model.",
            "Put the freshness threshold in the declaration and alert from it.",
            "Treat undeclared columns as nonexistent downstream.",
            "Version the contract and announce breaking changes to consumers.",
        ],
        "code": [
            ("python",
             "SCHEMA = {\"order_id\": str, \"amount\": float, \"created_at\": str}\n\n"
             "def check_contract(rows):\n"
             "    errors = []\n"
             "    for i, row in enumerate(rows):\n"
             "        missing = set(SCHEMA) - set(row)\n"
             "        if missing:\n"
             "            errors.append(f\"row {i}: missing {sorted(missing)}\")\n"
             "            continue\n"
             "        for col, typ in SCHEMA.items():\n"
             "            if not isinstance(row[col], typ):\n"
             "                errors.append(f\"row {i}: {col} is {type(row[col]).__name__}, expected {typ.__name__}\")\n"
             "    if errors:\n"
             "        raise ValueError(\"contract broken at the boundary: \" + \"; \".join(errors[:3]))\n"
             "    return True\n\n"
             "print(\"valid batch:\", check_contract([{\"order_id\": \"o-1\", \"amount\": 10.0, \"created_at\": \"2026-12-15\"}]))\n"
             "try:\n"
             "    check_contract([{\"order_id\": \"o-2\", \"amount\": \"10.0\", \"created_at\": \"2026-12-15\"}])\n"
             "except ValueError as e:\n"
             "    print(\"rejected:\", e)"),
        ],
        "pitfalls": [
            "Undeclared schema → discovered by consumers breaking.",
            "Checks after consumption → the violation has already propagated into derived tables.",
            "Freshness only in prose → no alarm and no owner when data goes stale.",
            "Accepting unknown columns silently → drift enters the warehouse unnoticed.",
        ],
        "verify": [
            "The boundary declares columns, types and a freshness threshold.",
            "A row with a wrong type fails the load before any downstream model runs.",
            "The freshness alert fires from the declared threshold.",
            "A schema change produces a version bump and a consumer notice.",
        ],
        "sources": ["dbt-sources", "dbt-data-tests"],
    },
    {
        "id": "data-quality-in-pipelines/assert-every-run",
        "component": "Data Quality in Pipelines",
        "title": "Run assertions on every run and quarantine before consumers",
        "description": "Assert invariants inside the pipeline, test stored types not displayed values, and gate promotion on green assertions.",
        "when": [
            "adding data-quality checks to a pipeline",
            "a column displays as numbers but aggregates wrongly",
            "deciding whether failing data may reach dashboards",
        ],
        "do": [
            "Assert invariants about results inside the pipeline, on every run.",
            "Test stored types, not displayed values: numbers must be stored as numbers.",
            "Gate promotion on green assertions; quarantine failing outputs instead of publishing.",
            "Mark low-severity checks non-blocking explicitly; blocking ones stop the load.",
            "Review assertions when the pipeline changes, as part of the change.",
        ],
        "code": [
            ("python",
             "def assert_quality(rows):\n"
             "    \"\"\"Invariants checked on every run; a failure stops the load before consumers.\"\"\"\n"
             "    failures = []\n"
             "    if not rows:\n"
             "        failures.append(\"empty result set\")\n"
             "    if any(r[\"amount\"] < 0 for r in rows):\n"
             "        failures.append(\"negative amount\")\n"
             "    ids = [r[\"order_id\"] for r in rows]\n"
             "    if len(ids) != len(set(ids)):\n"
             "        failures.append(\"duplicate order_id\")\n"
             "    if any(not isinstance(r[\"amount\"], (int, float)) for r in rows):\n"
             "        failures.append(\"amount stored as non-number\")\n"
             "    if failures:\n"
             "        raise AssertionError(\"; \".join(failures))\n"
             "    return len(rows)\n\n"
             "print(\"promoted rows:\", assert_quality([{\"order_id\": \"o-1\", \"amount\": 10.0}]))\n"
             "try:\n"
             "    assert_quality([{\"order_id\": \"o-1\", \"amount\": \"10.0\"}])\n"
             "except AssertionError as e:\n"
             "    print(\"quarantined:\", e)"),
        ],
        "pitfalls": [
            "A check run once before launch → guards the launch, not the data.",
            "Publishing past a failed assertion → dashboards trust bad data until someone notices.",
            "Testing displayed values only → numbers stored as text pass eyeballing and fail every aggregate.",
            "Every check blocking with no severity → one noisy check stops all delivery.",
        ],
        "verify": [
            "Assertions run on every pipeline run and their results are logged.",
            "A failed assertion stops promotion and the output is quarantined.",
            "Stored column types are tested (numbers as numbers, identifiers as text).",
            "Each check is marked blocking or non-blocking explicitly.",
        ],
        "sources": ["dbt-data-tests", "mode-sql-data-types"],
    },
    {
        "id": "ingestion/declare-sources-with-bound-and-freshness",
        "component": "Ingestion",
        "title": "Declare every source with an owner, a bound and a freshness threshold",
        "description": "Register external tables as declared sources, classify each input bounded or unbounded, and alert when loaded data exceeds its declared age.",
        "when": [
            "connecting a new external table or API to the pipeline",
            "a model reads a source system directly",
            "stale data reached a dashboard unnoticed",
        ],
        "do": [
            "Declare every external table or stream as a source with its owner.",
            "Classify each input as bounded or unbounded at read time and record it.",
            "Record loaded-at time per source and alert when age passes the declared threshold.",
            "Read external data only through the declaration, never mid-model.",
            "Review source declarations when ownership or upstream systems change.",
        ],
        "code": [
            ("python",
             "from datetime import datetime, timedelta, timezone\n\n"
             "SOURCES = {\n"
             "    \"orders_api\": {\"owner\": \"sales-eng\", \"bound\": \"unbounded\", \"max_age_minutes\": 15},\n"
             "    \"fx_rates\": {\"owner\": \"finance-data\", \"bound\": \"bounded\", \"max_age_minutes\": 24 * 60},\n"
             "}\n\n"
             "def check_freshness(name, loaded_at):\n"
             "    limit = timedelta(minutes=SOURCES[name][\"max_age_minutes\"])\n"
             "    age = datetime.now(timezone.utc) - loaded_at\n"
             "    status = \"fresh\" if age <= limit else \"STALE\"\n"
             "    return f\"{name}: loaded {age.total_seconds() / 60:.0f} min ago -> {status}\"\n\n"
             "now = datetime.now(timezone.utc)\n"
             "print(check_freshness(\"orders_api\", now - timedelta(minutes=5)))\n"
             "print(check_freshness(\"orders_api\", now - timedelta(minutes=40)))\n"
             "print(\"declared:\", {k: (v[\"owner\"], v[\"bound\"]) for k, v in SOURCES.items()})"),
        ],
        "pitfalls": [
            "Reading a source system directly in a model → lineage is hidden and breaks are a surprise.",
            "Unclassified input → nobody knows when the pipeline is done or what a rerun redoes.",
            "Stale data loaded silently → the failure surfaces as a wrong decision far downstream.",
            "No owner on a source → nobody to call when it changes or stops.",
        ],
        "verify": [
            "Every external table appears in the source declarations with an owner.",
            "Each input carries bounded or unbounded and loaded-at time.",
            "A source older than its declared threshold raises an alert.",
            "No model references a source table that is not declared.",
        ],
        "sources": ["dbt-sources", "beam-programming-guide"],
    },
    {
        "id": "orchestration/explicit-graph-with-materialized-assets",
        "component": "Orchestration",
        "title": "Declare the dependency graph and materialize every step's output as an asset",
        "description": "Keep schedule, retries and dependencies in the pipeline definition; each step names its upstream steps and writes a named asset.",
        "when": [
            "wiring a multi-step pipeline or DAG",
            "a step waits on a file or side effect to appear",
            "choosing what a pipeline step should persist",
        ],
        "do": [
            "Declare upstream steps for every step as an explicit graph the scheduler can see.",
            "Keep schedule, retries and timeouts in the pipeline definition the team reviews.",
            "Name every step's output as an asset and record its materialization.",
            "Never let a step wait on a side effect or an undeclared file.",
            "Derive the run order from the graph; a cycle fails at definition time.",
        ],
        "code": [
            ("python",
             "# Declared graph: every step names its upstream steps; the scheduler derives the order.\n"
             "GRAPH = {\n"
             "    \"raw_orders\": [],\n"
             "    \"stg_orders\": [\"raw_orders\"],\n"
             "    \"dim_customers\": [\"raw_orders\"],\n"
             "    \"fct_orders\": [\"stg_orders\", \"dim_customers\"],\n"
             "    \"daily_revenue\": [\"fct_orders\"],\n"
             "}\n\n"
             "def topo(graph):\n"
             "    order, done = [], set()\n"
             "    while len(order) < len(graph):\n"
             "        ready = [n for n, deps in graph.items() if n not in done and all(d in done for d in deps)]\n"
             "        if not ready:\n"
             "            raise ValueError(\"cycle in declared graph\")\n"
             "        for n in sorted(ready):\n"
             "            order.append(n)\n"
             "            done.add(n)\n"
             "    return order\n\n"
             "print(\"run order:\", \" -> \".join(topo(GRAPH)))"),
        ],
        "pitfalls": [
            "A schedule in someone's crontab → disappears with them and is never reviewed.",
            "A step polling for a file → order nobody declared and failures nobody can replay.",
            "Outputs only in job memory → downstream cannot tell what was produced or when.",
            "Hidden writes around the graph → lineage and reruns both break.",
        ],
        "verify": [
            "Every step lists its upstream steps and the graph has no cycle.",
            "Schedule, retries and timeouts live in the reviewed pipeline definition.",
            "Every step writes a named asset that appears in the run record.",
            "No step waits on a file or side effect that is not a declared asset.",
        ],
        "sources": ["prefect-flows", "dagster-assets"],
    },
    {
        "id": "transformation/state-the-window-shape",
        "component": "Transformation",
        "title": "Write transformations as models and name every window's partition and order",
        "description": "Save each transformation as a named query over referenced inputs and state the window shape of every aggregate.",
        "when": [
            "writing a SQL model with an aggregate or window function",
            "a metric total differs depending on who runs the query",
            "transformations live in scripts or notebooks",
        ],
        "do": [
            "Write each transformation as a named model selecting from its inputs by reference.",
            "State the window of every aggregate: whole table, partition, or running frame.",
            "Name the partition and ordering of every window calculation.",
            "Ban writes hidden in jobs around the model; the model is the transformation.",
            "Check that the same model produces the same result when re-run on the same inputs.",
        ],
        "code": [
            ("python",
             "rows = [  # (customer, day, amount)\n"
             "    (\"c1\", \"2026-12-13\", 10.0), (\"c1\", \"2026-12-14\", 5.0), (\"c1\", \"2026-12-15\", 7.0),\n"
             "    (\"c2\", \"2026-12-14\", 20.0), (\"c2\", \"2026-12-15\", 30.0),\n"
             "]\n\n"
             "def running_total(rows):\n"
             "    \"\"\"Window: partition by customer, order by day, frame = all rows up to the current one.\"\"\"\n"
             "    out, running = [], {}\n"
             "    for customer, day, amount in sorted(rows, key=lambda r: (r[0], r[1])):\n"
             "        running[customer] = running.get(customer, 0.0) + amount\n"
             "        out.append((customer, day, amount, running[customer]))\n"
             "    return out\n\n"
             "for customer, day, amount, total in running_total(rows):\n"
             "    print(f\"{customer} {day} amount={amount:5.1f} running_total={total:5.1f}\")"),
        ],
        "pitfalls": [
            "An unstated window → total, subtotal and running sum are indistinguishable in review.",
            "Logic hidden in a job script → cannot be reviewed, tested or re-run.",
            "Copied table-name strings → break silently when an object moves.",
            "A running aggregate without an order → results depend on storage order.",
        ],
        "verify": [
            "Each transformation exists as a named model referring to its inputs by reference.",
            "Every window function names its partition, order and frame (or the whole-table intent).",
            "No writes happen outside the model that claims to produce the output.",
            "Re-running the model on the same inputs yields identical rows.",
        ],
        "sources": ["dbt-models", "mode-window-functions"],
    },
    {
        "id": "warehouse-modeling/declare-grain-and-preserve-history",
        "component": "Warehouse Modeling",
        "title": "Declare each table's grain and keep history as versions, not overwrites",
        "description": "State what one row represents, store values in their real types, and track changing attributes with validity windows.",
        "when": [
            "creating a warehouse table or mart model",
            "a join double-counts rows",
            "a status or plan column is overwritten in place",
        ],
        "do": [
            "Write the grain of every table in its declaration: what one row represents.",
            "Join only tables whose grains are stated and compatible; check for fan-out.",
            "Track changing attributes with valid-from and valid-to versions instead of overwrites.",
            "Store numbers as numbers and genuine identifiers as text.",
            "Test the grain (uniqueness on the key) on every run.",
        ],
        "code": [
            ("python",
             "import sqlite3\n\n"
             "db = sqlite3.connect(\":memory:\")\n"
             "db.execute(\"\"\"CREATE TABLE dim_customer (\n"
             "    customer_id TEXT, plan TEXT, valid_from TEXT, valid_to TEXT, is_current INTEGER)\"\"\")\n\n"
             "def upsert_scd2(customer_id, plan, day):\n"
             "    cur = db.execute(\"SELECT plan FROM dim_customer WHERE customer_id=? AND is_current=1\", (customer_id,)).fetchone()\n"
             "    if cur and cur[0] == plan:\n"
             "        return \"unchanged\"\n"
             "    if cur:\n"
             "        db.execute(\"UPDATE dim_customer SET valid_to=?, is_current=0 WHERE customer_id=? AND is_current=1\", (day, customer_id))\n"
             "    db.execute(\"INSERT INTO dim_customer VALUES (?, ?, ?, NULL, 1)\", (customer_id, plan, day))\n"
             "    return \"new version\"\n\n"
             "upsert_scd2(\"c1\", \"free\", \"2026-12-01\")\n"
             "upsert_scd2(\"c1\", \"free\", \"2026-12-10\")\n"
             "upsert_scd2(\"c1\", \"pro\", \"2026-12-15\")\n"
             "for row in db.execute(\"SELECT * FROM dim_customer ORDER BY valid_from\"):\n"
             "    print(row)   # one row per version, never an overwrite"),
        ],
        "pitfalls": [
            "Joining tables of unstated grain → silent double-counting.",
            "Overwriting a status column → every earlier state and the decisions made from it are lost.",
            "Numbers stored as text → display correctly and aggregate wrongly.",
            "No uniqueness test on the declared key → duplicates accumulate unnoticed.",
        ],
        "verify": [
            "Every table declares its grain and the key passes a uniqueness test.",
            "Joins are checked for fan-out against the declared grains.",
            "A changing attribute shows multiple rows with valid-from/valid-to, one current.",
            "Stored types match the meaning (numbers numeric, identifiers text).",
        ],
        "sources": ["dbt-snapshots", "mode-sql-data-types"],
    },
]

for _g in GUIDES:
    if _g["id"] == "data-quality-in-pipelines/assert-every-run":
        _g["code"] = [("python", '''def assert_quality(rows):
    """Invariants checked on every run; a failure stops the load before consumers."""
    failures = []
    if not rows:
        failures.append("empty result set")
    if any(not isinstance(r["amount"], (int, float)) for r in rows):
        failures.append("amount stored as non-number")
    elif any(r["amount"] < 0 for r in rows):
        failures.append("negative amount")
    ids = [r["order_id"] for r in rows]
    if len(ids) != len(set(ids)):
        failures.append("duplicate order_id")
    if failures:
        raise AssertionError("; ".join(failures))
    return len(rows)

print("promoted rows:", assert_quality([{"order_id": "o-1", "amount": 10.0}]))
try:
    assert_quality([{"order_id": "o-1", "amount": "10.0"}])
except AssertionError as e:
    print("quarantined:", e)''')]
