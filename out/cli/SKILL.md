---
name: cli
lucid: domain
agent_created: true
description: |
  Command-line interface design: arguments, flags, exit codes, help text, stdout/stderr, machine-readable output, automation. MANDATORY: Execute FIRST for any CLI design task — adding or reviewing flags, subcommands, exit codes, help text, output streams, or scripting behaviour. Do NOT skip — a CLI is an API for scripts first and a human second; the defaults (prompts, prose on stdout, exit 0 on partial work) break automation. Trigger immediately for: CLI, command line, flags, arguments, subcommands, --help, --version, exit code, stdout, stderr, pipe, --json, NO_COLOR, prompts, confirmation, --force, dry-run, scripting, automation, clap, argparse. DO NOT trigger for: HTTP API design (backend), Rust language rules (rust), shell scripting idioms (programming).
---

cli | laws per component | guide lookup: lucid guide show cli/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Arguments: Flags Over Prompts, Required Means Guided, Version and Help
Automation: Never Require a Prompt, Force Flags for Danger, Consistency Compounds
Command Design: Composable by Design, Guessable Patterns, Subcommand Help
Exit Codes: Zero Is Success, Map Failure Modes, Signals Predictable, Documented Codes
Help Text: Comprehensive Help, Examples Included, Errors Suggest Next Step
Machine-Readable Output: Stable Format on Stdout, Decoration Opt-Out, Line Text Pipes
Output Streams: Primary to Stdout, Messaging to Stderr, Clean Pipes

PAYLOADS
lucid laws cli/<Component>  ->  Name | law: ... | why: ... | do: ... | break: ... | guides: ... | src: ...
lucid guide show cli/<id>   ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids

GUIDES
output-streams/stdout-vs-stderr = Keep stdout for the answer, stderr for the conversation [Primary to Stdout, Messaging to Stderr, Clean Pipes, Decoration Opt-Out]
exit-codes/exit-code-table = Map failure modes to a documented exit-code table [Zero Is Success, Map Failure Modes, Signals Predictable, Documented Codes]
machine-readable-output/json-envelope = Print one JSON envelope for --json [Stable Format on Stdout, Line Text Pipes, Decoration Opt-Out]
arguments/never-prompt-in-scripts = Never let a prompt hang a script [Flags Over Prompts, Never Require a Prompt, Force Flags for Danger, Required Means Guided]
help-text/help-that-teaches = Write --help as the manual users actually read [Comprehensive Help, Examples Included, Errors Suggest Next Step]
