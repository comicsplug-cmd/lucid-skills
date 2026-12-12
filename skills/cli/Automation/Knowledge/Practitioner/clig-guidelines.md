---
type: knowledge
level: work
kind: practitioner
url: https://clig.dev/#interactivity
---

# CLI Guidelines (clig.dev)

The community CLI design guidelines: help texts, stdout/stderr discipline, exit codes, machine-readable output, and never requiring a prompt.

<https://clig.dev/#interactivity>

## Locator

> "Never require a prompt. Always provide a way of passing input with flags or arguments. If stdin is not an interactive terminal, skip prompting and just require those flags/args."
> — CLI Guidelines, clig.dev

> "A common convention is to prompt for the user to type y or yes if running interactively, or requiring them to pass -f or --force otherwise."
> — CLI Guidelines, clig.dev

Cited by [Automation](../../Automation.md).
