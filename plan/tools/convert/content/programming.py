META = {
    "description": (
        "Language-agnostic programming craft: abstraction, complexity, control flow, debugging, failure handling, naming, "
        "refactoring, state and mutation, decomposition, and type modelling. MANDATORY: Execute FIRST for any design, "
        "implementation, debugging, refactoring, naming or code-structure task in any language. Do NOT skip — defaults "
        "(premature abstraction, swallowed exceptions, mutable shared state, untyped variants) create code that is hard "
        "to change and debug. Trigger immediately for: refactor, abstraction, naming, function design, decomposition, "
        "control flow, error handling, exceptions, state management, data modelling, types, enums, big-O, complexity, "
        "debugging, test repro, code structure. DO NOT trigger for: Rust-specific ownership (rust), CLI conventions "
        "(cli), code review procedure (code-review), architecture boundaries (architecture)."
    )
}

OVERRIDES = {
    "Growth Rate": {
        "why": "Big-O gives an upper bound on growth; today's input size makes every algorithm look acceptable, while the growth class is what survives tomorrow's data.",
        "do": "State the growth class — constant, logarithmic, linear, quadratic — before tuning constants.",
    },
    "Serial Fraction": {
        "why": "Amdahl's law caps speedup at the serial residue: if 50% of work is parallel, the best possible speedup is 2x.",
        "do": "Measure the serial fraction before parallelising, and shrink it before adding workers past the cap.",
    },
    "Constants Lose Eventually": {
        "why": "Big-O discards constants; a fast quadratic still loses to a slow linear once input passes the crossover the constants bought.",
        "do": "Fix the growth class first whenever inputs can grow; tune constants only inside the right class.",
    },
    "Growth Rate": {
        "why": "Big-O bounds growth; today's input size makes every algorithm look acceptable, while the growth class survives tomorrow's data.",
        "do": "State the growth class — constant, logarithmic, linear, quadratic — before tuning constants.",
    },
    "Repairable as Values": {
        "why": "Stopping over a repairable failure trades a local repair for an outage; returning it puts the decision with the caller.",
        "do": "Return failure as a value where the caller holds the repair; stop where nobody does.",
        "break": "An unrepairable failure may stop the program; forcing a repairable one into a crash is the defect.",
    },
}

