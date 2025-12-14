## Goal
Implement intuitive cable deletion during drag:
- If dragging a cable from an output and released not over an input, delete the cable.
- If dragging a cable from an input and released not over an output, delete the cable.
- Support starting the drag by clicking the cable itself (not just ports).

## Implementation Changes
### 1) Output-port drag: pre-remove existing cable
- File: `crates/rack2-gui/src/main.rs`
- In the Outputs section where `resp.drag_started()` sets `drag_state` (around 604–612), add:
  - Search `cables_snapshot` for a cable whose `(from_module, from_port)` matches `(i, p)`.
  - Push `CableAction::Remove(cable_index)`.
  - Set `drag_state = Some(DragState { from_module: i, from_port: p, from_is_input: false, original_cable: Some(c) })`.
- This mirrors the existing input-port behavior (around 455–511) so both directions pre-remove the cable.

### 2) Do not auto-restore original cable on empty drop
- File: `crates/rack2-gui/src/main.rs`
- Remove the unconditional re-add in pointer release (around 903–910):
  - Currently re-adds `drag.original_cable` whenever the mouse is released.
  - Replace with logic to only re-add on a successful drop (if a new cable was added). Otherwise, keep it deleted.
- Approach:
  - Track a success flag (e.g., set in either input or output drop branch when `CableAction::Add(...)` is issued).
  - On release, if success flag is false, do nothing (leave deleted). Always clear `self.drag_state`.

### 3) Enable dragging by clicking a cable path
- While drawing cables (Pass 3), before painting the bezier:
  - Compute a bounding `Rect` that spans the path’s endpoints plus some padding (e.g., 8–12 px scaled by `zoom`).
  - Call `ui.allocate_rect(rect, egui::Sense::click_and_drag())` to obtain a `Response`.
  - If `resp.drag_started()`, start a drag:
    - Push `CableAction::Remove(cable_index)`.
    - Decide drag origin type:
      - If pointer x is closer to the source endpoint, set `from_is_input = false` and origin at source; otherwise `from_is_input = true` and origin at destination.
    - Set `self.drag_state = Some(DragState { from_module, from_port, from_is_input, original_cable: Some(c) })`.
- During drag, reuse existing provisional cable drawing logic using `drag_state`.

## Drop Handling (unchanged but clarified)
- Input side drop branch (inputs list): only add if hovered and `from_is_input == false`.
- Output side drop branch (outputs list): only add if hovered and `from_is_input == true`.
- If no branch adds a cable by mouse release, the cable remains deleted per rule.

## Verification
- Scenarios:
  - Start drag from output port; release on empty space → cable deleted.
  - Start drag from input port; release on empty space → cable deleted.
  - Start drag from cable (click anywhere along it); drop over compatible port → cable reconnected to new endpoint; drop on empty space → cable deleted.
- Build and run, test with existing patches; confirm no panics and drag feels consistent.

## Notes
- Use existing `cables_snapshot` for safe removal identification during UI frame.
- Keep the interaction rect sufficiently padded so clicking near the cable works comfortably.
- Maintain current zoom scaling for hit areas to ensure usability at different zoom levels.