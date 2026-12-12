---
type: principle
---

# Never Require a Prompt

**A CLI never requires a prompt; stdin that is not a terminal never blocks on one.**

A required prompt hangs every script, scheduler and CI job that reaches it; non-interactive stdin has no human to answer.

→ Skip prompting when stdin is not an interactive terminal and require flags or arguments instead.

Stated by [Automation](../Automation.md).
Sourced from [CLI Guidelines (clig.dev)](../Knowledge/Practitioner/clig-guidelines.md).
