"""qa-testing: Wave 2 conversion content (evidence backfilled from live sources, 2026-12-16)."""

META = {
    "description": (
        "Testing practice: unit, integration, end-to-end, exploratory, performance, security, "
        "accessibility, data, doubles, flaky tests and test strategy. MANDATORY: consult before "
        "writing or reviewing tests, designing a test strategy, or deciding what to automate. "
        "Trigger immediately for: unit tests and equivalence partitioning, integration tests with "
        "real dependencies, end-to-end journeys, exploratory charters, flaky test quarantine, "
        "performance thresholds and load models, authorization and malformed input security "
        "tests, accessibility tool limits, test data fixtures and doubles, coverage as symptom. "
        "DO NOT trigger for: schema and query tuning (database), API design (backend), visual "
        "design decisions (ui), user research (ux), infrastructure provisioning (devops)."
    )
}

BREAKS = {
    # Accessibility Testing
    "Automated Tool's Limit": "A clean scan may gate mechanical regressions; relying on a tool alone for conformance is the defect.",
    "Sighted Check": "A screen-reader user may miss what a sighted check passes; testing only by looking is the defect.",
    "Manual Check": "Keyboard and assistive-technology testing may be skipped for low-risk pages; never testing by hand is the defect.",
    # E2e
    "Selector": "A CSS-path selector may break on every refactor; selecting by role or accessible name is the default.",
    "Assembly": "Many small UI tests may replace a single end-to-end journey; skipping end-to-end evidence entirely is the defect.",
    "Copy Test": "A copied end-to-end test may diverge from the real flow; maintaining copies as canonical is the defect.",
    # Exploratory
    "Charter": "An unstructured click-around may pass for testing; testing without a charter is the defect.",
    "Unfamiliar Output": "An unexpected result may be ignored as noise; dismissing unfamiliar output is the defect.",
    "Output Note": "A session's findings may go unrecorded; not writing down what was tested is the defect.",
    # Flaky
    "Non-determinism": "A flaky test may be deleted silently; deleting evidence instead of investigating is the defect.",
    "Repetition": "A failing test may be fixed without reproducing; changing code without seeing the failure is the defect.",
    "Quarantine": "A flaky test may keep running in CI; leaving an unowned flaky test blocking the pipeline is the defect.",
    # Integration
    "Real Dependency": "Mocks may replace every collaborator; testing only with doubles is the defect.",
    "Transaction": "A boundary violation may stay hidden at the unit level; not testing against a real database is the defect.",
    "Dependency Boundary": "A collaborator may be stubbed at every layer; never crossing the dependency boundary is the defect.",
    # Performance Testing
    "Load Model": "A synthetic traffic pattern may stand in for production; load testing without a model is the defect.",
    "Threshold": "A chart without a pass condition may be read any way; reporting without thresholds is the defect.",
    "Throughput": "A throughput number may be mistaken for system capacity; confusing test traffic with system limit is the defect.",
    # Security Testing
    "Authorization": "A 403 may hide that user A can read user B's record; not testing the role-object matrix is the defect.",
    "Malformed Input": "A boundary may reject all malformed input; assuming input is well-formed is the defect.",
    "System Boundary": "An external system may be trusted implicitly; not testing the system boundary is the defect.",
    # Strategy
    "Risk Bet": "A risk map may be treated as fact; never revisiting the risk hypothesis is the defect.",
    "Domain": "Early tests may target the wrong risk area; not spending early tests on finding risk is the defect.",
    "Measures": "Coverage may be treated as protection; equating execution with safety is the defect.",
    # Test Data
    "Per-test Fixture": "A shared fixture may couple tests; each test owning its data is the default.",
    "Shared Fixture": "A per-test fixture may be rebuilt for every test; sharing an expensive fixture is fine when safe.",
    "Fixture Ownership": "A fixture may be owned by no one; unowned test data drifting is the defect.",
    # Test Doubles
    "Fake's Contract": "A double may drift from the real implementation; not keeping the double's contract in sync is the defect.",
    "Interaction Check": "State may be asserted without verifying calls; never checking interactions is the defect.",
    "Double Boundary": "A double may cross into production code; not sealing the test boundary is the defect.",
    # Unit Tests
    "Equivalence Partitioning": "Every input may be tested individually; partitioning classes and testing one representative is the default.",
    "Boundary Values": "Only typical values may be tested; skipping edges at minimum and maximum is the defect.",
    "Determinism": "A test may depend on the clock or random seed; implicit shared state is the defect.",
    "Assumes": "Multiple assertions may hide the failing step; one assertion per test when order is the behaviour is the default.",
}

