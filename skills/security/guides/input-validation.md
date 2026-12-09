---
id: input-validation
component: input-validation
domain: security
summary: Validate at the boundary, encode at the sink, and never build a query by concatenation.
load_when: Accepting a request body, a header, a file, or a webhook payload — "someone can send us anything".
bends_when: the boundary belongs to another team — their guarantee has no test on your side and lapses silently when they change
sources: [owasp-top10, owasp-cheatsheets, cwe, portswigger-ssrf]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**Validation answers a different question from encoding.** Is this plausible and is this safe here have different answers for the same value; a valid name is still dangerous inside a script block. → Validate once at the boundary for shape then encode for the specific sink.

**A deny-list describes attacks that are already known.** Every new encoding, alias or overlong form slips past a list of bad strings. → Allow-list the expected shape and value and generate the list from the contract where one exists.

**The sink decides the control.** SQL, shell, HTML, file paths and outbound URLs each have their own failure mode, so one escaping function cannot cover them. → Match each sink to its mechanism: parameterized queries, argument arrays, context escaping, canonicalized prefixes, host allow-lists.

**Canonicalization must precede comparison.** Decoding and normalization change the string being checked, so comparing first lets an encoded traversal through a prefix test. → Decode, normalize, resolve, then compare.

**A trusted caller can still carry untrusted data.** An internal service that echoes user input makes its source address into an injection proxy. → Validate at every boundary, cap size and depth before parsing, and inspect uploaded bytes.

## What good looks like

Untrusted data is checked once at the boundary against an allow-list, and encoded correctly at every
sink.

## How to

1. Validate at the boundary; deeper validation runs after the value has been used.
2. Prefer an allow-list of shape and value over a deny-list of known-bad input; deny-lists fail on the
   next encoding.
3. Separate the two jobs:
   - **Validation:** "is this plausible?" — type, length, range, format.
   - **Encoding:** "is this safe in this sink?" — SQL, HTML, shell, template, header.
   Validation does not make output safe.
4. Match the control to the sink:

   | Sink | Control | Weakness |
   |---|---|---|
   | SQL | Parameterized queries | CWE-89 |
   | Shell | Argument arrays, no shell interpolation | CWE-78 |
   | HTML | Context-aware escaping, or a templating engine that does it | CWE-79 |
   | File path | Canonicalize, then verify the prefix | CWE-22 |
   | Outbound URL | Allow-list of hosts and schemes | CWE-918 |
   | Deserialization | Schema-constrained parsers only | CWE-502 |

5. Cap size and depth before parsing: a huge body or deeply nested object is a denial of service before
   validation runs.
6. For uploads, inspect bytes for content type, store outside the web root, and serve as attachment
   unless inline is required.
7. **Validate URL inputs as a trust boundary.** SSRF is the server requesting an unintended location —
   loopback or an internal backend. Blacklists fail via alternate IP forms, DNS, encoding and
   redirects; allow-list at the network layer.

## Worked example

```
# injectable: the value is concatenated into the statement
q = f"SELECT * FROM invoices WHERE id = '{invoice_id}'"

# parameterized: the driver sends the value separately from the statement
cur.execute("SELECT * FROM invoices WHERE id = %s", (invoice_id,))
```

The second form cannot inject: the value never becomes SQL text.

## Variations

- **Schema validation at the edge** (OpenAPI, JSON Schema, protobuf) when the contract is declared.
  Generates the allow-list instead of hand-writing it.
- **Canonicalization for paths and hostnames** — decode, normalize, resolve, then compare; comparing
  before normalizing lets `..%2f` through.
- **Trusted internal callers** still validate. An internal service that echoes user input is an
  injection proxy with a trusted source address.
- **Rich text** needs an allow-list sanitizer, not escaping — escaping produces visible markup, and a
  maintained library produces neither markup nor script.

## Where this bends

Assumes the boundary is yours. An upstream guarantee has no test on your side and lapses silently when they change. `cwe`

## Signals you got it wrong

- Validation that runs in the handler after the ORM call has already built the query.
- An allow-list of "characters we strip" — a deny-list wearing a costume.
- `escape()` applied to a value going into SQL — that function is for HTML.
- A regex with catastrophic backtracking on user input — a denial of service in one line.
