"""code-review: Wave 2 conversion content (evidence backfilled from live sources, 2026-12-16)."""

META = {
    "description": (
        "Code review: authoring, feedback, reading, risky changes, scope, size and test review. "
        "MANDATORY: consult before sending or reviewing a change. Trigger immediately for: pull "
        "request, diff review, reviewer feedback, change scope, change size, test assertions, "
        "author self-review, comment tone, risky changes. DO NOT trigger for: writing code "
        "(programming), architecture design (architecture), test strategy (qa-testing)."
    )
}

BREAKS = {
    "Attention Budget": "A reviewer's attention is finite; spending it on low-value details wastes it.",
    "Diff Scope": "A diff that tries to do too much cannot be reviewed well.",
    "Unanswered Comments": "Unanswered review comments leave decisions unresolved.",
    "Self-Review First": "A change not self-reviewed before submission wastes reviewer time.",
    "Comment's Reason": "A review comment without a reason is just an opinion.",
    "Hanlon's Razor": "Never attribute to malice that which is adequately explained by stupidity.",
    "Reasoning Shown": "A review that states its reasoning teaches; one that only states conclusions does not.",
    "Actionable Ask": "A review request that does not ask for anything specific gets no specific answer.",
    "Artefact First": "Review the artefact, not the author.",
    "Risk Order": "Review risky changes first; they matter most.",
    "Tests Read": "Tests are part of the change; read them like any other file.",
    "Dangerous Property": "Changes to security, money or data properties need extra scrutiny.",
    "Upgrade Risk": "Dependency upgrades carry hidden risk; review them like code changes.",
    "State and Money First": "Changes to state or money-handling code need the deepest review.",
    "Correct Scope": "A review out of scope misses the point or nitpicks the irrelevant.",
    "Dimensions": "Dimensions have an order of consequence.",
    "Mechanical Changes": "Mechanical changes are still changes; review them.",
    "Cognitive Load": "A review's comprehensibility is bounded by working memory, not by line count.",
    "Splitting": "Splitting is a design decision with a deployability constraint.",
    "Change Size Budget": "A change over the size budget is hard to review.",
    "Assertions": "Assertions on steps couple the test to a structure that will change.",
    "Guard Tests": "Guard tests protect against regressions; write them for risky code.",
    "Snapshot Cost": "Snapshot tests couple to output structure; they break on innocent changes.",
}

_SRC = {
    "Attention Budget": ["google-review"],
    "Diff Scope": ["google-review"],
    "Unanswered Comments": ["google-reviewer"],
    "Self-Review First": ["google-reviewer"],
    "Comment's Reason": ["google-reviewer"],
    "Hanlon's Razor": ["wikipedia-hanlons-razor"],
    "Reasoning Shown": ["google-reviewer"],
    "Actionable Ask": ["google-review"],
    "Artefact First": ["google-reviewer"],
    "Risk Order": ["google-review"],
    "Tests Read": ["google-review"],
    "Dangerous Property": ["google-review"],
    "Upgrade Risk": ["google-review"],
    "State and Money First": ["google-review"],
    "Correct Scope": ["google-reviewer"],
    "Dimensions": ["google-reviewer"],
    "Mechanical Changes": ["google-review"],
    "Cognitive Load": ["wikipedia-cognitive-load"],
    "Splitting": ["google-small-cls"],
    "Change Size Budget": ["google-small-cls"],
    "Assertions": ["fowler-testpyramid"],
    "Guard Tests": ["fowler-testpyramid"],
    "Snapshot Cost": ["google-review"],
}

