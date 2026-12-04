# Checklist Renderer

State persists; the HTML is a projection of it. Never edit the HTML — edit the state and re-render.

## State file

Path: `docs/execution/<task-id>.json`. Written atomically by `scripts/state.py`.

```json
{
  "task_id": "2026-12-03-settings-page",
  "title": "Add accessible settings page",
  "objective": "Ship a settings page that passes the accessibility baseline",
  "created": "2026-12-03T12:40:11+00:00",
  "updated": "2026-12-03T13:02:55+00:00",
  "approval": "routine",
  "phases": [
    {
      "id": "P1",
      "name": "Frame",
      "tasks": [
        {
          "id": "P1.1",
          "title": "Record acceptance criteria",
          "status": "completed-verified",
          "accepts": "five criteria written before implementation",
          "evidence": "state file created with all five --accepts values"
        }
      ]
    }
  ],
  "risks": [],
  "rollback": ""
}
```

`approval` is one of `trivial`, `routine`, `gated-approved`, `unrecorded`.

## Statuses

Fixed set. The renderer rejects anything else with exit code 2.

| Status | Label | CSS var | Hex | Meaning |
|---|---|---|---|---|
| `completed-verified` | Completed · Verified | `--green` | `#22c55e` | Works, and evidence exists in this session |
| `completed-pending` | Completed · Pending | `--blue` | `#3b82f6` | Implemented, not yet verified |
| `blocked` | Blocked | `--red` | `#ef4444` | Requires attention or an external unblock |
| `in-progress` | In Progress | `--yellow` | `#eab308` | Active work |
| `needs-input` | Needs Input | `--purple` | `#a855f7` | Waiting on the user |
| `not-started` | Not Started | `--gray` | `#6b7280` | No work begun |

Color is carried by the CSS class on `.task` (left border and background tint) and by the
`.status` label. Never by emoji, and never by color alone — the label text always states the
status, so the checklist survives greyscale printing and color-blind viewing.

## Renderer contract

1. The agent calls `state.py set` on **every** status transition. No batching.
2. Re-render at every phase boundary and before any report to the user.
3. `render_checklist.py` exits non-zero on an unknown status, a malformed state file, or a missing
   file. A failing render is a bug in the state, not in the renderer.
4. `completed-verified` without `evidence` renders but emits a warning. Treat the warning as a
   defect: either add the evidence or downgrade to `completed-pending`.
5. The renderer is idempotent — same state, same output.

## Commands

```bash
# full document, written beside the state file
python scripts/render_checklist.py --task-id <id>

# inline fragment for a chat/widget surface
python scripts/render_checklist.py --task-id <id> --fragment

# readable status labels where the accent-on-tint label is too low-contrast
python scripts/render_checklist.py --task-id <id> --high-contrast

# explicit output path, then open
python scripts/render_checklist.py --task-id <id> --out /tmp/plan.html --open
```

`--dir` overrides the state directory; `$EXECUTION_DIR` sets a default.

## Surface fallback

| Surface available | Action |
|---|---|
| Inline HTML widget | Render with `--fragment` and show it inline |
| File preview panel | Render the full document and present the file |
| Neither | Write the full document and tell the user the path; also print a plain-text table from `state.py show` |

The full document is always written, so progress survives a session even when the surface does not.

## Contrast caveat

The template's status labels place each accent color on its own 4% tint. That is fine for
`--gray`, `--blue`, `--red`, and `--purple`, but `#eab308` on `#fefce8` is 1.85:1 — well below the
4.5:1 body-text minimum in `standards/accessibility.md`. Default rendering is faithful to the
template. `--high-contrast` keeps the border and tint (so the color coding is unchanged) and sets
the label to body ink, which measures 17.15:1 on the same tint. Use it whenever the checklist is
read rather than glanced at.
