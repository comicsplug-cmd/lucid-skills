---
id: types
component: types
domain: database
summary: Match the column type to the domain, and make precision and timezone explicit in the declaration.
load_when: Designing a table or fixing a rounding bug — "the invoice total is off by a cent" or "the date shifts for users in Sydney".
bends_when: the currency has no minor unit — a two-decimal column loses the yen, and a numeric with no scale loses the cent
sources: [modernsql, pg-docs]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Binary floating point cannot represent a decimal cent.** `0.10` has no exact representation, and the error compounds across a sum until it reaches the invoice. → Store money as an exact numeric or an integer count of minor units.

**A scale is a claim about the currency.** Two decimal places fit the dollar and lose the yen, so a fixed scale encodes an assumption about which money is stored. → State the scale and carry the currency alongside the amount.

**A timestamp without a zone is a wall clock, not an instant.** Two offices read the same stored value as two different moments. → Use `timestamptz` for anything that happened.

**A type that is hard to change is a decision made early.** A native enum can gain a value but cannot lose one without a rewrite. → Prefer a lookup table when the set changes without a deploy.

**A field you filter on deserves a column.** A forty-key JSON blob hides its values behind path expressions and loses the type system. → Give equality-queried attributes their own typed columns.

## What good looks like

Money is exact, timestamps carry an instant, and every numeric column states its precision. Nothing in the schema depends on the application to remember a unit, a currency or a zone.

## How to

1. Money: `numeric(19,4)` or an integer count of minor units. Binary floating point cannot represent `0.10`, and the error compounds across a sum — this is the bug that reaches the invoice.
2. Timestamps: `timestamptz` stores an instant and converts on read. Plain `timestamp` is a wall clock with no location — right only for a future local event, like "09:00 in the user's zone", never for `created_at`.
3. Identifiers: `bigint GENERATED ALWAYS AS IDENTITY` for compact sequential keys, `uuid` when the client or several services generate them. `serial` is the legacy spelling of the same thing.
4. Text: `text` plus a `CHECK (length(x) <= n)` beats `varchar(n)` — same storage, and raising the limit is a constraint change rather than a rewrite.
5. Enumerations: a lookup table or a `CHECK` constraint. A native `enum` cannot have a value removed, and reordering it is a migration hazard.
6. Counts and measures: `integer`/`bigint` for counts, `numeric` for exact decimals, `real`/`double precision` only for physical measurements where approximation is the domain.
7. `jsonb` for attributes you do not filter on. A field queried by equality deserves a column and an index, not a path expression.

## Worked example

```sql
CREATE TABLE invoice (
  id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  total_minor  bigint      NOT NULL,             -- cents, currency in a column
  total        numeric(19,4) NOT NULL,           -- or exact decimal
  created_at   timestamptz NOT NULL DEFAULT now(),
  note         text        CHECK (length(note) <= 2000)
);
```

## Variations

- **Multi-currency** needs the currency alongside the amount; a bare `numeric` total is ambiguous the moment a second currency exists.
- **`citext`** makes email comparison case-insensitive; a functional unique index on `lower(email)` does the same without an extension.
- **Domain types** (`CREATE DOMAIN email AS text CHECK (…))`) centralise a rule across tables and travel with the schema.
- **Arrays** suit small ordered sets read whole; a join table is the answer when you filter or aggregate inside them.

## Where this bends

Assumes two decimal places. A currency with no minor unit loses the yen, and a numeric with no scale loses the cent. `modernsql`

## Signals you got it wrong

- A `float` or `double` column holding a price.
- `created_at timestamp` with no zone, and reports that disagree between offices.
- `varchar(255)` on every text column, chosen by habit.
- An `enum` that needed a value removed, so the type had to be recreated.
- A `jsonb` blob with forty keys, all of them queried.
