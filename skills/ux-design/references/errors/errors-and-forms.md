# Errors, Forms, and Empty States

## Error taxonomy

Classify before designing, because each class has a different correct response.

| Class | Cause | Correct response |
|---|---|---|
| **Preventable** | The system could have constrained the input | Remove the possibility: picker, mask, disabled option, sensible default |
| **Input error** | The user supplied something invalid | Inline, specific, at the field, stating what is accepted |
| **State error** | The action is impossible right now | Explain the state and offer the action that resolves it |
| **Permission error** | The user may not do this | Say who can, and how to request it. Never pretend it is a bug |
| **System error** | Something failed outside the user's control | Plain statement, no blame, no stack trace, a retry, and confirmation about what was or was not saved |
| **Partial failure** | Some of a batch succeeded | Name exactly what succeeded and what did not, and offer to retry only the failures |

The single most common defect is treating a state error as an input error: "Invalid request" when
the real answer is "This invoice is already paid."

## Form layout

- **Labels above the input.** Left-aligned labels create a ragged scan path and break at
  translation. Placeholders are not labels.
- **One column.** Multi-column forms make the eye choose a reading order, and users skip fields.
- **Group related fields** with a heading and `space.6` between groups; `space.4` within.
- **Required versus optional:** mark the minority. If most fields are required, mark the optional
  ones.
- **Helper text above the field** when it constrains the answer ("8 characters minimum"); below the
  field when it explains a consequence.
- **Input width signals expected length.** A postcode field the width of the page is a lie.
- **Do not disable the submit button.** It hides the reason. Validate on submit and say what is
  wrong. The exception is a genuinely unavailable action, which should be explained instead.

## Validation timing

| When | Do |
|---|---|
| While typing | Nothing, except a positive signal like a strength meter |
| On blur | Validate the field just left, if the value is complete |
| On submit | Validate everything, focus the first invalid field, and summarise above the form |
| After a server rejection | Map the rejection to the field, keep all input, explain the rule |

Never clear a field on error. Never move focus to the top of the page and leave the user to find
the problem. Never show a toast for a field error — toasts disappear and are not announced.

## Error message construction

Three parts, in this order:

1. **What happened**, in the user's terms.
2. **Why**, if it is knowable and useful.
3. **What to do now.**

> "That email is already registered. Sign in instead, or use a different address."

Not: "Error 422: validation failed." Not: "Oops! Something went wrong." Not: "You entered an
invalid email."

Rules: no blame, no jargon, no exclamation marks, no humour in a failure, and never a promise the
system cannot keep ("nothing was lost" must be true).

## Empty states

An empty state is a screen, not an absence. Four kinds, four different designs:

| Kind | Situation | Content |
|---|---|---|
| **First run** | Nothing exists yet because the user is new | What this is, why it matters, one primary action to create the first item |
| **Cleared** | The user finished everything | Acknowledgement, and the next sensible action. Do not celebrate excessively |
| **No results** | A filter or search matched nothing | Restate the query, offer to clear filters, suggest a broader term |
| **Error-empty** | Data failed to load | Distinguish from genuinely empty. Say the load failed and offer retry |

The worst version is a blank region that could be any of the four. Users read that as a bug.

## Loading and long operations

- Under ~200ms: show nothing. A flash of spinner is worse than the wait.
- 200ms–1s: a skeleton or a subtle inline indicator, preserving layout.
- Over 1s: state what is happening and roughly how long, with a cancel if it is safe to cancel.
- Over 10s: background it, notify on completion, and let the user continue.
- Never a spinner with no text on a screen the user cannot leave.

## Destructive actions

1. Prefer **undo** over confirmation for reversible actions. An undo toast protects without
   interrupting the flow.
2. For irreversible actions, confirm with the **consequence and the count**: "Delete 3 files? This
   can't be undone."
3. For high-stakes irreversible actions, require **typing the name** of the thing. Friction here is
   the point.
4. Never put the destructive action where the primary action normally sits.
