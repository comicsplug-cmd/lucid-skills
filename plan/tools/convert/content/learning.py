META = {
    "description": (
        "Learning and study technique: retrieval practice, spaced practice, interleaving, elaboration, dual coding, "
        "concrete examples, feedback. MANDATORY: Execute FIRST for any study plan, flashcard deck, course design, "
        "revision schedule or explanation of how to learn a topic. Do NOT skip — default advice (reread, highlight, "
        "cram) feels productive and barely works. Trigger immediately for: study plan, flashcard, Anki, spaced "
        "repetition, retrieval practice, active recall, testing effect, interleaving, elaboration, dual coding, "
        "worked example, revision, exam prep, teaching, explanation, memory. DO NOT trigger for: UI layout (ui), "
        "model training (machine-learning), documentation (technical-documentation)."
    )
}

OVERRIDES = {
    "Specific First": {
        "law": "Understanding begins with concrete, specific examples before the abstract idea is stated.",
        "why": "An abstraction slides off until a specific case has given it something to attach to; the concrete instance is the hook.",
        "do": "Open with a concrete worked case, then name the general rule it instantiates.",
        "break": "A learner who already holds the concept may start from the abstraction and use examples only to test it — experts can invert the order. Starting novices with the rule is the defect.",
        "src": ["wikipedia-worked-example", "ls-six-strategies-posters"],
    },
    "Examples Show Essentials": {
        "law": "A good example makes the essential features of the idea visible, not the surface details.",
        "why": "An example that highlights incidentals teaches the incidentals; the worked case must isolate what the concept actually is.",
        "do": "Pick examples where the defining features stand out, and say which features matter.",
        "break": "A deliberately messy authentic case may be used once the essentials are secure, to show how they hide in practice. Using a messy case to introduce the idea is the defect.",
        "src": ["wikipedia-worked-example"],
    },
}

BREAKS = {
    "Collect Many Examples": "One carefully chosen example can carry a simple idea; collect more when the idea has variants learners must recognise. Stopping at a single example for a varied concept is the defect.",
    "Combine Words and Visuals": "A purely verbal explanation is right when the material is inherently sequential or abstract (a proof, a legal clause) and a picture would add noise. Forcing decoration is the defect.",
    "Sketch to Retrieve": "Written recall is enough when the material is verbal and a sketch would be decoration; sketch when spatial or structural relations are what is being learned.",
    "Find the Visuals": "Generate a new visual when existing materials contain none that show the structure; mining is the default, not a prohibition.",
    "Ask How and Why": "A factual lookup needs no elaboration — asking why a date is that date wastes time. Self-questioning is for ideas with a mechanism.",
    "Details Link Ideas": "When time is short, a bare fact may be memorised without elaboration — say so and schedule review instead. Pretending a bare list is understood is the defect.",
    "Explain With Details": "A definition may be learned verbatim when the exam demands the exact wording; elaborate on top of it, not instead of it.",
    "Verify After Attempt": "A first exposure may show the worked answer immediately (the worked-example effect for novices); attempt-before-answer governs practice and testing.",
    "Errors Return Aggressively": "A card answered correctly twice in a row may be allowed to jump a box; strict return-to-box-1 is a policy, not a law of nature.",
    "Check for Accuracy": "In a timed mock exam, checking happens after the sitting, not during; check every recall session before it counts as studied.",
    "Switch Between Ideas": "Blocked practice is right for the first acquisition of a motor or procedural skill before interleaving; interleaving is for discriminating between related ideas.",
    "Vary the Order": "Keep a fixed order while the sequence itself is the thing being learned (a procedure's steps); vary it once the steps are known.",
    "Link While Switching": "Explicit linking can be silent during a timed test; the link is made in practice sessions, not in the exam.",
    "Bring to Mind": "Re-reading is acceptable for a first pass over unfamiliar material; retrieval is what builds durable memory after that.",
    "Practice Bringing to Mind": "Recognition is the right task when the goal is recognition (identifying a face, picking a known formula from a list).",
    "Recall Then Check": "Checking may be deferred to the end of a timed block, but it is never skipped.",
    "Forgetting Is the Mechanism": "Cramming before a test can raise that test's score; it trades durable memory for a short-term boost — a deliberate trade only when the test is the only goal.",
    "Space Out Studying": "A deadline can compress the schedule; compress the intervals proportionally rather than massing everything into one night.",
    "Difficulty Sets Frequency": "Mastered material still returns at long intervals to prevent forgetting; difficulty changes frequency, not whether review happens.",
}