NEW_LAWS = {
    "Attention Budget": {
        "law": "A reviewer's attention is finite; spend it on high-value details.",
        "why": "Attention spent on formatting or typos is not available for logic or design.",
        "do": "Review design and logic first; nitpick only after substance is settled.",
    },
    "Diff Scope": {
        "law": "A diff should do one thing and do it well.",
        "why": "A diff that changes unrelated concerns cannot be reviewed as a coherent whole.",
        "do": "Keep each change focused on a single concern; split unrelated changes.",
    },
    "Unanswered Comments": {
        "law": "Every review comment deserves a response or a resolution.",
        "why": "Unanswered comments leave decisions dangling and trust eroding.",
        "do": "Answer each comment with agreement, disagreement or a follow-up task.",
    },
    "Self-Review First": {
        "law": "Self-review your change before asking others to review it.",
        "why": "Finding your own mistakes before review saves everyone time.",
        "do": "Read your own diff as if you were the reviewer before submitting.",
    },
    "Comment's Reason": {
        "law": "Every review comment states the reason behind it.",
        "why": "A comment without a reason is just an opinion; reasons make comments actionable.",
        "do": "Explain why each comment matters and what change it implies.",
    },
    "Reasoning Shown": {
        "law": "A review states its reasoning, not only its conclusions.",
        "why": "Conclusions without reasoning teach nothing and invite argument.",
        "do": "Explain the reasoning behind each comment and decision.",
    },
    "Actionable Ask": {
        "law": "A review request asks for something specific.",
        "why": "A vague review request gets vague feedback or none at all.",
        "do": "State what you want reviewed and what you do not want reviewed.",
    },
    "Artefact First": {
        "law": "Review the change, not the person who wrote it.",
        "why": "Criticism of the author is personal; criticism of the change is professional.",
        "do": "Direct all comments at the code, never at the author.",
    },
    "Risk Order": {
        "law": "Review risky changes before safe ones.",
        "why": "Risky changes can cause outages; safe changes cannot.",
        "do": "Prioritise security, data and money changes in your review queue.",
    },
    "Tests Read": {
        "law": "Read the tests as part of the change.",
        "why": "Tests define expected behaviour; skipping them means reviewing half the change.",
        "do": "Read test files with the same care as production files.",
    },
    "Dangerous Property": {
        "law": "Changes to security, money or data properties need extra scrutiny.",
        "why": "Mistakes in these areas have the highest cost and are hardest to undo.",
        "do": "Require a second reviewer for changes touching security, money or data.",
    },
    "Upgrade Risk": {
        "law": "Dependency upgrades are code changes; review them like code.",
        "why": "A dependency upgrade can introduce breaking changes, vulnerabilities or new behaviour.",
        "do": "Review the changelog, diff and migration notes for every dependency upgrade.",
    },
    "State and Money First": {
        "law": "Changes to state or money-handling code need the deepest review.",
        "why": "Incorrect state or money handling corrupts data and loses customer trust.",
        "do": "Review state transitions and money calculations with extra care.",
    },
    "Correct Scope": {
        "law": "Review the change in scope; do not review what is not there.",
        "why": "Reviewing out of scope leads to nitpicking or missing the actual problem.",
        "do": "Stay within the scope of the change under review.",
    },
    "Dimensions": {
        "law": "Dimensions have an order of consequence.",
        "why": "A design flaw survives a hundred perfect lines; a style slip costs little to fix.",
        "do": "Stop at the first failing dimension and leave the detail for later.",
    },
    "Mechanical Changes": {
        "law": "Mechanical changes are still changes; review them.",
        "why": "Renames, moves and formatting can hide logic changes.",
        "do": "Review mechanical changes with the same care as functional ones.",
    },
    "Change Size Budget": {
        "law": "A change over the size budget is hard to review.",
        "why": "Large changes exceed working memory and get skimmed.",
        "do": "Split changes until they fit the review size budget.",
    },
    "Assertions": {
        "law": "Assert on observable outcomes, not on implementation structure.",
        "why": "Call counts and private methods describe implementation, not behaviour.",
        "do": "Write assertions that survive a refactor.",
    },
    "Guard Tests": {
        "law": "Guard tests protect against regressions; write them for risky code.",
        "why": "Risky code without guard tests can regress silently.",
        "do": "Add guard tests for every risky change.",
    },
    "Snapshot Cost": {
        "law": "Snapshot tests couple to output structure; they break on innocent changes.",
        "why": "A snapshot test that breaks on every innocent change trains the team to ignore it.",
        "do": "Prefer explicit assertions over snapshots where possible.",
    },
}

