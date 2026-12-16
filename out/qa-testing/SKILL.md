---
name: qa-testing
lucid: domain
agent_created: true
description: |
  Testing practice: unit, integration, end-to-end, exploratory, performance, security, accessibility, data, doubles, flaky tests and test strategy. MANDATORY: consult before writing or reviewing tests, designing a test strategy, or deciding what to automate. Trigger immediately for: unit tests and equivalence partitioning, integration tests with real dependencies, end-to-end journeys, exploratory charters, flaky test quarantine, performance thresholds and load models, authorization and malformed input security tests, accessibility tool limits, test data fixtures and doubles, coverage as symptom. DO NOT trigger for: schema and query tuning (database), API design (backend), visual design decisions (ui), user research (ux), infrastructure provisioning (devops).
---

qa-testing | laws per component | guide lookup: lucid guide show qa-testing/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Accessibility Testing: Automated Tool's Limit, Sighted Check, Manual Check
E2e: Selector, Assembly, Copy Test
Exploratory: Charter, Unfamiliar Output, Output Note
Flaky: Non-determinism, Repetition, Quarantine
Integration: Real Dependency, Transaction, Dependency Boundary
Performance Testing: Load Model, Threshold, Throughput
Security Testing: Authorization, Malformed Input, System Boundary
Strategy: Risk Bet, Domain, Measures
Test Data: Per-test Fixture, Shared Fixture, Fixture Ownership
Test Doubles: Fake's Contract, Interaction Check, Double Boundary
Unit Tests: Equivalence Partitioning, Boundary Values, Determinism, Assumes

GUIDES
accessibility-testing/scan-plus-keyboard = Combine automated scans with keyboard and screen-reader tests
e2e/select-by-role-and-keep-journeys-small = Select by role and keep end-to-end journeys small
exploratory/charter-every-session = Charter every session and record unfamiliar outputs
flaky/quarantine-with-owner-and-date = Quarantine flaky tests with an owner and a date
integration/test-against-real-dependencies = Test against real collaborators at the dependency boundary
performance-testing/model-traffic-and-set-thresholds = Model production traffic and set pass/fail thresholds
security-testing/test-authorization-per-object = Test authorization per role and per object; send malformed input
strategy/risk-based-with-measures = Test by risk and read coverage as a symptom
test-data/per-test-fixtures-with-ownership = Use per-test fixtures and assign fixture ownership
test-doubles/contract-and-boundary = Keep doubles in sync and seal the test boundary
unit-tests/partition-boundary-determinism = Partition inputs, test boundaries, and keep tests deterministic

PAYLOADS
lucid laws qa-testing/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show qa-testing/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
