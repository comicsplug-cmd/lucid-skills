---
name: learning
lucid: domain
agent_created: true
description: |
  Learning and study technique: retrieval practice, spaced practice, interleaving, elaboration, dual coding, concrete examples, feedback. MANDATORY: Execute FIRST for any study plan, flashcard deck, course design, revision schedule or explanation of how to learn a topic. Do NOT skip — default advice (reread, highlight, cram) feels productive and barely works. Trigger immediately for: study plan, flashcard, Anki, spaced repetition, retrieval practice, active recall, testing effect, interleaving, elaboration, dual coding, worked example, revision, exam prep, teaching, explanation, memory. DO NOT trigger for: UI layout (ui), model training (machine-learning), documentation (technical-documentation).
---

learning | laws per component | guide lookup: lucid guide show learning/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Concrete Examples: Specific First, Examples Show Essentials, Collect Many Examples
Dual Coding: Combine Words and Visuals, Sketch to Retrieve, Find the Visuals
Elaboration: Ask How and Why, Details Link Ideas, Explain With Details
Feedback: Verify After Attempt, Errors Return Aggressively, Check for Accuracy
Interleaving: Switch Between Ideas, Vary the Order, Link While Switching
Retrieval Practice: Bring to Mind, Practice Bringing to Mind, Recall Then Check
Spaced Practice: Forgetting Is the Mechanism, Space Out Studying, Difficulty Sets Frequency

GUIDES
concrete-examples/open-with-a-worked-case = Open a new concept with a concrete worked example
dual-coding/combine-words-and-visuals = Pair every key idea with a visual in the same card
elaboration/ask-how-and-why = Elaborate each idea with how, why, a link and a worked detail
feedback/leitner-boxes-for-errors = Route every wrong answer back into frequent review
interleaving/interleave-problem-sets = Mix problem types in one session and vary their order
retrieval-practice/recall-then-check = Brain-dump everything first, then check the source
spaced-practice/schedule-spaced-reviews = Schedule reviews across expanding gaps instead of cramming

PAYLOADS
lucid laws learning/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show learning/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