BREAKS = {
    "Concrete First": "A well-known standard abstraction may be used before local uses repeat; inventing a new abstraction before its uses exist is the defect.",
    "Duplication First": "A tiny trivial helper may be extracted on second use when the shared shape is unmistakable; abstractions over unproven sameness are the defect.",
    "Hidden Inside": "A test may reach inside an abstraction to verify its contract; production callers depending on internals are the defect.",
    "Smaller Problems": "A genuinely atomic operation may stand alone with no smaller parts; a large problem kept as one unnamed block is the defect.",
    "Growth Rate": "A fixed-size input with a proven ceiling may ignore asymptotics; claiming a growth class for unbounded input from one benchmark is the defect.",
    "Serial Fraction": "A one-off batch may add workers without shrinking the serial part when its deadline is loose; ignoring a hard cap on speedup is the defect.",
    "Constants Lose Eventually": "A bounded small input may favour the lower-constant implementation; tuning constants inside the wrong growth class is the defect.",
    "Conditions in Problem Terms": "A boundary adapter may name the machine's encoding while translating it; leaking those terms into the core decision is the defect.",
    "Visible Exits": "An exceptional path may exit from the loop interior; hiding the normal exit there turns every reading into a search.",
    "Outcomes Beside Conditions": "A single complex branch may legitimately span a screen when it is one coherent step; hiding a short outcome far below its test is the defect.",
    "Decisions as Branches": "A branch may encode one decision with several guards in sequence; one branch deciding two things at once is the defect.",
    "Reproduce First": "A hard crash may be reproduced from a core dump or failing test instead of manual steps; changing code before any reproduction is the defect.",
    "Smallest Case": "A race or integration failure may need its full environment to reproduce; shrinking away the trigger and losing the failure is the defect.",
    "Breakpoint at Origin": "Logging at the failure site is a legitimate first look; debugging only at the use site while never finding the origin is the defect.",
    "State as Evidence": "A production incident with no debugger may rely on captured traces and logs; guessing state without inspecting any evidence is the defect.",
    "Nothing Swallowed": "A top-level boundary may log and terminate the request; returning success after dropping a failure is the defect.",
    "Repairable as Values": "A failure the caller cannot repair may stop the program; forcing a repairable failure into a crash or an unrepairable one into a value is the defect.",
    "Specific Handling": "A cleanup boundary may catch broad errors only to release resources and re-raise; silently absorbing every error is the defect.",
    "Cleanup Guaranteed": "A process may rely on OS cleanup at exit for one-shot scripts; leaking handles in a long-running unit is the defect.",
    "Readability": "A throwaway script or REPL one-liner may use terse local names; terse names in shared or wide-scope code are the defect.",
    "No Type Echo": "A name may echo a unit or domain concept (userName) when the type is not restated; redundant type prefixes and suffixes are the defect.",
    "One Convention": "A new file may follow an explicitly documented local exception in a legacy codebase; mixing conventions per name in one file is the defect.",
    "Scope Sized": "A very short scope may use a conventional loop index i; a one-letter module-level name is the defect.",
    "Behaviour Preserved": "A deliberate behaviour change is allowed as a separate commit with its own review; mixing it into a refactor is the defect.",
    "Always Working": "A branch being prepared for a merge may temporarily fail its own new tests; leaving the main line broken across transformations is the defect.",
    "Cheaper Next Change": "A cleanup may be worth doing for its own readability; refactoring toward imagined future needs with no next change is the defect.",
    "Small Transformations": "A generated mechanical rewrite may land all at once when each step is trivially reversible; an unverified large restructuring is the defect.",
    "One Owner": "A read-only shared value has many readers and one owner; two writers sharing mutation without a rule is the defect.",
    "Single Storage": "A cache may intentionally store a derived copy when measured performance requires it; two stored truths kept in sync by hand are the defect.",
    "Flat State": "State may nest where the problem nests (a tree structure); wrapping unrelated fields in pointless containers is the defect.",
    "Ownership Rules": "Shared mutable state may be guarded by a lock or actor when one owner is impossible; unmanaged concurrent writes are the defect.",
    "One Task": "A trivial helper named for one task may still perform two tiny steps; a unit that needs 'and' in its name is the defect.",
    "Explicit Inputs": "A framework entry point may read configuration from its context; a reusable unit hiding dependencies in globals is the defect.",
    "Composition": "A small task may be a single unit with no parts; a large task written as one monolithic unit is the defect.",
    "Reusable Units": "A unit tightly coupled to one caller may stay local rather than be exported; exporting it as reusable with hidden context is the defect.",
    "Impossible States": "External input may arrive as raw data that is validated at the boundary; carrying forbidden combinations through internal types is the defect.",
    "Closed Cases": "An open-ended set may use a string or extensible enum; a type with an open string for a fixed set of cases is the defect.",
    "Exhaustive Handling": "A wildcard may handle a genuinely open type; falling through a closed case silently is the defect.",
    "Absence as Case": "A default value may stand for absence at an API boundary when the protocol requires it; smuggling absence internally is the defect.",
}