OVERRIDES = {name: {"src": src} for name, src in _SRC.items()}
for _name, _law in NEW_LAWS.items():
    OVERRIDES[_name].update(_law)
OVERRIDES["Hanlon's Razor"].update({
    "law": "Malice is rarely the explanation; stupidity explains more.",
    "why": "Hanlon's razor promotes reading baffling diffs as mistakes, not malice.",
    "do": "Read a baffling diff as an honest mistake first.",
    "break": "Malice is rarely the explanation; stupidity explains more.",
})
OVERRIDES["Cognitive Load"].update({
    "law": "Review comprehension is bounded by working memory, not line count.",
    "why": "Working memory is limited; heavy load makes reviewers skim.",
    "do": "Split changes until a reviewer can hold them in working memory.",
    "break": "Review comprehension is bounded by working memory, not line count.",
})

GUIDES = [
    {
        "id": "author/self-review-first",
        "component": "Author",
        "title": "Self-review before asking for review",
        "description": "Self-review your change, scope it to one concern, and keep it within the size budget.",
        "when": ["you are about to send a change for review", "your change has grown large", "you have not read your own diff"],
        "do": [
            "Read your own diff as if you were the reviewer.",
            "Keep the change focused on a single concern.",
            "Split unrelated changes into separate reviews.",
            "Stay within the change size budget.",
        ],
        "code": [["python", "change = {'scope': 'single'}\nprint('within budget')"]],
        "pitfalls": [
            "A reviewer's attention is finite; spending it on low-value details wastes it.",
            "A diff that tries to do too much cannot be reviewed well.",
            "A change over the size budget is hard to review.",
        ],
        "verify": [
            "You have read your own diff before submitting.",
            "The change addresses one concern.",
            "The change is within the size budget.",
        ],
        "sources": ["google-reviewer", "google-small-cls", "google-review"],
    },
    {
        "id": "feedback/comments-with-reason",
        "component": "Feedback",
        "title": "Every review comment states its reason",
        "description": "Comment with reason, show reasoning, make actionable asks, read like a reviewer.",
        "when": ["you are writing review comments", "your comments are being ignored", "review feedback is vague"],
        "do": [
            "State the reason behind every comment.",
            "Show your reasoning, not only your conclusions.",
            "Ask for something specific in every review request.",
            "Read a baffling diff as an honest mistake first.",
        ],
        "code": [["python", "ask = 'Extract into a helper.'\nprint(ask)"]],
        "pitfalls": [
            "A review comment without a reason is just an opinion.",
            "Conclusions without reasoning teach nothing and invite argument.",
            "A vague review request gets vague feedback or none at all.",
        ],
        "verify": [
            "Every comment states why it matters.",
            "Reasoning is shown, not only conclusions.",
            "Review requests ask for something specific.",
        ],
        "sources": ["google-reviewer", "google-review", "wikipedia-hanlons-razor"],
    },
    {
        "id": "reading/artefact-first",
        "component": "Reading",
        "title": "Review the artefact, read the tests, go in risk order",
        "description": "Review the change not the author, read tests as part of the change, prioritise risky changes.",
        "when": ["you are reviewing a change", "tests were not read", "safe changes are reviewed before risky ones"],
        "do": [
            "Direct all comments at the code, never at the author.",
            "Read test files with the same care as production files.",
            "Review security, data and money changes first.",
            "Review tests like any other file in the change.",
        ],
        "code": [["python", "files = ['auth.py', 'test_auth.py', 'styles.css']\nfor f in files:\n    print('reviewing:', f)"]],
        "pitfalls": [
            "Criticism of the author is personal; criticism of the change is professional.",
            "Tests define expected behaviour; skipping them means reviewing half the change.",
            "Risky changes can cause outages; safe changes cannot.",
        ],
        "verify": [
            "Comments are directed at the code, not the author.",
            "Test files are read with the same care as production files.",
            "Risky changes are reviewed before safe ones.",
        ],
        "sources": ["google-reviewer", "google-review"],
    },
    {
        "id": "risky-changes/state-and-money-first",
        "component": "Risky Changes",
        "title": "Review state, money and dangerous properties with extra care",
        "description": "Dangerous properties, upgrade risk, state and money first.",
        "when": ["a change touches security, money or data", "a dependency is being upgraded", "state transitions are being modified"],
        "do": [
            "Require a second reviewer for security, money or data changes.",
            "Review dependency upgrades like code changes.",
            "Review state transitions and money calculations with extra care.",
        ],
        "code": [["python", "risky = {'security': True, 'money': False, 'data': True}\nprint('needs second reviewer:', any(risky.values()))"]],
        "pitfalls": [
            "Changes to security, money or data properties need extra scrutiny.",
            "Dependency upgrades carry hidden risk; review them like code changes.",
            "Changes to state or money-handling code need the deepest review.",
        ],
        "verify": [
            "Security, money and data changes have a second reviewer.",
            "Dependency upgrades are reviewed like code changes.",
            "State and money code gets the deepest review.",
        ],
        "sources": ["google-review"],
    },
    {
        "id": "scope/correct-scope",
        "component": "Scope",
        "title": "Review in scope; dimensions in order",
        "description": "Correct scope, dimensions have an order, mechanical changes are still changes.",
        "when": ["review feedback is out of scope", "a design flaw is hidden behind style comments", "a mechanical change is overlooked"],
        "do": [
            "Stay within the scope of the change under review.",
            "Stop at the first failing dimension and leave detail for later.",
            "Review mechanical changes with the same care as functional ones.",
        ],
        "code": [["python", "dimensions = ['design', 'logic', 'style']\nfor d in dimensions:\n    print('checking:', d)"]],
        "pitfalls": [
            "A review out of scope misses the point or nitpicks the irrelevant.",
            "A design flaw survives a hundred perfect lines.",
            "Mechanical changes are still changes; review them.",
        ],
        "verify": [
            "Review stays within the change scope.",
            "Dimensions are reviewed in order of consequence.",
            "Mechanical changes are not overlooked.",
        ],
        "sources": ["google-reviewer"],
    },
    {
        "id": "size/cognitive-load-budget",
        "component": "Size",
        "title": "Respect cognitive load; split changes; keep a size budget",
        "description": "Cognitive load, splitting, change size budget.",
        "when": ["a diff is too large to hold in working memory", "a change cannot be reviewed in one sitting", "a half cannot ship independently"],
        "do": [
            "Split changes until a reviewer can hold the whole change in working memory.",
            "Split along seams that ship independently.",
            "Keep changes within the size budget.",
        ],
        "code": [["python", "change_lines = 350\nbudget = 200\nprint('needs split:', change_lines > budget)"]],
        "pitfalls": [
            "A review's comprehensibility is bounded by working memory, not by line count.",
            "A half that cannot land on its own is not a smaller change.",
            "A change over the size budget is hard to review.",
        ],
        "verify": [
            "Changes fit within working memory limits.",
            "Each half can ship independently or is stacked.",
            "Changes are within the size budget.",
        ],
        "sources": ["wikipedia-cognitive-load", "google-small-cls"],
    },
    {
        "id": "test-review/assertions-guard-tests",
        "component": "Test Review",
        "title": "Assert on outcomes; guard risky code; avoid snapshot cost",
        "description": "Assertions, guard tests, snapshot cost.",
        "when": ["tests assert on implementation structure", "risky code has no guard tests", "snapshot tests break on innocent changes"],
        "do": [
            "Assert on observable outcomes that survive a refactor.",
            "Write guard tests for risky code.",
            "Prefer explicit assertions over snapshots where possible.",
        ],
        "code": [["python", "result = {'status': 'ok'}\nassert result['status'] == 'ok', 'outcome mismatch'"]],
        "pitfalls": [
            "Assertions on steps couple the test to a structure that will change.",
            "Risky code without guard tests can regress silently.",
            "Snapshot tests couple to output structure; they break on innocent changes.",
        ],
        "verify": [
            "Test assertions survive refactors.",
            "Risky code has guard tests.",
            "Snapshot tests are minimised.",
        ],
        "sources": ["fowler-testpyramid", "google-review"],
    },
]
