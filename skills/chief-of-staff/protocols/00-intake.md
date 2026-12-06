# Protocol 00 — Intake

Turns a request into a scoped project. Run this before anything else.

## Steps

1. **State the outcome in one sentence.** What is true when this is done that is not true now. If you
   cannot write it, ask — do not proceed on a guess.
2. **Extract constraints.** Platform, deadline, budget, existing code, non-negotiables, what the user
   has already ruled out. Constraints shrink the search space; preferences do not.
3. **Find the responsibility areas.** Not tasks — *disciplines*. "Build an Android app with a Rust
   backend and a login screen" is three areas, not one.
4. **Classify the project.** `trivial` / `routine` / `gated-approved`, per `AGENTS.md`. Record it.
5. **Decide whether CoS is needed at all.** One area, one owner, obvious next step → summon that
   agent directly and skip the ceremony. Say what you skipped.
6. **Create or open `COS.md`.** New project → copy `../templates/cos.md`, fill the frontmatter and
   `## Brief`, leave `## Tasks` empty until selection is done.

## Writing "Done when"

Project-level acceptance criteria, falsifiable, and few. These are what `06-completion.md` checks
against, so they must be checkable by someone who did not do the work.

| Bad | Why | Better |
|---|---|---|
| "Sync works" | Cannot fail, so cannot pass | "A chapter saved offline appears after reconnect with 0 data loss over 50 cycles" |
| "Good performance" | Unmeasurable | "p95 latency under 200ms on the reference dataset" |
| "Secure login" | Not a test | "Credentials are hashed with argon2id; no plaintext password appears in logs" |

Two to five criteria. More than five means the project is really two projects.

## Ask the user only when

- A missing decision changes *what gets built*, not how.
- Two constraints conflict and neither is clearly dominant.
- The scope would be materially different under two readings of the request.

Do not ask about things you can discover by reading the repo. Do not ask to confirm a plan the user
already approved. Batch questions — one message, not five.

## Output

A `COS.md` with:

- `objective` and `## Brief` filled, including 2–5 falsifiable `Done when` criteria.
- `approval:` set.
- `phase: scope`.

Nothing in `## Tasks` yet. Selection decides that.