GUIDES = [
    {
        "id": "concrete-examples/open-with-a-worked-case",
        "component": "Concrete Examples",
        "title": "Open a new concept with a concrete worked example",
        "description": "Sequence a fully worked case, a faded case and independent practice so the essential features are visible first.",
        "when": [
            "introducing a new concept or formula to a learner",
            "an explanation feels abstract or the learner cannot start a problem",
            "designing a worked example or study sheet",
        ],
        "do": [
            "Pick a case where the concept's defining features stand out and name those features.",
            "Show the full worked solution, every step, before stating the general rule.",
            "Give a faded case next — the same structure with one step left blank.",
            "Finish with an independent problem with no hints; collect a second example for each variant.",
            "State the general rule only after the worked case has been studied.",
        ],
        "code": [
            ("python",
             "def worked_example_sheet(concept: str, worked: str, faded: str, practice: str) -> str:\n"
             "    \"\"\"Three-step sequence: fully worked -> faded -> independent practice.\"\"\"\n"
             "    return \"\\n\\n\".join([\n"
             "        f\"## {concept}\",\n"
             "        f\"### 1. Worked example (study every step)\\n{worked}\",\n"
             "        f\"### 2. Faded example (finish the missing step)\\n{faded}\",\n"
             "        f\"### 3. Your turn (no hints)\\n{practice}\",\n"
             "    ])\n\n"
             "sheet = worked_example_sheet(\n"
             "    \"Area of a triangle\",\n"
             "    \"Base 6 cm, height 4 cm: A = 1/2 x 6 x 4 = 12 cm^2.\",\n"
             "    \"Base 10 cm, height 5 cm: A = 1/2 x 10 x ___ = ___ cm^2.\",\n"
             "    \"Base 7 cm, height 3 cm. Show every step.\",\n"
             ")\n"
             "print(sheet)"),
        ],
        "pitfalls": [
            "Starting with the abstract rule → the learner has nothing to attach it to.",
            "One example only → learners memorise its surface details instead of the concept.",
            "Skipping the faded step → the jump from watching to solving is too steep.",
            "A messy real-world case on first exposure → incidentals hide the essential features.",
        ],
        "verify": [
            "The first item shown is a fully worked case with every step visible.",
            "The sheet names which features of the example matter.",
            "A faded example sits between the worked case and independent practice.",
            "At least two examples exist for any concept with variants.",
        ],
        "sources": ["wikipedia-worked-example", "ls-six-strategies-posters"],
    },
    {
        "id": "dual-coding/combine-words-and-visuals",
        "component": "Dual Coding",
        "title": "Pair every key idea with a visual in the same card",
        "description": "Combine a verbal statement and a sketch or diagram of the same idea, and make the learner retrieve through both codes.",
        "when": [
            "designing flashcards or study notes for a process or structure",
            "an explanation is all words and the learner keeps forgetting it",
            "a learner is reviewing material that already contains diagrams",
        ],
        "do": [
            "State the idea in one verbal sentence first.",
            "Draw or find a diagram of the same idea and place it on the card.",
            "Ask the learner to sketch the idea from memory, then check against the source.",
            "Mine existing class materials for visuals before inventing new ones.",
            "Skip the visual when the content is purely sequential or abstract.",
        ],
        "code": [
            ("html",
             "<article class=\"card\">\n"
             "  <section class=\"draw\">\n"
             "    <h2>Sketch it from memory</h2>\n"
             "    <p>Draw the water cycle: evaporation, condensation, precipitation, collection.</p>\n"
             "    <svg viewBox=\"0 0 120 60\" width=\"240\" height=\"120\" aria-label=\"water cycle sketch\">\n"
             "      <circle cx=\"20\" cy=\"14\" r=\"8\" fill=\"none\" stroke=\"currentColor\"/>\n"
             "      <path d=\"M20 22 v18 M20 40 l-8 -6 M20 40 l8 -6\" fill=\"none\" stroke=\"currentColor\"/>\n"
             "      <path d=\"M60 14 h36 v10 h-36 z\" fill=\"none\" stroke=\"currentColor\"/>\n"
             "      <path d=\"M66 34 l-4 8 M78 34 l-4 8 M90 34 l-4 8\" stroke=\"currentColor\"/>\n"
             "    </svg>\n"
             "  </section>\n"
             "  <section class=\"words\">\n"
             "    <h2>Say it</h2>\n"
             "    <p>Evaporation rises, condenses into clouds, falls as precipitation and collects.</p>\n"
             "  </section>\n"
             "</article>"),
        ],
        "pitfalls": [
            "Words only on the card → one memory route where there could be two.",
            "Decoration that is not the idea → a pretty border adds no second code.",
            "Showing the labelled diagram while asking for recall → hide it until after the sketch.",
            "A forced visual for a proof or legal clause → noise instead of structure.",
        ],
        "verify": [
            "Every card carries both a verbal statement and a visual of the same idea.",
            "The sketch prompt appears before the labelled visual is revealed.",
            "Existing material visuals were checked before new ones were drawn.",
            "The visual shows structure or process, not decoration.",
        ],
        "sources": ["ls-six-strategies-posters", "wikipedia-dual-coding"],
    },
    {
        "id": "elaboration/ask-how-and-why",
        "component": "Elaboration",
        "title": "Elaborate each idea with how, why, a link and a worked detail",
        "description": "Self-question how and why, answer from the material, and attach each idea to prior knowledge with details.",
        "when": [
            "studying a concept that has a mechanism or a reason",
            "notes are a bare list of facts that will not stick",
            "preparing to teach or explain a topic",
        ],
        "do": [
            "Ask how the idea works and why it is that way, then answer from the material.",
            "Add details that connect the new idea to something already known.",
            "Write one worked detail or example that shows the mechanism in action.",
            "Reject an elaboration note that lacks any of the four parts: how, why, link, example.",
            "Skip elaboration for pure lookups — dates and names get spaced review instead.",
        ],
        "code": [
            ("python",
             "PARTS = (\"how\", \"why\", \"link\", \"example\")\n\n"
             "def elaboration_note(idea: str, how: str, why: str, link: str, example: str) -> dict:\n"
             "    note = {\"idea\": idea, \"how\": how, \"why\": why, \"link\": link, \"example\": example}\n"
             "    missing = [p for p in PARTS if not note[p].strip()]\n"
             "    if missing:\n"
             "        raise ValueError(f\"{idea}: elaboration missing {missing}\")\n"
             "    return note\n\n"
             "note = elaboration_note(\n"
             "    \"Supply and demand\",\n"
             "    \"Price moves until quantity supplied equals quantity demanded.\",\n"
             "    \"Sellers offer more at higher prices; buyers want less.\",\n"
             "    \"Like a tug-of-war settling where both pulls balance.\",\n"
             "    \"Concert tickets sell out in minutes at face price.\",\n"
             ")\n"
             "print(\"parts present:\", [p for p in PARTS if note[p]])"),
        ],
        "pitfalls": [
            "Elaborating a fact that has no mechanism → wasted effort; use spaced review instead.",
            "Copying the textbook sentence → that is restatement, not elaboration.",
            "Details that do not link to prior knowledge → isolated trivia.",
            "Elaborating instead of practising retrieval → understanding without recall fades.",
        ],
        "verify": [
            "Each note has all four parts: how, why, a link to known material, a worked example.",
            "The how and why answers come from the source material, not from guessing.",
            "The link names something the learner already knew before this session.",
            "Pure facts were routed to review instead of elaboration.",
        ],
        "sources": ["ls-six-strategies-posters", "wikipedia-elaborative-encoding"],
    },
    {
        "id": "feedback/leitner-boxes-for-errors",
        "component": "Feedback",
        "title": "Route every wrong answer back into frequent review",
        "description": "Show the answer only after an attempt, send errors back to box 1, and check every recall against the source.",
        "when": [
            "running a flashcard or quiz session",
            "deciding when an incorrectly answered item should return",
            "building a self-testing loop for a study plan",
        ],
        "do": [
            "Show the question alone; reveal the answer only after a committed attempt.",
            "Advance a correct card one box and shorten the interval of a wrong one to box 1.",
            "Verify every recall against the source material for accuracy and missed points.",
            "Log each wrong item so it returns in the next session until answered unaided.",
            "Do not accept recognition as an attempt — the answer must be produced.",
        ],
        "code": [
            ("python",
             "from datetime import date, timedelta\n\n"
             "BOX_INTERVALS = {1: 1, 2: 2, 3: 4, 4: 8, 5: 16}\n\n"
             "def review(cards: dict[str, int], correct: list[str], today: date) -> dict[str, tuple[int, date]]:\n"
             "    \"\"\"Wrong cards return to box 1; correct cards advance one box.\"\"\"\n"
             "    plan = {}\n"
             "    for card, box in cards.items():\n"
             "        new_box = min(box + 1, 5) if card in correct else 1\n"
             "        plan[card] = (new_box, today + timedelta(days=BOX_INTERVALS[new_box]))\n"
             "    return plan\n\n"
             "today = date(2026, 12, 15)\n"
             "cards = {\"mitochondria\": 3, \"osmosis\": 2, \"mitosis\": 1}\n"
             "for card, (box, due) in review(cards, [\"mitochondria\", \"osmosis\"], today).items():\n"
             "    print(f\"{card:12} box {box} due {due}\")"),
        ],
        "pitfalls": [
            "Showing the answer with the question → the learner recognises instead of recalling.",
            "Wrong items reviewed on the same slow schedule as right ones → errors never catch up.",
            "Skipping the accuracy check → confidently recalled wrong facts get stronger.",
            "Treating a lucky guess as mastery → it advances a box it should not.",
        ],
        "verify": [
            "Answers appear only after the learner has produced an attempt.",
            "A wrong item's next due date is the next session, not a long interval.",
            "Every recall session ends with a check against the source.",
            "Cards answered correctly unaided advance; cards that were wrong reset.",
        ],
        "sources": ["wikipedia-testing-effect", "wikipedia-spaced-repetition", "ls-six-strategies-posters"],
    },
    {
        "id": "interleaving/interleave-problem-sets",
        "component": "Interleaving",
        "title": "Mix problem types in one session and vary their order",
        "description": "Build practice sets that switch between related ideas, rotate their order, and name the link at each switch.",
        "when": [
            "building a practice set or worksheet for related topics",
            "a learner can do each type in a block but fails when they are mixed",
            "planning a revision session across several chapters",
        ],
        "do": [
            "List the topics and how many problems each needs in the session.",
            "Shuffle them so no topic repeats twice in a row when a different one is available.",
            "Rotate the topic order between sessions so a fixed sequence does not become the cue.",
            "At each switch, say aloud what distinguishes this type from the previous one.",
            "Use blocked practice only while a procedure is first being acquired.",
        ],
        "code": [
            ("python",
             "import random\n\n"
             "def interleave(topics: dict[str, int], seed: int = 1) -> list[str]:\n"
             "    \"\"\"Mix problem types; avoid the same topic twice in a row when possible.\"\"\"\n"
             "    rng = random.Random(seed)\n"
             "    pool = [t for t, n in topics.items() for _ in range(n)]\n"
             "    rng.shuffle(pool)\n"
             "    out: list[str] = []\n"
             "    while pool:\n"
             "        pick = next((t for t in pool if not out or t != out[-1]), pool[0])\n"
             "        pool.remove(pick)\n"
             "        out.append(pick)\n"
             "    return out\n\n"
             "print(\" -> \".join(interleave({\"derivatives\": 4, \"integrals\": 4, \"limits\": 3}, seed=7)))"),
        ],
        "pitfalls": [
            "Blocked sets only → the learner learns the block order, not which method fits.",
            "Interleaving before any procedure is learned → confusion, not discrimination.",
            "Same order every session → order becomes a cue that the exam will not provide.",
            "Switching without naming the difference → the link between types never forms.",
        ],
        "verify": [
            "The session set contains at least two topics and no long runs of one topic.",
            "The order differs between two consecutive sessions.",
            "The learner can name why this problem is type A and not type B.",
            "Blocked practice was used only for first acquisition.",
        ],
        "sources": ["ls-six-strategies-posters"],
    },
    {
        "id": "retrieval-practice/recall-then-check",
        "component": "Retrieval Practice",
        "title": "Brain-dump everything first, then check the source",
        "description": "Close the materials, write or sketch all you can recall, and only then open the source to verify and fill gaps.",
        "when": [
            "finishing a chapter or lecture and deciding what to do next",
            "building a self-test or flashcard session",
            "re-reading notes feels smooth but nothing sticks",
        ],
        "do": [
            "Put the materials away and write or sketch everything you can recall.",
            "Attempt full recall before opening anything — no peeking at the answer.",
            "Open the source only to check accuracy and find missed points.",
            "Mark what was missed and make it the first item of the next session.",
            "Devote part of every study period to recall, not only to input.",
        ],
        "code": [
            ("python",
             "def brain_dump(questions: list[str], key: list[str]) -> tuple[str, str]:\n"
             "    \"\"\"Question sheet first, answer key on a separate page so recall happens unaided.\"\"\"\n"
             "    sheet = \"\\n\".join(f\"{i}. {q}\" for i, q in enumerate(questions, 1))\n"
             "    answers = \"\\n\".join(f\"{i}. {a}\" for i, a in enumerate(key, 1))\n"
             "    return (\n"
             "        f\"BRAIN DUMP (materials closed)\\n{sheet}\",\n"
             "        f\"CHECK YOUR RECALL\\n{answers}\",\n"
             "    )\n\n"
             "questions = [\"What does the testing effect say?\", \"Why does spacing help?\"]\n"
             "key = [\"Retrieval itself strengthens long-term memory.\", \"Forgetting forces effortful retrieval.\"]\n"
             "dump, check = brain_dump(questions, key)\n"
             "print(dump)\n"
             "print(\"--- fold here ---\")\n"
             "print(check)"),
        ],
        "pitfalls": [
            "Re-reading instead of recalling → fluency feels like learning and is not.",
            "Checking the answer mid-attempt → recognition replaces retrieval.",
            "Skipping the accuracy check → wrong recall is rehearsed and strengthened.",
            "Stopping at the first blank → the missed point is exactly what needs review next.",
        ],
        "verify": [
            "The question sheet and the answer key are on separate pages or screens.",
            "The recall attempt is written or sketched before the source is opened.",
            "Missed points are listed and scheduled first in the next session.",
            "Study time includes a recall block, not only reading or watching.",
        ],
        "sources": ["wikipedia-testing-effect", "ls-six-strategies-posters"],
    },
    {
        "id": "spaced-practice/schedule-spaced-reviews",
        "component": "Spaced Practice",
        "title": "Schedule reviews across expanding gaps instead of cramming",
        "description": "Spread study over days on a growing interval schedule and let the forgetting between sessions do its work.",
        "when": [
            "planning study time before an exam or deadline",
            "building a review calendar or spaced-repetition deck",
            "tempted to cram everything the night before",
        ],
        "do": [
            "Start studying early enough to fit at least four review sessions before the deadline.",
            "Schedule reviews on expanding gaps (1, 3, 7, 16, 35 days), not on consecutive nights.",
            "Let gaps happen; the effort of recalling after forgetting is the training.",
            "Review new or difficult material more often than mastered material.",
            "If time is short, compress the intervals proportionally rather than massing one session.",
        ],
        "code": [
            ("python",
             "from datetime import date, timedelta\n\n"
             "INTERVALS = [1, 3, 7, 16, 35]\n\n"
             "def schedule(first_studied: date, intervals: list[int] = INTERVALS) -> list[date]:\n"
             "    return [first_studied + timedelta(days=sum(intervals[: i + 1])) for i in range(len(intervals))]\n\n"
             "start = date(2026, 12, 15)\n"
             "print(\"review dates:\", \", \".join(d.isoformat() for d in schedule(start)))"),
        ],
        "pitfalls": [
            "One long session before the test → fast gains that decay within days.",
            "Reviewing everything on the same interval → hard and easy items need different gaps.",
            "Treating forgetting between sessions as failure → it is the mechanism that makes recall effortful.",
            "Re-reading during the gap instead of recalling → the spacing effect is lost.",
        ],
        "verify": [
            "The plan has at least four sessions spread over different days.",
            "Gaps between sessions grow rather than shrink.",
            "Hard or new items appear more often than mastered ones.",
            "A compressed plan shortens gaps proportionally and still keeps them apart.",
        ],
        "sources": ["ls-six-strategies-posters", "wikipedia-spaced-repetition"],
    },
]
