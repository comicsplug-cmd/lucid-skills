---
id: tool-design
component: tool-design
domain: ai-engineering
summary: A tool is an API for a reader that cannot see your code, only its name and description.
load_when: Defining tools, an MCP server, or a function-calling surface — "the AI keeps calling the wrong thing".
bends_when: the tool's error body is the model's only feedback — a bare 500 is an unrecoverable loop
sources: [anthropic-tools, mcp-spec, anthropic-eng]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**The description is the whole documentation.** The model cannot read the handler, the types file or the tests; it sees the name and the description. → Write them as the prompt that will be read.

**One tool with a mode switch is two decisions.** The model must first choose the tool and then choose the mode, and the second choice is where it goes wrong. → Give each verb its own tool and name.

**An error is the only feedback the model gets after a failed call.** A bare 500 says nothing about what to change, so the next call repeats the first. → Return an actionable message with the correction and a hint about the next call.

**Every exposed tool is a token cost on every request.** Ten distinct tools beat sixty overlapping ones, and a catalogue needs a search surface instead of a list. → Budget the tool surface and return only the fields the next step needs.

## What good looks like

Each tool is one verb with a name the model would have guessed, its description is the only documentation
that exists, and its errors tell the model what to do next.

## How to

1. One tool, one verb: `search_orders` and `get_order`, not `manage_orders(action="search")`. A mode switch
   inside the arguments makes the model read the description twice and pick wrong once.
2. Write the description as a prompt, because that is what it is. What it does, when to call it, when not
   to, and what comes back. The model cannot read your implementation.
3. Name and type parameters as a caller would type them: `amount_cents: integer`, not `amount: string`.
   Units and formats belong in the schema, where they are enforced.
4. Return errors the model can act on. `{"error": "not_found", "hint": "call search_orders first"}` lets it
   recover; a 500 with a stack trace makes it retry the same call.
5. Give writes an idempotency key. A retried tool call is normal traffic, not an exception, and the model
   will retry.
6. Budget the surface. Every tool costs tokens on every request before it is used, so ten tools with
   distinct names beat sixty with overlapping ones. For a large catalogue, expose a search tool that loads
   the one you need — MCP extensions and provider tool-search both work this way.
7. Return the smallest result that answers: ids and the fields the next step needs, plus a handle for the
   rest. Tool results are context, and context is the budget.

## Worked example

```json
{"name": "search_orders",
 "description": "Find orders by customer email or order reference. Returns up to 20
   matches with id, status, total_cents. Call this before get_order when you only
   have a name or email; get_order needs an exact id.",
 "input_schema": {"type": "object",
   "properties": {"query": {"type": "string", "description": "email or reference"}},
   "required": ["query"], "additionalProperties": false}}
```

The description names the neighbour tool and the ordering between them. That one sentence removes most
wrong-tool calls.

## Variations

- **MCP** separates the three kinds: tools are actions the model may call, resources are data it may read,
  prompts are templates the user invokes. Modelling a read-only lookup as a resource rather than a tool
  keeps it out of the action surface.
- **Server-side tools** run on the provider's infrastructure, so there is no handler and no credential in
  your process — at the cost of no control over the egress.
- **Parallel calls** when the operations are independent; the round trip is the latency, not the work.

## Where this bends

Assumes the model can recover. The error body is its only feedback; a bare 500 loops forever. `anthropic-tools`

## Signals you got it wrong

- The model calls the same wrong tool three times, then apologises.
- Arguments invented for a parameter the schema does not have.
- A description longer than the function it describes.
- Two tools whose descriptions differ only in wording nobody can act on.
