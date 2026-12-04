# Documentation Baseline

**Document types, structure, and information architecture belong to `technical-documentation`.**
This file holds the rules that apply to any document any skill produces, including a README
written in passing.

## 1. Answer the reader's question first

Every document opens by telling the reader what it is for and what they will be able to do after
reading it. Background comes after the answer, not before.

## 2. Structure

- One `h1`. Sections nest without skipping levels.
- Headings are navigational: a reader scanning only the headings should get the argument.
- Long documents carry a table of contents.
- Prefer a table over a paragraph of parallel facts; prefer a list over a table of two columns.

## 3. Prose discipline

- Active voice, present tense, second person for instructions.
- One idea per paragraph. Three to five sentences is a paragraph; seven is a wall.
- Define a term on first use. Never introduce a synonym for a term already defined.
- Delete "simply", "just", "obviously", "of course". If it were obvious the sentence is unnecessary.

## 4. Code in documents

- Every code block states its language for highlighting.
- Every command is copy-pasteable: no `<placeholder>` without saying what to substitute.
- Every example is one a reader can actually run. Untested examples rot silently.

## 5. Accuracy

- Version-sensitive claims state the version they were verified against.
- A claim about external behavior cites a source (`standards/research.md`).
- Deprecated paths are marked deprecated with the replacement named, or removed.

## 6. Maintenance

- Docs live beside the code they describe and change in the same commit.
- A changelog entry is written for the reader, not the committer: what changed for *them*.
- Broken relative links are a build failure, not a cosmetic issue. Enforced by
  `tests/validate_system.py`.

## 7. Comments versus documentation

A code comment explains a local decision. A document explains a system to someone who is not
currently reading the code. Do not promote one into the other; both are needed and neither
substitutes.
