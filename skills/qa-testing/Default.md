---
type: principle
priority: consult
---

# Default

**The default answer is the average answer, and the average answer is not shipped.**

The first answer that comes to mind is the average of everything already made in this craft, and it feels right because it is familiar. Name that default in one line before acting. Then name its well-known opposite: that is the second answer, and it is a default too. Refuse both unless the case truly asks for one, and move instead to a third answer that comes from a fact of this case — its project, audience, constraints or odd details. A choice that could only belong here is the goal; a choice that could belong anywhere is the default wearing new clothes. Do not swap one cliche for its opposite, and do not treat the escape as a habit: if the move you are making is the move you made last time, it is a default now. This loop governs only choices left open. Where no choice is open, or the user asked for the plain standard version, it passes silently. In this domain the loop is consulted at judgement points, above the floors named in the table below. The principles are divided between floors, which are never traded away, and guidance, which describes the standard treatment. Where a choice is genuinely open, name the default in one line, check it against the facts of this case, and move only where a case reason says to; concluding that the standard choice is right is a valid outcome when the reason is this case's, stated in one sentence.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Accessibility Testing](Accessibility Testing/Accessibility Testing.md) | The standard treatment (Automated: An automated scan sees the mechanically checkable third.) — until the bend: Nobody on the team uses a screen reader daily — the automated third passes and the walk is a sighted tester's guess reported as a finding. | The component's floors; its bend states where the standard gives |
| [E2e](E2e/E2e.md) | The standard treatment (Assembly: An end-to-end test buys assembly evidence, not logic coverage.) — until the bend: The copy and layout change by experiment — role and label selectors are moving targets, and the suite's cost is maintenance, not runtime. | The component's floors; its bend states where the standard gives |
| [Exploratory](Exploratory/Exploratory.md) | The standard treatment (Charter: A charter is a bet about where the risk is.) — until the bend: The risk is not yet known — a charter written from ignorance tests the tester's assumptions, so the first pass has to be unstructured. | The component's floors; its bend states where the standard gives |
| [Flaky](Flaky/Flaky.md) | The standard treatment (Flake: A flake outside the repository cannot be fixed by editing the test.) — until the bend: The flake is in shared infrastructure you do not own — quarantine becomes permanent, and the test should be removed or the environment pinned. | The component's floors; its bend states where the standard gives |
| [Integration](Integration/Integration.md) | The standard treatment (Dependency: A dependency that cannot be stood up limits the question to shape.) — until the bend: The real dependency cannot run in the test — a payment provider or a mainframe — and a contract test proves the shape, not the behaviour. | The component's floors; its bend states where the standard gives |
| [Performance Testing](Performance Testing/Performance Testing.md) | The standard treatment (Load: A load model transfers only if the data transfers.) — until the bend: The test environment's data volume differs from production — the query plans differ, and the test measures a system nobody runs. | The component's floors; its bend states where the standard gives |
| [Security Testing](Security Testing/Security Testing.md) | The standard treatment (Authorization: Authorization defects live between the collection and the object.) — until the bend: The system is third-party or regulated — probing it is a contract violation, and the work becomes a review of the vendor's evidence. | The component's floors; its bend states where the standard gives |
| [Strategy](Strategy/Strategy.md) | The standard treatment (Bet: A test is a bet about which failure would matter.) — until the bend: The domain is new and the risk map is a guess — the strategy then tests the team's assumptions about risk rather than the risk. | The component's floors; its bend states where the standard gives |
| [Test Data](Test Data/Test Data.md) | The standard treatment (Fixture: A fixture hidden in a file hides which field mattered.) — until the bend: The state is expensive to create — a provisioned tenant or a signed document — and per-test creation dominates the runtime. | The component's floors; its bend states where the standard gives |
| [Test Doubles](Test Doubles/Test Doubles.md) | The standard treatment (Double: A double is a stand-in with a specific job.) — until the bend: The dependency's own behaviour is the subject — a fake asserts your model of the database, and the model is what is wrong. | The component's floors; its bend states where the standard gives |
| [Unit Tests](Unit Tests/Unit Tests.md) | The standard treatment (Assumes: One assertion per test assumes the requirement is one fact.) — until the bend: The behaviour is a sequence of interactions — splitting it into one assertion per test removes the ordering that is the requirement. | The component's floors; its bend states where the standard gives |

→ Consult this principle at every judgement point in this domain: name the default, check it against the floors below and the facts of this case, and keep or move from it for a stated case reason.

Stated by [QA Testing](SKILL.md).