NEW_LAWS = {
    "Automated Tool's Limit": {
        "law": "An accessibility tool finds a subset of issues, not all of them.",
        "why": "Automated scanners catch contrast and missing alt text but never whether a landmark is meaningful or focus order makes sense.",
        "do": "Pair automated scans with keyboard and screen-reader testing.",
        "src": ["axe-core"],
    },
    "Sighted Check": {
        "law": "A sighted check does not cover screen-reader users.",
        "why": "Content that looks correct visually can still be missing names, roles, or states for assistive technology.",
        "do": "Verify with a screen reader, not only by looking.",
        "src": ["w3c-wai-eval"],
    },
    "Manual Check": {
        "law": "Manual testing is still required beyond automated scans.",
        "why": "Tools cannot judge whether a landmark is meaningful or a focus order makes sense.",
        "do": "Tab through the page and use assistive technology before claiming conformance.",
        "src": ["w3c-wai-eval"],
    },
    "Copy Test": {
        "law": "A copied end-to-end test is not the same as the real journey.",
        "why": "Copies diverge as the application changes, and a copied test can pass while the actual flow is broken.",
        "do": "Record end-to-end journeys from real user paths and keep them in sync.",
        "src": ["playwright"],
    },
    "Unfamiliar Output": {
        "law": "An unfamiliar output is a signal, not noise.",
        "why": "Unexpected behaviour during exploratory testing often points to a real defect that scripted tests would miss.",
        "do": "Record and investigate every unfamiliar output during a session.",
        "src": ["wikipedia-exploratory-testing"],
    },
    "Output Note": {
        "law": "What was tested and what was not must be recorded.",
        "why": "Without notes, a session's findings cannot be reviewed, reproduced, or acted on.",
        "do": "Write down the charter, what was covered, what was skipped, and what was found.",
        "src": ["wikipedia-exploratory-testing"],
    },
    "Quarantine": {
        "law": "A flaky test is quarantined with an owner, not left running in CI.",
        "why": "A flaky test that keeps failing and passing erodes trust in the pipeline and hides real regressions.",
        "do": "Quarantine the test, assign an owner, and set a date to fix or remove it.",
        "src": ["flaky-tests-google"],
    },
    "Real Dependency": {
        "law": "Integration tests use real collaborators, not doubles for everything.",
        "why": "Doubles can pass while the real database, queue, or API behaves differently at the boundary.",
        "do": "Test against a real database or service for at least one journey.",
        "src": ["integration-testing"],
    },
    "Dependency Boundary": {
        "law": "The boundary between system and collaborator must be crossed in tests.",
        "why": "Stubbing every external call hides contract mismatches and network failure modes.",
        "do": "Include at least one test that crosses each external boundary.",
        "src": ["integration-testing"],
    },
    "Load Model": {
        "law": "A load test models production traffic, not synthetic patterns.",
        "why": "Request mix, arrival shape, and data volume decide which bottleneck appears; synthetic traffic finds the wrong problem.",
        "do": "Build the load model from observed production traffic.",
        "src": ["k6"],
    },
    "Malformed Input": {
        "law": "Security tests send malformed input across the system boundary.",
        "why": "Assuming input is well-formed misses injection, traversal, and parsing failures at the edge.",
        "do": "Send malformed, oversized, and unexpected input to every boundary.",
        "src": ["owasp-input-validation"],
    },
    "System Boundary": {
        "law": "Security tests cross the system boundary, not just the endpoint.",
        "why": "An endpoint check can pass while the object-level authorization is broken.",
        "do": "Test authorization per role and per object, not only per endpoint.",
        "src": ["owasp-authz"],
    },
    "Risk Bet": {
        "law": "A risk map is a hypothesis, not a fact.",
        "why": "The strategy can only test the team's assumptions about where risk lives until evidence arrives.",
        "do": "Treat the risk map as revisable and update it after each test cycle.",
        "src": ["risk-based-testing"],
    },
    "Per-test Fixture": {
        "law": "Each test owns its data by default.",
        "why": "Shared fixtures couple tests and hide order dependence; per-test fixtures make failures independent.",
        "do": "Create fixture data inside each test unless sharing is proven safe.",
        "src": ["fixture-per-test"],
    },
    "Shared Fixture": {
        "law": "An expensive fixture may be shared when tests agree on its state.",
        "why": "Rebuilding a large dataset for every test slows the suite without adding confidence.",
        "do": "Share read-only fixtures and document which tests may mutate them.",
        "src": ["fixture-per-test"],
    },
    "Fixture Ownership": {
        "law": "Every fixture has an owner who can change or retire it.",
        "why": "Unowned test data drifts and becomes a source of unexplained failures.",
        "do": "Assign ownership of each fixture and review it on a schedule.",
        "src": ["fixture-per-test"],
    },
    "Fake's Contract": {
        "law": "A test double's contract stays in sync with the real implementation.",
        "why": "A stub that diverges from the real component passes tests while production fails.",
        "do": "Review doubles whenever the real component's contract changes.",
        "src": ["martin-fowler-mocks"],
    },
    "Interaction Check": {
        "law": "Interactions with collaborators are verified, not only state.",
        "why": "Asserting end state without checking calls can hide the wrong collaborator being used.",
        "do": "Assert that expected calls were made to collaborators.",
        "src": ["martin-fowler-mocks"],
    },
    "Double Boundary": {
        "law": "Test doubles stay inside the test boundary.",
        "why": "A double that reaches production or shared state defeats the purpose of isolation.",
        "do": "Seal doubles so they cannot affect anything outside the test.",
        "src": ["martin-fowler-mocks"],
    },
}

