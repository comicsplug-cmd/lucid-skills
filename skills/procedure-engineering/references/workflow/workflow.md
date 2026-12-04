# The Fifteen Steps

Each step names its output. A step with no output did not happen.

## Phase 1 — Frame

### 1. Understand the objective
State the objective in one sentence, in the user's terms, and check it against the request. If the
request admits two readings that would produce different work, resolve it now — one question, not
an interrogation.

**Output:** one-sentence objective.

### 2. Identify requirements
Separate **stated** requirements (the user said it) from **implied** requirements (the domain
requires it) from **assumed** requirements (you inferred it). Assumptions are listed explicitly so
they can be corrected cheaply.

**Output:** three lists.

### 3. Inspect the project
Read before writing. Find the existing conventions: build system, test command, lint config,
directory layout, naming, error-handling style, existing brand assets. A change that ignores local
convention is a second convention.

**Output:** the commands that build, test, and lint this project, plus the conventions to follow.

### 4. Research unfamiliar information
Anything you cannot verify from the project or an authoritative source is a research item. Use
`research-verification`. Do not proceed on recalled API signatures.

**Output:** resolved unknowns, or an explicit UNKNOWN with what would resolve it.

**Phase gate:** you can state the objective, the requirements, the build/test commands, and the
remaining unknowns. If not, stay in Frame.

## Phase 2 — Plan

### 5. Break into phases
A phase is a checkpoint a reviewer could inspect. Three to six phases is typical; more means the
task should be split into separate tasks.

**Output:** named phases with a one-line exit condition each.

### 6. Divide into tasks
A task is the smallest unit that can be verified independently. Aim for tasks completable in one
sitting.

**Output:** task list per phase, each with an ID.

### 7. Record acceptance criteria
Per task, before implementation: the observable condition that proves it done, and the command or
observation that reveals it.

**Output:** `accepts` string per task in the state file.

### 8. Identify dependencies, risks, rollback
Order tasks so blocking items come first. Classify risk. For anything non-routine, write the
rollback. See `risk-rollback.md`.

**Output:** ordering rationale, risk register, rollback plan.

### 9. Present plan and checklist
Show the plan and render the checklist. Classify the task per `planning-approval.md` and either
proceed or wait.

**Output:** rendered checklist; approval status recorded.

## Phase 3 — Execute

### 10. Execute incrementally
One task at a time, in dependency order. Do not batch five tasks then verify — a failure at task
one invalidates tasks two through five.

### 11. Update the checklist
Set `in-progress` when starting, the terminal status when finishing. Re-render at phase boundaries.

### 12. Verify against acceptance criteria
Run the command, read the output, compare to the criterion. Passing by inspection is not passing.

### 13. Revise the plan if needed
When reality contradicts the plan, change the plan and say so. Silent deviation is how a task ends
up solving a different problem than the one agreed.

**Phase gate:** every task has a terminal status and every `completed-verified` has evidence.

## Phase 4 — Close

### 14. Final review
Run `standards/definition-of-done.md` as a checklist. Use `code-review` for technique. Look
specifically for: dropped requirements, unverified claims, hardcoded values that should be tokens,
missing error/empty states, secrets, and debug residue.

### 15. Report
Use `reporting.md`. Lead with the outcome, then evidence, then what remains.

## Resuming a task

Read the state file first. Do not reconstruct status from memory or from the conversation. Then
verify that the state file still matches reality — the code may have moved since the last update.
