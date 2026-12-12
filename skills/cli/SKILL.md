---
name: cli
lucid: domain
description: |
  Command line interface design: command and subcommand design, arguments and flags, help text, output to stdout and stderr, exit codes, machine-readable output, and automation and scripting. Use when designing or redesigning a command-line tool a human or a script will run. Not for: library API design (programming), HTTP services (backend), or full-screen terminal programs.
agent_created: true
---

# CLI

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [Command Design](Command Design/Command Design.md) | 3 | 2 |
| [Arguments](Arguments/Arguments.md) | 3 | 2 |
| [Help Text](Help Text/Help Text.md) | 3 | 2 |
| [Output Streams](Output Streams/Output Streams.md) | 3 | 2 |
| [Exit Codes](Exit Codes/Exit Codes.md) | 3 | 1 |
| [Machine-Readable Output](Machine-Readable Output/Machine-Readable Output.md) | 3 | 2 |
| [Automation](Automation/Automation.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where an established CLI pattern fits the tool, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
