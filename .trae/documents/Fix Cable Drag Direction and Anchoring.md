## Goal

Refine cable dragging to strictly follow VCV Rack-style behavior:

1. **Removing cables:** Dragging a connected cable end to empty space deletes it.
2. **Rerouting cables:** Dragging a connected cable end to a new valid port moves the connection.
3. **Directionality Fix:** Ensure dragging from an **Output** jack picks up the *source* end of the cable (anchored at the Input), allowing you to plug it into a different Output. Currently, it incorrectly picks up the *destination* end behavior.
4. **Precision:** Ensure only the top-most cable is selected when clicking a jack with multiple cables.

## Plan

1. **Fix Output Drag Logic (Critical Bug Fix):**

   * In `crates/rack2-gui/src/main.rs`, inside the Output port drag-start handler:

   * When an existing cable `c` (Out A -> In B) is picked up:

     * Currently, it sets drag origin to Out A (Source). This is wrong; it behaves like extending a new cable from A.

     * **Change:** Set drag origin to **In B** (`c.to_module`, `c.to_port`, `from_is_input = true`).

     * This ensures the visual cable stretches from Input B to the mouse, and dropping on Output C creates a new cable (Out C -> In B).

2. **Verify Input Drag Logic:**

   * Confirm that dragging from Input B (Out A -> In B) sets drag origin to Out A (`c.from_module`, `from_is_input = false`). This allows moving the destination to Input C. (This appears correct in current code).

3. **Confirm Top-Most Selection:**

   * The current logic iterates all cables and picks the last matching index. Since cables are drawn in index order, the last one is visually on top. This logic is correct, but the "wrong cable" feeling likely stemmed from the Directionality Bug (dragging the wrong end makes it feel like a different cable interaction).

4. **Verification Steps:**

   * **Remove:** Drag top cable from Output jack -> Drop on empty space -> Gone.

   * **Reroute Output:** Drag top cable from Out A (connected to In B) -> Drop on Out C -> Result: Out C -> In B. (Old A->B removed).

   * **Reroute Input:** Drag cable from In B (connected to Out A) -> Drop on In D -> Result: Out A -> In D.

   * **New Cable:** Drag from empty Output -> New cable created.

## Implementation Details

* File: `crates/rack2-gui/src/main.rs`

* Locate `// Handle Cable Drag Start` block for **Outputs**.

* Update the `DragState` initialization when a cable is found.

