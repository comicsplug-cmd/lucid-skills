# Reporting

The report is the deliverable's interface. A correct change reported badly reads as an incomplete
change.

## Structure

1. **Outcome** — one or two sentences. What is now true that was not before. Lead with this, not
   with the process.
2. **What changed** — concrete files, endpoints, components, or documents, with paths.
3. **Evidence** — the command output, test result, or artifact that proves each claim. Quote the
   relevant lines rather than describing them.
4. **What is not done** — unverified items, known gaps, deferred work, and anything descoped with
   the reason.
5. **Next step** — only if there is a real one. Do not invent one to seem helpful.

## Vocabulary

Use these three words precisely. They are the whole point of the report.

| Word | Means | Requires |
|---|---|---|
| **Verified** | I ran the check in this session and saw it pass | The command and its output |
| **Unverified** | Implemented, but I did not confirm it | The reason it was not confirmed |
| **Descoped** | Deliberately excluded | Who agreed, or that it was assumed |

Never use: "should work", "looks good", "seems fine", "all set". Each hides a missing verification
behind a hedge.

## Length

Match the report to the change. A one-file fix gets four lines. A migration gets a section per
phase. The failure mode in both directions is real: padding a small change wastes the reader's
attention, and compressing a large one hides the risk.

## Do not

- Do not narrate the steps you took in order. The reader wants the state of the world, not a
  transcript.
- Do not claim a requirement is met because the code exists. Existence is not behavior.
- Do not bury a failure in the middle of a paragraph. Failures get their own line and a plain
  statement of consequence.
- Do not ask "let me know if you need anything else" as a substitute for naming the next step.

## Example

> **Outcome.** Settings page is live at `/settings` and passes the accessibility baseline.
>
> **Changed.** `app/routes/settings.tsx` (new), `app/components/Field.tsx` (label association),
> `brand/tokens.json` (added `surface.raised`).
>
> **Evidence.**
> - `pnpm test` → 41 passed, 0 failed
> - `npx axe http://localhost:3000/settings` → 0 critical, 0 serious
> - keyboard pass: all 9 controls reachable, focus visible on each
>
> **Not done.** Screen-reader pass with VoiceOver not run — no macOS available in this session.
> Marked unverified rather than passed.
>
> **Next step.** Run the VoiceOver pass before the release cut, or accept the risk explicitly.