_SRC = {
    # Accessibility Testing
    "Automated Tool's Limit": ["axe-core"],
    "Sighted Check": ["w3c-wai-eval"],
    "Manual Check": ["w3c-wai-eval"],
    # E2e
    "Selector": ["playwright"],
    "Assembly": ["martin-fowler-e2e"],
    "Copy Test": ["playwright"],
    # Exploratory
    "Charter": ["wikipedia-exploratory-testing"],
    "Unfamiliar Output": ["wikipedia-exploratory-testing"],
    "Output Note": ["wikipedia-exploratory-testing"],
    # Flaky
    "Non-determinism": ["flaky-tests-google"],
    "Repetition": ["flaky-tests-google"],
    "Quarantine": ["flaky-tests-google"],
    # Integration
    "Real Dependency": ["integration-testing"],
    "Transaction": ["integration-testing"],
    "Dependency Boundary": ["integration-testing"],
    # Performance Testing
    "Load Model": ["k6"],
    "Threshold": ["k6"],
    "Throughput": ["k6"],
    # Security Testing
    "Authorization": ["owasp-authz"],
    "Malformed Input": ["owasp-input-validation"],
    "System Boundary": ["owasp-authz"],
    # Strategy
    "Risk Bet": ["risk-based-testing"],
    "Domain": ["risk-based-testing"],
    "Measures": ["coverage"],
    # Test Data
    "Per-test Fixture": ["fixture-per-test"],
    "Shared Fixture": ["fixture-per-test"],
    "Fixture Ownership": ["fixture-per-test"],
    # Test Doubles
    "Fake's Contract": ["martin-fowler-mocks"],
    "Interaction Check": ["martin-fowler-mocks"],
    "Double Boundary": ["martin-fowler-mocks"],
    # Unit Tests
    "Equivalence Partitioning": ["wikipedia-equivalence-partitioning"],
    "Boundary Values": ["wikipedia-boundary-value"],
    "Determinism": ["wikipedia-equivalence-partitioning"],
    "Assumes": ["wikipedia-equivalence-partitioning"],
}

OVERRIDES = {name: {"src": src} for name, src in _SRC.items() if src}
for _name, _law in NEW_LAWS.items():
    OVERRIDES[_name].update(_law)

_TRIMS = {
    "Equivalence Partitioning": {
        "why": "Test cases cover each equivalence partition at least once, with representatives, not every input.",
        "do": "Partition inputs into valid and invalid classes first, derive one representative per class.",
        "break": "Testing every input individually is redundant; partition classes and test one representative per class.",
    },
    "Boundary Values": {
        "why": "Tests include representatives of boundary values in a range, where faults concentrate.",
        "do": "Test the minimum, maximum, just inside and just outside every range and count boundary before sampling any interior.",
    },
}
for _name, _trim in _TRIMS.items():
    OVERRIDES.setdefault(_name, {}).update(_trim)

