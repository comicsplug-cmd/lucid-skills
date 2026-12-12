---
type: principle
priority: consult
---

# Default

**The average CLI is a wrapper around one function, with flags invented on the spot and help written last.**

The first command-line tool that comes to mind wraps one function: flags invented as needed, output mixed for humans and machines, help written from the flag list, and exit status an afterthought. Name that default in one line before designing. Then name its well-known opposite — the maximalist framework CLI, forty subcommands and a plugin system before the first task works — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any tool, and it fails the same way. Move instead to a third answer from a fact of this case: who runs it, a person at a terminal or a script in a pipeline, and what must never happen twice. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where an established pattern fits it passes silently. A tool another program can pipe, script and trust is the goal; a tool only its author can drive is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different tool? Is this the wrapper again? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Command Design](Command Design/Command Design.md) | One wrapper function behind invented command names | Established patterns, composable by design
| [Arguments](Arguments/Arguments.md) | Flags invented per option, prompts as the only input | --help/--version always; flags for every input
| [Help Text](Help Text/Help Text.md) | A flag dump generated from the parser | Comprehensive help with examples and next steps
| [Output Streams](Output Streams/Output Streams.md) | Everything to one stream, decoration included | Primary output stdout; messaging stderr; clean pipes
| [Exit Codes](Exit Codes/Exit Codes.md) | 0 for success, 1 for everything else | Non-zero codes mapped to failure modes
| [Machine-Readable Output](Machine-Readable Output/Machine-Readable Output.md) | Human-formatted text a script must scrape | Stable formats on stdout; decoration opt-out
| [Automation](Automation/Automation.md) | Interactive prompts blocking scripts | Flag-driven; prompts only on a real terminal

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [CLI](SKILL.md).
