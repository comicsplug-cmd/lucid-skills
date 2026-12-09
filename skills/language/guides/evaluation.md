---
id: evaluation
component: evaluation
domain: language
summary: Test prose with readers and tasks, not with a style score.
load_when: Asked whether a document is well written, or a rewrite needs judging — "is this well written".
bends_when: no reader can be recruited to test with — the proxy is a checklist against named failure modes, and it is weaker than a task
sources: [plainlanguage, purdue-owl]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**Comprehension belongs to the reader-task pair, not to the text.** A score computed without a task measures the reviewer's taste, which changes with mood and seniority. → Define the task before judging the draft.

**A wrong action is observable; a feeling of clarity is not.** Readers report understanding generously but show it accurately when asked to point or act. → Ask them to show where they would click, not whether it was clear.

**Comprehension failures cluster.** The same fault defeats everyone who reaches it, so a few readers surface most of what a hundred would report. → Three readers and a real task beat a large survey and a preference score.

**Each failure mode selects a different repair.** Wrong word, missing fact, wrong order, and too much text have different fixes, so a single verdict cannot choose one. → Classify every observed failure before rewriting.

**A readability score detects density, not correctness.** It counts surface features that correlate with difficulty and is blind to a true sentence about a familiar term. → Use it as a smoke alarm; keep the task test as the verdict.

## What good looks like

Quality is assessed by whether a reader can do the task or answer the question after reading, with a
small number of named failure modes. A checklist is used to find problems, not to produce a score.

## How to

1. **Define the task first.** "After reading this, can you renew a certificate without help?" A test
   without a task measures preference, which varies with the reviewer's mood.
2. **Use three readers and a real task.** The same method as usability testing works for prose: a few
   readers surface most of the comprehension failures, and more readers mostly repeat them.
3. **Ask them to show, not say.** "Show me where you'd click" beats "was that clear". Self-reported
   clarity is unreliable; a wrong action is observable.
4. **Separate four failure modes.** Wrong word (they do not know the term), missing fact (they need
   information that is not there), wrong order (they need step three before step one), and too much
   (they cannot find the relevant sentence). Each has a different fix.
5. **Use readability scores as a smoke alarm, not a verdict.** A high score can flag dense prose; it
   cannot tell you whether the explanation is correct or whether the term is familiar to this audience.
6. **Re-test after a rewrite on the same task.** Otherwise you are measuring a different thing and
   calling it improvement.
7. **Separate revision from proofreading.** Purdue OWL describes a workflow of pre-writing, organising
   and revising, with proofreading as a final search for errors. Its reverse-outline exercise exposes
   organisation and clarity problems that a spellcheck cannot.

## Worked example

```
Document  certificate renewal runbook
Task      renew a certificate in staging

Before   4 of 5 readers found the command; 2 ran it in production.
Failures  missing: no warning about the environment flag
          order: the flag is explained after the command
          wrong word: "profile" used for "environment"

After    5 of 5 renewed in staging, 0 in production.
Evidence same task, same five-reader method, one week later.
```

A style checker would have passed both versions. The task test found the error that mattered.

## Variations

- **Short text** — a headline or error message can be tested by asking people to paraphrase it. If two
   paraphrases disagree, the text is ambiguous.
- **Translated text** — test in the target language. A sentence that survives translation intact usually
   has fewer idioms and qualifiers.
- **Regulated copy** — legal review is a separate gate, not a substitute for comprehension testing. A
   compliant sentence nobody understands fails both.
- **Code comments** — the test is whether a reader can change the code safely without asking the author.

## Where this bends

Assumes readers can be recruited. Where they cannot, the fallback is a checklist against named failure modes — a proxy, not a test. `plainlanguage`

## Signals you got it wrong

- The review produced adjectives rather than observed failures.
- The score improved and the task still failed.
- Different reviewers disagree with no shared definition of quality.
- The rewrite was tested on a different question.