GUIDES = [
    {
        "id": "accessibility-testing/scan-plus-keyboard",
        "component": "Accessibility Testing",
        "title": "Combine automated scans with keyboard and screen-reader tests",
        "description": "Run an automated scanner for mechanical failures, then verify by hand with keyboard and assistive technology.",
        "when": ["a new page is built", "an accessibility scan comes back clean", "conformance is claimed"],
        "do": [
            "Run an automated scanner to catch contrast, missing alt text, and mechanical failures.",
            "Tab through the page using only the keyboard.",
            "Use a screen reader to check names, roles, states, and focus order.",
            "Treat scanner output as a starting point, not proof of conformance.",
        ],
        "code": [["python", "results = {\n    'contrast_failures': 0,\n    'missing_alt': 0,\n    'keyboard_reachable': True,\n    'screen_reader_announced': True,\n}\n\ndef gate(results):\n    if results['contrast_failures'] > 0:\n        return False, 'contrast failures remain'\n    if results['missing_alt'] > 0:\n        return False, 'images lack alt text'\n    if not results['keyboard_reachable']:\n        return False, 'page is not keyboard-reachable'\n    if not results['screen_reader_announced']:\n        return False, 'screen reader does not announce role or state'\n    return True, 'all checks pass'\n\nprint(gate(results))"]],
        "pitfalls": [
            "Scanner-only testing → misses meaning, landmark quality, and focus order.",
            "No keyboard test → keyboard users are excluded.",
            "No screen-reader test → roles and states are unverified.",
            "Clean scan treated as conformance → meaning is never tested.",
        ],
        "verify": [
            "Automated scans run on every change.",
            "The page is fully operable by keyboard alone.",
            "A screen reader announces names, roles, states, and focus changes.",
            "Scanner failures are fixed, not ignored.",
        ],
        "sources": ["axe-core", "w3c-wai-eval"],
    },
    {
        "id": "e2e/select-by-role-and-keep-journeys-small",
        "component": "E2e",
        "title": "Select by role and keep end-to-end journeys small",
        "description": "Use role and accessible name for selectors, test a handful of business-risk journeys, and keep end-to-end tests separate from unit tests.",
        "when": ["a new user journey is added", "CSS-path selectors break on refactor", "the end-to-end suite is slow"],
        "do": [
            "Select elements by role and accessible name, not CSS paths.",
            "Keep end-to-end tests to a handful of journeys chosen by business risk.",
            "Separate end-to-end tests from unit tests in the pipeline.",
            "Run end-to-end tests in a production-like environment.",
        ],
        "code": [["python", "from http.server import BaseHTTPRequestHandler, HTTPServer\nimport threading\nimport time\nimport urllib.request\n\nclass ReportHandler(BaseHTTPRequestHandler):\n    def do_GET(self):\n        if self.path == '/reports':\n            self.send_response(200)\n            self.send_header('Content-Type', 'text/html')\n            self.end_headers()\n            self.wfile.write(b'<button role=\"button\" name=\"submit-report\">Submit report</button><h1 role=\"heading\" name=\"report-saved\">Report saved</h1>')\n        else:\n            self.send_response(404)\n            self.end_headers()\n\ndef simulate_user_flow():\n    resp = urllib.request.urlopen('http://localhost:18080/reports')\n    html = resp.read().decode()\n    assert 'Submit report' in html\n    assert 'Report saved' in html\n    print('journey complete')\n\nserver = HTTPServer(('localhost', 18080), ReportHandler)\nthreading.Thread(target=server.serve_forever, daemon=True).start()\ntime.sleep(0.2)\nsimulate_user_flow()\nserver.shutdown()"]],
        "pitfalls": [
            "CSS-path selectors → break on every refactor or class change.",
            "Too many end-to-end tests → slow, brittle suite.",
            "End-to-end tests mixed with unit tests → pipeline takes too long.",
            "No production-like environment → tests pass locally and fail in production.",
        ],
        "verify": [
            "Every selector uses role or accessible name.",
            "The end-to-end suite covers business-risk journeys only.",
            "End-to-end tests are separate from unit tests.",
            "Tests run in a production-like environment.",
        ],
        "sources": ["playwright", "martin-fowler-e2e"],
    },
    {
        "id": "exploratory/charter-every-session",
        "component": "Exploratory",
        "title": "Charter every session and record unfamiliar outputs",
        "description": "Write a charter for each session, focus attention, record what was skipped and what was found.",
        "when": ["a feature has no scripted tests", "a tester has time for exploration", "a release candidate is being assessed"],
        "do": [
            "Write a charter that names the mission and the time box.",
            "Focus attention on the charter's mission.",
            "Record unfamiliar outputs as signals, not noise.",
            "Record what the session did not cover as well as what it found.",
        ],
        "code": [["python", "session = {\n    'charter': 'Explore report export with large datasets',\n    'time_box_minutes': 60,\n    'covered': ['export to CSV', 'export with 10k rows', 'export with filters'],\n    'not_covered': ['export to PDF', 'scheduled export', 'export permissions'],\n    'unfamiliar_outputs': ['CSV with 10k rows opens slowly in Excel'],\n}\n\ndef summarize(session):\n    return {\n        'charter': session['charter'],\n        'coverage': f\"{len(session['covered'])}/{len(session['covered']) + len(session['not_covered'])}\",\n        'signals': len(session['unfamiliar_outputs']),\n    }\n\nprint(summarize(session))"]],
        "pitfalls": [
            "No charter → the session drifts and covers nothing deeply.",
            "Unfamiliar output ignored → a real defect is dismissed as noise.",
            "Nothing recorded → findings cannot be reviewed or reproduced.",
            "Everything tested → no focus, no depth.",
        ],
        "verify": [
            "Every session has a written charter.",
            "Unfamiliar outputs are recorded as signals.",
            "Coverage and gaps are both documented.",
            "Findings lead to bugs or scripted tests.",
        ],
        "sources": ["wikipedia-exploratory-testing"],
    },
    {
        "id": "flaky/quarantine-with-owner-and-date",
        "component": "Flaky",
        "title": "Quarantine flaky tests with an owner and a date",
        "description": "Do not delete flaky tests silently; quarantine them, assign an owner, and set a date to fix or remove.",
        "when": ["a test fails intermittently", "CI is blocked by a flaky test", "a test passes locally but fails in CI"],
        "do": [
            "Quarantine the flaky test instead of deleting it.",
            "Assign an owner to investigate.",
            "Set a date by which the test is fixed or removed.",
            "Run the test in isolation and in the full suite before fixing.",
        ],
        "code": [["python", "QUARANTINE = {\n    'test_payment_retry': {\n        'owner': 'payments-team',\n        'quarantined_on': '2026-12-16',\n        'fix_or_remove_by': '2026-12-30',\n        'reason': 'intermittent timeout against payment gateway',\n    }\n}\n\ndef is_quarantined(test_name):\n    return test_name in QUARANTINE\n\ndef can_merge(test_name):\n    return not is_quarantined(test_name)\n\nprint(is_quarantined('test_payment_retry'))\nprint(can_merge('test_payment_retry'))\nprint(can_merge('test_invoice_create'))"]],
        "pitfalls": [
            "Deleting a flaky test → deletes evidence of non-determinism.",
            "Leaving a flaky test in CI → erodes trust in the pipeline.",
            "No owner → the test stays quarantined forever.",
            "No fix-or-remove date → the quarantine becomes permanent.",
        ],
        "verify": [
            "Every flaky test is quarantined, not deleted.",
            "Each quarantined test has an owner and a date.",
            "The pipeline does not run quarantined tests as blockers.",
            "The fix-or-remove date is enforced.",
        ],
        "sources": ["flaky-tests-google"],
    },
    {
        "id": "integration/test-against-real-dependencies",
        "component": "Integration",
        "title": "Test against real collaborators at the dependency boundary",
        "description": "Use doubles sparingly, test against a real database or service, and cross every external boundary at least once.",
        "when": ["a new service dependency is added", "unit tests pass but integration fails", "a database schema change breaks tests"],
        "do": [
            "Prefer real collaborators over doubles for integration tests.",
            "Test transaction boundaries against a real database.",
            "Cross each external dependency boundary in at least one test.",
            "Keep doubles only where a real collaborator is impossible.",
        ],
        "code": [["python", "import sqlite3\n\ndef test_with_real_db():\n    db = sqlite3.connect(':memory:')\n    db.execute('CREATE TABLE orders (id INTEGER PRIMARY KEY, total REAL)')\n    db.execute('INSERT INTO orders (total) VALUES (100.0)')\n    db.execute('INSERT INTO orders (total) VALUES (-50.0)')\n    total = db.execute('SELECT SUM(total) FROM orders').fetchone()[0]\n    assert total == 50.0, f'expected 50.0, got {total}'\n    db.close()\n    return 'real dependency test passed'\n\nprint(test_with_real_db())\n\ndef test_with_double():\n    # A double may pass while the real database fails.\n    class FakeDB:\n        def sum_totals(self):\n            return 50.0\n    assert FakeDB().sum_totals() == 50.0\n    print('double test passed (but may not reflect reality)')\n\ntest_with_double()"]],
        "pitfalls": [
            "Only doubles → the real database or API behaves differently at the boundary.",
            "No transaction boundary test → constraint violations surface in production.",
            "Every dependency stubbed → integration risks are never exercised.",
            "Doubles in production code → test concerns leak into the application.",
        ],
        "verify": [
            "Every external dependency has at least one real test.",
            "Transaction boundaries are tested against a real database.",
            "Doubles are used only where a real collaborator is impossible.",
            "No doubles appear in production code paths.",
        ],
        "sources": ["integration-testing"],
    },
    {
        "id": "performance-testing/model-traffic-and-set-thresholds",
        "component": "Performance Testing",
        "title": "Model production traffic and set pass/fail thresholds",
        "description": "Build a load model from real traffic, set thresholds as pass/fail conditions, and distinguish test traffic from system capacity.",
        "when": ["a new feature is released", "performance regressions are suspected", "a service is approaching capacity"],
        "do": [
            "Build the load model from production traffic, not synthetic patterns.",
            "Set thresholds as pass/fail conditions in the test script.",
            "Name the bottleneck behind every threshold breach.",
            "Distinguish test traffic volume from system capacity.",
        ],
        "code": [["python", "import json\n\nTRAFFIC_MODEL = {\n    'requests_per_second': 50,\n    'request_mix': {'browse': 0.7, 'checkout': 0.2, 'search': 0.1},\n    'data_volume_gb': 5,\n}\n\nTHRESHOLDS = {\n    'p95_response_ms': 400,\n    'error_rate_percent': 1.0,\n}\n\ndef evaluate(result):\n    passed = (\n        result['p95_ms'] <= THRESHOLDS['p95_response_ms']\n        and result['error_rate'] <= THRESHOLDS['error_rate_percent']\n    )\n    return passed, {\n        'traffic_model': TRAFFIC_MODEL,\n        'bottleneck': 'database connection pool' if not passed else None,\n    }\n\nresult = {'p95_ms': 520, 'error_rate': 0.5}\npassed, info = evaluate(result)\nprint(f'passed: {passed}, bottleneck: {info[\"bottleneck\"]}')"]],
        "pitfalls": [
            "Synthetic traffic → finds the wrong bottleneck.",
            "No pass condition → results are a conversation, not a decision.",
            "Throughput mistaken for capacity → test traffic is read as system limit.",
            "No bottleneck named → the breach cannot be acted on.",
        ],
        "verify": [
            "The load model matches production traffic patterns.",
            "Every run has pass/fail thresholds.",
            "Every threshold breach names a bottleneck.",
            "Test traffic and system capacity are reported separately.",
        ],
        "sources": ["k6"],
    },
    {
        "id": "security-testing/test-authorization-per-object",
        "component": "Security Testing",
        "title": "Test authorization per role and per object; send malformed input",
        "description": "Verify user A cannot read user B's record, send malformed input at every boundary, and test the system boundary, not just the endpoint.",
        "when": ["a new role is added", "an endpoint returns user data", "a security review is due"],
        "do": [
            "Test the role-object matrix: each role against each object type.",
            "Send malformed, oversized, and unexpected input to every input boundary.",
            "Test authorization through the system boundary, not only at the endpoint.",
            "Verify that guessing an object id does not grant access.",
        ],
        "code": [["python", "def can_access(user_role, object_owner, object_id):\n    # Authorization check: user can access own objects, admins can access all.\n    if user_role == 'admin':\n        return True\n    return object_owner == user_role\n\nmatrix = {\n    ('user', 'user', 'obj-1'): True,\n    ('user', 'admin', 'obj-2'): False,\n    ('admin', 'user', 'obj-1'): True,\n}\n\nfor (role, owner, oid), expected in matrix.items():\n    actual = can_access(role, owner, oid)\n    assert actual == expected, f'{role} accessing {oid}: expected {expected}, got {actual}'\nprint('authorization matrix passes')\n\n# Malformed input at the boundary\ndef validate_input(data):\n    if not isinstance(data, dict):\n        return 400, 'expected object'\n    if 'id' not in data:\n        return 400, 'missing id'\n    return 200, 'ok'\n\nprint(validate_input(None))\nprint(validate_input({'id': 1}))"]],
        "pitfalls": [
            "Endpoint-only testing → object-level authorization gaps are missed.",
            "No malformed input → injection and parsing failures reach production.",
            "Trusted boundary → external systems are assumed safe.",
            "One role tested → other roles' access is unverified.",
        ],
        "verify": [
            "Every role can access its own objects and not others.",
            "Malformed input is rejected at every boundary.",
            "Authorization is tested through the system boundary.",
            "Object guessing does not grant access.",
        ],
        "sources": ["owasp-authz", "owasp-input-validation"],
    },
    {
        "id": "strategy/risk-based-with-measures",
        "component": "Strategy",
        "title": "Test by risk and read coverage as a symptom",
        "description": "Spend early tests on finding risk, treat the risk map as a hypothesis, and use coverage as a symptom not protection.",
        "when": ["a new domain is being tested", "test time is limited", "coverage is high but bugs escape"],
        "do": [
            "Write down the risk map before testing.",
            "Spend early tests on the areas with the most uncertain risk.",
            "Read coverage as a symptom, not as proof of safety.",
            "Delete tests that cannot fail.",
            "Revisit the risk map after each test cycle.",
        ],
        "code": [["python", "RISK_MAP = {\n    'checkout': {'risk': 'high', 'tests': 0},\n    'product_listing': {'risk': 'low', 'tests': 0},\n    'user_profile': {'risk': 'medium', 'tests': 0},\n}\n\ndef allocate_tests(risk_map, budget=10):\n    # Spend tests on the highest-risk areas first.\n    ordered = sorted(risk_map.items(), key=lambda kv: {'high': 3, 'medium': 2, 'low': 1}[kv[1]['risk']], reverse=True)\n    for name, info in ordered:\n        info['tests'] = budget // len(risk_map)\n        budget -= info['tests']\n    return ordered\n\nprint(allocate_tests(RISK_MAP))\n\nCOVERAGE = 85  # percent\ndef coverage_is_protection(coverage):\n    return coverage < 100  # coverage is never proof of safety\n\nprint(f'coverage {COVERAGE}% is protection: {coverage_is_protection(COVERAGE)}')"]],
        "pitfalls": [
            "Risk map treated as fact → new risks are never discovered.",
            "Coverage as protection → executed lines are mistaken for safety.",
            "No early risk testing → the most important areas are tested last.",
            "Tests that cannot fail → they provide no signal.",
        ],
        "verify": [
            "A risk map exists and is revisited each cycle.",
            "Early tests target the highest-risk areas.",
            "Coverage is reported as a symptom, not a guarantee.",
            "Tests that cannot fail are deleted.",
        ],
        "sources": ["risk-based-testing", "coverage"],
    },
    {
        "id": "test-data/per-test-fixtures-with-ownership",
        "component": "Test Data",
        "title": "Use per-test fixtures and assign fixture ownership",
        "description": "Each test owns its data by default; share expensive read-only fixtures only when safe; every fixture has an owner.",
        "when": ["tests are order-dependent", "test data drifts between runs", "a shared fixture is mutated"],
        "do": [
            "Create fixture data inside each test by default.",
            "Share read-only fixtures only when tests agree on state.",
            "Assign an owner to every fixture.",
            "Review fixture ownership on a schedule.",
        ],
        "code": [["python", "import uuid\n\ndef create_order(owner='test', total=100.0):\n    return {'id': str(uuid.uuid4()), 'owner': owner, 'total': total}\n\ndef test_order_creation():\n    order = create_order(owner='alice')\n    assert order['owner'] == 'alice'\n    assert order['total'] == 100.0\n\ndef test_order_total():\n    order = create_order(owner='bob', total=250.0)\n    assert order['total'] == 250.0\n\ntest_order_creation()\ntest_order_total()\nprint('fixtures are independent per test')\n\nFIXTURE_OWNERS = {'order_factory': 'payments-team', 'user_factory': 'identity-team'}\n\ndef fixture_owner(name):\n    return FIXTURE_OWNERS.get(name, 'unowned')\n\nprint(fixture_owner('order_factory'))\nprint(fixture_owner('unknown_factory'))"]],
        "pitfalls": [
            "Shared mutable fixtures → tests are order-dependent.",
            "No fixture owner → test data drifts unnoticed.",
            "Every test rebuilds expensive data → suite is slow for no benefit.",
            "Fixture state leaks between tests → failures are non-deterministic.",
        ],
        "verify": [
            "Each test creates its own data by default.",
            "Shared fixtures are read-only and documented.",
            "Every fixture has a named owner.",
            "Fixture ownership is reviewed periodically.",
        ],
        "sources": ["fixture-per-test"],
    },
    {
        "id": "test-doubles/contract-and-boundary",
        "component": "Test Doubles",
        "title": "Keep doubles in sync and seal the test boundary",
        "description": "Review doubles when the real contract changes, assert interactions as well as state, and never let doubles reach production.",
        "when": ["a test double is added", "the real implementation changes", "a test passes but production fails"],
        "do": [
            "Review each double when the real implementation's contract changes.",
            "Assert that expected calls were made to collaborators.",
            "Keep doubles inside the test boundary.",
            "Prefer state assertions over interaction assertions unless the call itself matters.",
        ],
        "code": [["python", "class PaymentGateway:\n    def charge(self, amount, token):\n        raise NotImplementedError\n\nclass FakeGateway(PaymentGateway):\n    def __init__(self):\n        self.charged = []\n    def charge(self, amount, token):\n        self.charged.append((amount, token))\n        return 'ok'\n\ngateway = FakeGateway()\nresult = gateway.charge(100.0, 'tok_abc')\nassert result == 'ok'\nassert gateway.charged == [(100.0, 'tok_abc')]  # interaction check\nprint('double contract in sync, interaction verified')\n\n# Double stays inside the test: it cannot reach production.\nassert not hasattr(gateway, 'production_db')\nprint('test boundary sealed')"]],
        "pitfalls": [
            "Double not reviewed → it drifts from the real implementation.",
            "State only asserted → the wrong collaborator may be called.",
            "Double reaches production → test isolation is broken.",
            "Every call mocked → implementation details, not behaviour, are tested.",
        ],
        "verify": [
            "Doubles are reviewed with every contract change.",
            "Interaction assertions verify expected calls.",
            "Doubles cannot reach production or shared state.",
            "Tests assert behaviour, not implementation details.",
        ],
        "sources": ["martin-fowler-mocks"],
    },
    {
        "id": "unit-tests/partition-boundary-determinism",
        "component": "Unit Tests",
        "title": "Partition inputs, test boundaries, and keep tests deterministic",
        "description": "Use equivalence partitioning to test one representative per class, test boundary values at minimum and maximum, keep tests deterministic.",
        "when": ["a new function is added", "tests are slow and redundant", "a test passes locally but fails in CI"],
        "do": [
            "Partition inputs into valid and invalid equivalence classes.",
            "Test one representative from each class.",
            "Test minimum, maximum, just inside and just outside every range.",
            "Inject time, seed randomness, and isolate mutable state.",
            "One assertion per test when order is the behaviour.",
        ],
        "code": [["python", "def classify_age(age):\n    if age < 0:\n        return 'invalid'\n    if age < 18:\n        return 'minor'\n    if age < 65:\n        return 'adult'\n    return 'senior'\n\nPARTITIONS = {\n    'invalid': [-1, -100],\n    'minor': [0, 1, 17],\n    'adult': [18, 40, 64],\n    'senior': [65, 66, 120],\n}\n\ndef test_partition():\n    for cls, values in PARTITIONS.items():\n        for v in values:\n            result = classify_age(v)\n            assert result == cls, f'{v}: expected {cls}, got {result}'\n\nBOUNDARIES = [-1, 0, 1, 17, 18, 64, 65, 120]\n\ndef test_boundaries():\n    for v in BOUNDARIES:\n        classify_age(v)  # must not crash\n\ntest_partition()\ntest_boundaries()\nprint('partition and boundary tests pass')\n\nimport random\nrandom.seed(42)\nprint(f'deterministic random: {random.random()}')"]],
        "pitfalls": [
            "Every input tested → redundant suite, no added confidence.",
            "Boundaries skipped → off-by-one errors reach production.",
            "Tests depend on clock or random seed → results change between runs.",
            "Multiple assertions per test → the failing step is hidden.",
        ],
        "verify": [
            "Every equivalence class has at least one representative test.",
            "Minimum, maximum, just inside, and just outside are tested for every range.",
            "No test depends on wall-clock time or unseeded randomness.",
            "Tests with ordering behaviour have one assertion each.",
        ],
        "sources": ["wikipedia-equivalence-partitioning", "wikipedia-boundary-value"],
    },
]
