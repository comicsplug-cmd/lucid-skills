# Execution State

Persisted checklist state, one JSON file per task, named `<task-id>.json`.

Written by `skills/procedure-engineering/scripts/state.py`, projected to HTML by
`skills/procedure-engineering/scripts/render_checklist.py`.

This directory is the reason progress survives a session. A checklist held only in a conversation
disappears with the conversation; a file does not.

## Commands

```bash
# create
python skills/procedure-engineering/scripts/state.py init \
  --task-id 2026-12-03-add-settings-page \
  --title "Add accessible settings page" \
  --objective "Ship a settings page that passes the accessibility baseline" \
  --approval routine

# add work
python skills/procedure-engineering/scripts/state.py add \
  --task-id 2026-12-03-add-settings-page \
  --phase "Frame" --item "Record acceptance criteria" \
  --accepts "five criteria written before implementation"

# transition
python skills/procedure-engineering/scripts/state.py set \
  --task-id 2026-12-03-add-settings-page \
  --item P1.1 --status completed-verified --evidence "state file has all five --accepts values"

# inspect, validate, render
python skills/procedure-engineering/scripts/state.py list
python skills/procedure-engineering/scripts/state.py validate --task-id <id>
python skills/procedure-engineering/scripts/render_checklist.py --task-id <id> --open
```

## Conventions

- **One file per task.** The id is the task, not the day; a task resumed tomorrow keeps its file.
- **`completed-verified` requires `evidence`.** The renderer warns without it and `validate` fails.
- **Commit the state files** for work that spans sessions. They are small, readable, and diff well.
- **Delete the file when the task closes**, or keep it if the record has value. A directory of
  finished tasks is a cheap audit trail.

## Do not edit the rendered `.html`

It is a projection. Edit the state and re-render, or the next render will silently overwrite the
edit and the file will disagree with reality.