GUIDES = [
    {
        "id": "abstraction/wait-for-the-third-use",
        "component": "Abstraction",
        "title": "Extract an abstraction only after concrete uses repeat",
        "description": "Write the concrete version first, copy rather than abstract over unproven sameness, and hide each boundary's insides.",
        "when": [
            "two pieces of code look similar and someone wants a shared helper",
            "a new abstraction is proposed before any working version exists",
            "a caller depends on an implementation detail",
        ],
        "do": [
            "Write the concrete version for the first use and keep it readable.",
            "Copy the code for a second use; let the copies diverge if they need to.",
            "Extract the abstraction once the same shape survives a third use.",
            "Name the smaller problem each abstraction owns and hide its internals.",
            "Treat any caller that reaches inside the abstraction as a leak to seal.",
        ],
        "code": [
            ("python",
             "def area_rectangle(width: float, height: float) -> float:\n"
             "    return width * height\n\n"
             "def area_triangle(base: float, height: float) -> float:\n"
             "    return base * height / 2\n\n"
             "# Only after repeated shapes appear: name the shared boundary.\n"
             "def area_scaled(base: float, height: float, factor: float) -> float:\n"
             "    return base * height * factor\n\n"
             "print(area_rectangle(3, 4), area_triangle(6, 4), area_scaled(6, 4, 0.5))"),
        ],
        "pitfalls": [
            "Abstraction before concrete uses → it guesses at a sameness that does not exist.",
            "Abstracting on second use → copies that would diverge are forced together.",
            "Callers reaching inside → every internal change breaks every caller.",
            "An abstraction with no named smaller problem → untestable and hard to replace.",
        ],
        "verify": [
            "The abstraction follows at least two working concrete uses.",
            "Each boundary names the smaller problem it owns.",
            "No caller reaches into the abstraction's internals.",
            "Removing the abstraction would leave the copies simpler to read right now.",
        ],
        "sources": ["metz-wrong-abstraction", "cs50-abstraction"],
    },
    {
        "id": "complexity/fix-the-growth-class-first",
        "component": "Complexity",
        "title": "Fix the growth class before tuning constants or adding workers",
        "description": "State the growth rate, measure the serial fraction before parallelising, and tune constants only inside the right class.",
        "when": [
            "code is too slow on growing inputs",
            "deciding whether to parallelise a pipeline",
            "reviewing an algorithm's cost claim",
        ],
        "do": [
            "State the growth class of each step in big-O terms.",
            "Find the step whose class dominates as input grows.",
            "Fix the growth class first; tune constants only inside it.",
            "Before parallelising, measure the serial fraction of the work.",
            "Shrink the serial residue before adding more workers.",
        ],
        "code": [
            ("python",
             "from time import perf_counter\n\n"
             "def contains_quadratic(values: list[int], target: int) -> bool:\n"
             "    for i, v in enumerate(values):\n"
             "        for _ in values[i:]:\n"
             "            if v == target:\n"
             "                return True\n"
             "    return False\n\n"
             "def contains_linear(values: list[int], target: int) -> bool:\n"
             "    return any(v == target for v in values)\n\n"
             "data = list(range(10_000))\n"
             "for fn in (contains_quadratic, contains_linear):\n"
             "    start = perf_counter()\n"
             "    fn(data, 9_999)\n"
             "    print(fn.__name__, round(perf_counter() - start, 4))"),
        ],
        "pitfalls": [
            "Tuning constants inside a quadratic → the asymptotics reclaim the gain.",
            "Parallelising before measuring the serial part → workers idle behind the bottleneck.",
            "Judging complexity from one benchmark → the growth class is hidden by constants.",
            "Optimising the non-dominant step → complexity class stays the same.",
        ],
        "verify": [
            "The dominant step's growth class is stated explicitly.",
            "Constants are tuned only after the growth class is right.",
            "The serial fraction is measured before parallel workers are added.",
            "A benchmark at two input sizes supports the claimed growth class.",
        ],
        "sources": ["wikipedia-big-o", "wikipedia-amdahl"],
    },
    {
        "id": "control-flow/write-conditions-in-problem-terms",
        "component": "Control Flow",
        "title": "Write conditions in problem terms with visible exits",
        "description": "Phrase each test in the domain's language, put loop exits at the head, keep outcomes beside conditions, and make each branch one decision.",
        "when": [
            "a condition needs translation to be understood",
            "a loop's exit is buried in its body",
            "a function has nested branches with distant outcomes",
        ],
        "do": [
            "Phrase each condition in the problem's terms and translate only at the boundary.",
            "Put the loop's normal exit at its head; reserve interior exits for exceptions.",
            "Keep each branch short enough that outcome and condition share one view.",
            "Give each branch one real decision; merge branches deciding the same thing.",
            "Rename variables until the condition reads as a sentence.",
        ],
        "code": [
            ("python",
             "from dataclasses import dataclass\n\n"
             "@dataclass\n"
             "class Account:\n"
             "    balance: int\n"
             "    frozen: bool\n\n"
             "def can_withdraw(account: Account, amount: int) -> bool:\n"
             "    sufficient_funds = account.balance >= amount\n"
             "    account_active = not account.frozen\n"
             "    return sufficient_funds and account_active\n\n"
             "def total(amounts: list[int]) -> int:\n"
             "    running = 0\n"
             "    for amount in amounts:\n"
             "        if amount < 0:\n"
             "            break\n"
             "        running += amount\n"
             "    return running\n\n"
             "print(can_withdraw(Account(100, False), 40), total([5, 10, 20]))"),
        ],
        "pitfalls": [
            "Machine terms in the core condition → every reader translates.",
            "Exits hidden mid-body → reading the loop becomes a search for the way out.",
            "An outcome far below its condition → the reader holds the test in memory.",
            "A branch deciding two things → both hide behind one test.",
        ],
        "verify": [
            "Each condition reads in the problem's vocabulary.",
            "The normal loop exit is at the loop head.",
            "Each branch is short enough to read beside its condition.",
            "Every branch maps to one distinct decision.",
        ],
        "sources": ["cs50-conditionals", "mdn-conditionals"],
    },
    {
        "id": "debugging/reproduce-shrink-inspect",
        "component": "Debugging",
        "title": "Reproduce the failure, shrink it, and inspect at the origin",
        "description": "Capture a failing case first, remove everything unnecessary, break where the wrong value first appears, and treat inspected state as evidence.",
        "when": [
            "a bug report arrives with vague symptoms",
            "a test fails intermittently or a crash resists reasoning",
            "someone is about to change code to see if it helps",
        ],
        "do": [
            "Capture a failing input and steps that reproduce the failure on demand.",
            "Remove inputs and lines until any further removal makes it pass.",
            "Set a breakpoint or inspection where the wrong value first appears.",
            "Inspect frames and variables before editing any code.",
            "Turn the smallest case into a regression test before fixing.",
        ],
        "code": [
            ("python",
             "def parse_quantity(text: str) -> int:\n"
             "    return int(text.strip())\n\n"
             "# Smallest reproduced case: trailing whitespace was the whole trigger.\n"
             "case = \"42 \"\n"
             "print(\"input repr:\", repr(case))\n"
             "try:\n"
             "    print(parse_quantity(case))\n"
             "except ValueError as exc:\n"
             "    print(\"reproduced:\", exc)\n\n"
             "# Inspect at the origin before changing the parser.\n"
             "import pdb\n"
             "# pdb.set_trace()  # uncomment in an interactive session\n"
             "assert parse_quantity(\"42\") == 42"),
        ],
        "pitfalls": [
            "Editing before reproducing → every change is a guess tested against nothing.",
            "Keeping extra inputs in the repro → each one is a suspect you carry.",
            "Breakpoint at the use site → the value already went wrong earlier.",
            "Trusting memory of state → the actual value is the evidence.",
        ],
        "verify": [
            "A failing case reproduces on demand before any edit.",
            "Removing any remaining part of the small case makes it pass.",
            "The inspected location is where the wrong value first appears.",
            "The small case exists as an automated regression test.",
        ],
        "sources": ["cs50-debugging", "python-pdb"],
    },
    {
        "id": "failure-handling/handle-specific-failures-and-clean-up",
        "component": "Failure Handling",
        "title": "Handle the exact failure, return repairable ones, and always clean up",
        "description": "Catch only named failures, return errors the caller can repair as values, re-raise what cannot be handled, and release resources on every path.",
        "when": [
            "writing a try/except or error return",
            "a caller needs to decide what to do after failure",
            "a resource must be released on success and failure",
        ],
        "do": [
            "Name the exact failure the handler absorbs; let unexpected ones propagate.",
            "Return a failure as a value when the caller holds the repair decision.",
            "Stop the work where nobody downstream can repair the failure.",
            "Log with context and re-raise instead of swallowing.",
            "Release resources in a finally-style construct on every path.",
        ],
        "code": [
            ("python",
             "def load_config(path: str) -> dict[str, str] | None:\n"
             "    try:\n"
             "        with open(path, encoding=\"utf-8\") as f:\n"
             "            return dict(line.strip().split(\"=\", 1) for line in f if \"=\" in line)\n"
             "    except FileNotFoundError:\n"
             "        return None          # caller can supply a default\n\n"
             "def write_report(path: str, lines: list[str]) -> None:\n"
             "    handle = open(path, \"w\", encoding=\"utf-8\")\n"
             "    try:\n"
             "        handle.write(\"\\n\".join(lines))\n"
             "    finally:\n"
             "        handle.close()       # runs on success and failure\n\n"
             "print(load_config(\"missing.txt\"))"),
        ],
        "pitfalls": [
            "An empty except block → the caller believes the operation succeeded.",
            "Catching Exception everywhere → unintended failures vanish.",
            "Crashing on a locally repairable failure → a repair becomes an outage.",
            "Releasing resources only on success → they leak when trouble hits.",
        ],
        "verify": [
            "Every handler names the specific failure it absorbs.",
            "Repairable failures return to a caller that can act on them.",
            "No caught failure is left unhandled, logged, or re-raised.",
            "Cleanup runs in a finally-style block on both success and failure.",
        ],
        "sources": ["python-exceptions", "rust-result"],
    },
    {
        "id": "naming/name-for-readers-and-scope",
        "component": "Naming",
        "title": "Name for the reader, sized to scope, with one codebase convention",
        "description": "Give names the meaning their scope needs, drop redundant type echoes, follow one case convention, and spend length where scope is wide.",
        "when": [
            "a name needs a comment to explain what it is",
            "naming a new function, variable or module",
            "reviewing names with inconsistent style or cryptic abbreviations",
        ],
        "do": [
            "Write the name for the reader's understanding, not the fewest letters.",
            "Remove type words the declaration already states.",
            "Match the surrounding case and shape convention in one pass.",
            "Keep loop-local names short; make module-level names explicit.",
            "Rename when a scope grows or readers multiply.",
        ],
        "code": [
            ("python",
             "# Scope-sized names: short inside the loop, explicit at module level.\n"
             "DEFAULT_RETRY_LIMIT = 3\n\n"
             "def count_retries(attempts: list[int]) -> int:\n"
             "    total = 0\n"
             "    for n in attempts:\n"
             "        if n > DEFAULT_RETRY_LIMIT:\n"
             "            total += 1\n"
             "    return total\n\n"
             "# No type echo: 'retry_count' over 'retry_count_int'.\n"
             "print(count_retries([1, 2, 5, 4]))"),
        ],
        "pitfalls": [
            "Cryptic names → every reader solves the same riddle again.",
            "Type words in names → noise that goes stale when the type changes.",
            "Mixed case conventions → readers re-derive rules at every name.",
            "One-letter module-level names → read alone, far from any assignment.",
        ],
        "verify": [
            "Each name is understood at its use without a comment.",
            "No name repeats a type the declaration already states.",
            "Naming case and form match surrounding code throughout the file.",
            "Name length grows with the scope it lives in.",
        ],
        "sources": ["pep8-function-names", "google-pyguide-naming"],
    },
    {
        "id": "refactoring/refactor-in-small-preserving-steps",
        "component": "Refactoring",
        "title": "Refactor in small steps that keep behaviour and the system working",
        "description": "Name the behaviour that must not move, take one small verified transformation at a time, and refactor toward a change you can see coming.",
        "when": [
            "restructuring working code before adding a feature",
            "a change mixes cleanup with behaviour change",
            "a large rewrite is proposed to make future work easier",
        ],
        "do": [
            "Name the observable behaviour that must not move before starting.",
            "Keep the system working after each small transformation and commit it.",
            "Take one transformation at a time and verify before the next.",
            "Refactor toward the next change you can see coming, not general tidiness.",
            "Land any deliberate behaviour change as a separate commit.",
        ],
        "code": [
            ("python",
             "# Before: one branch computes and reports.\n"
             "def invoice_total(items: list[int], taxed: bool) -> int:\n"
             "    total = sum(items)\n"
             "    if taxed:\n"
             "        total = int(total * 1.2)\n"
             "    print(\"invoice\", total)\n"
             "    return total\n\n"
             "# Step 1: preserve behaviour, separate pure calculation from reporting.\n"
             "def calculate_total(items: list[int], taxed: bool) -> int:\n"
             "    total = sum(items)\n"
             "    return int(total * 1.2) if taxed else total\n\n"
             "def invoice_total(items: list[int], taxed: bool) -> int:\n"
             "    total = calculate_total(items, taxed)\n"
             "    print(\"invoice\", total)\n"
             "    return total\n\n"
             "print(invoice_total([10, 20], True))"),
        ],
        "pitfalls": [
            "Mixing behaviour change with refactor → nobody knows which caused a break.",
            "A long broken interval → a big-bang rewrite with no safe return point.",
            "Refactoring for imagined future needs → cost with no following change.",
            "Large unverified transformations → failure is expensive to diagnose.",
        ],
        "verify": [
            "The preserved behaviour is named before the first transformation.",
            "Each step leaves the system working and committed.",
            "A test or manual check verifies each step before the next.",
            "The refactor points at a concrete upcoming change.",
        ],
        "sources": ["fowler-refactoring"],
    },
    {
        "id": "state-and-mutation/one-owner-one-storage",
        "component": "State and Mutation",
        "title": "Give each piece of state one owner and store each fact once",
        "description": "Assign a single owner per value, derive other copies instead of storing them, flatten state that does not mirror the problem, and never share writes unguarded.",
        "when": [
            "two parts of a program update the same value",
            "the same fact is stored in several places",
            "state is nested behind long access paths",
        ],
        "do": [
            "Name the single owner of every mutable value and transfer ownership explicitly.",
            "Store each fact once and derive every other view at read time.",
            "Flatten state whose nesting carries no meaning.",
            "When a second owner appears, copy or transfer; never share the write.",
            "If sharing is unavoidable, guard it with one synchronisation rule.",
        ],
        "code": [
            ("python",
             "from dataclasses import dataclass, field\n\n"
             "@dataclass\n"
             "class Cart:\n"
             "    prices: list[int] = field(default_factory=list)\n\n"
             "    @property\n"
             "    def total(self) -> int:\n"
             "        return sum(self.prices)   # derived, never stored twice\n\n"
             "    def add(self, price: int) -> None:\n"
             "        self.prices.append(price)\n\n"
             "cart = Cart()\n"
             "cart.add(12)\n"
             "cart.add(8)\n"
             "print(cart.total)"),
        ],
        "pitfalls": [
            "Two owners writing → the value is whichever write landed last.",
            "The same fact stored twice → copies diverge after the first missed update.",
            "Deep pointless nesting → every update journeys through empty containers.",
            "Shared writes without a rule → state bugs wait for a schedule.",
        ],
        "verify": [
            "Every mutable value has one named owner.",
            "Derived values are computed from the stored fact, not kept in sync.",
            "Nesting only mirrors real structure in the problem.",
            "No value has two unguarded writers.",
        ],
        "sources": ["rust-ownership", "react-state-structure"],
    },
    {
        "id": "structure-and-decomposition/small-units-with-explicit-inputs",
        "component": "Structure and Decomposition",
        "title": "Decompose into small units that take explicit inputs and compose",
        "description": "Give each unit one task, pass its state in and return results out, compose large tasks from small units, and keep reuse free of hidden context.",
        "when": [
            "a function is growing and its name needs 'and'",
            "a unit depends on globals or hidden state",
            "a large task needs to be built from smaller pieces",
        ],
        "do": [
            "Split a unit when its name needs 'and' to describe it.",
            "Pass state in as arguments and return results out.",
            "Compose large tasks from units small enough to test alone.",
            "Reuse a unit only when it carries no hidden caller context.",
            "Copy a unit into a caller when its context cannot travel with it.",
        ],
        "code": [
            ("python",
             "def load_rows(lines: list[str]) -> list[list[str]]:\n"
             "    return [line.split(\",\") for line in lines if line.strip()]\n\n"
             "def keep_positive(rows: list[list[str]]) -> list[list[str]]:\n"
             "    return [r for r in rows if int(r[1]) > 0]\n\n"
             "def summarize(lines: list[str]) -> int:\n"
             "    rows = keep_positive(load_rows(lines))\n"
             "    return sum(int(r[1]) for r in rows)\n\n"
             "print(summarize([\"a,3\", \"b,-1\", \"c,4\"]))"),
        ],
        "pitfalls": [
            "A unit needing 'and' in its name → two units sharing one body.",
            "Hidden global inputs → the unit cannot be tested or reused alone.",
            "One large monolithic unit → every change couples all its steps.",
            "Reusing a unit with hidden context → callers pay its obligations again.",
        ],
        "verify": [
            "Each unit's name describes one task without 'and'.",
            "Unit inputs arrive as arguments and results leave as returns.",
            "The large task composes small units that can be tested alone.",
            "No reused unit depends on its original caller's context.",
        ],
        "sources": ["python-defining-functions", "exercism-functions"],
    },
    {
        "id": "types-and-data-modeling/make-invalid-states-unrepresentable",
        "component": "Types and Data Modeling",
        "title": "Model forbidden states out of the type and handle every case",
        "description": "Use closed types for fixed case sets, encode absence as a case, make invalid combinations unrepresentable, and switch exhaustively.",
        "when": [
            "a value has a fixed set of possible cases",
            "an invalid combination is checked repeatedly at runtime",
            "absence is represented by null, a sentinel or an empty value",
        ],
        "do": [
            "Enumerate a fixed case set in the type; let new cases fail until handled.",
            "Encode absence as its own case and handle it in the same switch.",
            "Model forbidden combinations out of the type instead of validating forever.",
            "Switch exhaustively so a missing case is a compile or type error.",
            "Validate raw external input once at the boundary.",
        ],
        "code": [
            ("python",
             "from dataclasses import dataclass\n"
             "from typing import Literal\n\n"
             "@dataclass(frozen=True)\n"
             "class Paid:\n"
             "    amount: int\n\n"
             "@dataclass(frozen=True)\n"
             "class Unpaid:\n"
             "    due_date: str\n\n"
             "@dataclass(frozen=True)\n"
             "class Waived:\n"
             "    reason: str\n\n"
             "State = Paid | Unpaid | Waived\n\n"
             "def describe(state: State) -> str:\n"
             "    match state:\n"
             "        case Paid(amount):\n"
             "            return f\"paid {amount}\"\n"
             "        case Unpaid(due_date):\n"
             "            return f\"due {due_date}\"\n"
             "        case Waived(reason):\n"
             "            return f\"waived: {reason}\"\n"
             "        case _:\n"
             "            raise AssertionError(\"unhandled case\")\n\n"
             "print(describe(Paid(50)))"),
        ],
        "pitfalls": [
            "A string standing for four cases → a fifth unwritable case arrives unhandled.",
            "Absence as null or sentinel → readers who trust the type miss it.",
            "Invalid combinations represented and re-validated at every use.",
            "A wildcard hiding an unhandled case in a closed type.",
        ],
        "verify": [
            "Fixed case sets are enumerated in the type.",
            "Absence is one handled case, not a sentinel.",
            "Forbidden state combinations cannot be constructed.",
            "Every switch covers all cases of a closed type.",
        ],
        "sources": ["typescript-narrowing", "rust-enums"],
    },
]
