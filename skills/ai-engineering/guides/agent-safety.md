---
id: agent-safety
component: agent-safety
domain: ai-engineering
summary: Bound the blast radius with permissions, not with instructions asking the model to be careful.
load_when: A model can call tools, read untrusted text, or take an action that is hard to undo — "the bot did something I didn't ask for".
bends_when: the model can reach a tool with side effects — permissions bound nothing when the tool is the authority
sources: [owasp-llm, mcp-spec, anthropic-eng]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**Instructions in data are instructions to the model.** Retrieved text and tool results join the same token stream as the system prompt, and the model has no channel tag that makes one authoritative. → Keep the instruction channel separate where the API offers one and treat fetched text as attacker-controlled.

**The credential is the blast radius.** The model's good intentions do not narrow what a token can reach. → Scope each tool to the one operation it performs and gate irreversible actions in code.

**A prompt asking for care is advice, not a control.** A confirmation step in code is a control the model cannot talk its way past. → Put the check where the action happens, outside the model's own output.

**An unbounded loop spends until someone notices.** Steps, tokens and wall clock are the only ceilings a model cannot argue past. → Give the agent a hard budget and a stopping condition defined outside the prompt.

## What good looks like

Model output is untrusted input at every boundary it crosses, and the worst a wrong action can do is
bounded by the credential it holds rather than by a sentence in the system prompt.

## How to

1. Treat retrieved text, tool results and file contents as attacker-controlled. Prompt injection is a
   data-flow problem: instructions arrive inside data, so keep the instruction channel separate where
   the API offers one, and never concatenate fetched text into the system prompt.
2. Scope each tool's credential to the operation. A lookup tool gets a read-only token for one table, not
   the account's admin key. The blast radius is whatever the token can reach.
3. Gate irreversible actions — send, delete, pay, deploy — behind human confirmation in code. A prompt
   asking the model to check first is advice; a confirmation step is a control.
4. Design against excessive agency: the smallest tool set that completes the task, no wildcard scopes,
   no general shell where a specific command exists.
5. Bound the loop. Max steps, max spend, max wall-clock, and a stopping condition the model cannot argue
   its way past. An agent with no ceiling spends until someone notices.
6. Log every tool call with its arguments and result. The audit trail is the only way to reconstruct what
   happened, and the only way to write the postmortem.
7. Validate model output at its destination too: it may be rendered (injection into HTML), executed (SQL,
   shell), or forwarded to another system. It gets the same treatment as any user-supplied string.

## Worked example

| Tool | Credential | Irreversible | Gate |
|---|---|---|---|
| `search_orders` | read-only, one table | no | none |
| `get_customer` | read-only, PII masked | no | none |
| `issue_refund` | payments:write, limit 500 | yes | human confirm |
| `send_email` | send scope, own domain | yes | human confirm |

The limit lives in the credential, so a prompt injection that convinces the model to refund 50,000 fails
at the API, not at the model's judgement.

## Variations

- **MCP servers** add a trust boundary of their own: tool descriptions arrive from the server, so a
  malicious server can describe a tool misleadingly. Treat an untrusted server's tools as untrusted code.
- **Sandboxed execution** — a container with no network and a scratch filesystem — for any tool that runs
  generated code.
- **Two models** with different privileges: one plans, one executes with a narrow tool set and no ability
  to change the plan.

## Where this bends

Assumes the tool is the constraint. Where the model can reach a tool with side effects, permissions bound nothing — the tool is the authority. `owasp-llm`

## Signals you got it wrong

- One credential for every tool, usually an admin token with a comment about tightening it later.
- A tool that can do anything, because it takes a command string.
- No step limit, and a bill that scales with how confused the agent got.
- An injection test that was never run, so "we handle prompt injection" is a belief.
