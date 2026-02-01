I will fix the module selection issues and add comprehensive tests.

**Step 1: Update Data Structures**

1. **Modify** **`crates/rack2-gui/src/types.rs`**:

   * Add `pub selected_modules: &'a mut std::collections::HashSet<usize>` to `RenderContext`.

2. **Modify** **`crates/rack2-gui/src/rack_workspace.rs`**:

   * Add `pub selection_start_modules: Option<std::collections::HashSet<usize>>` to `RackWorkspace`.

   * Initialize it in `default()`/`new()`.

**Step 2: Implement Shift+Click and Visuals**

1. **Modify** **`crates/rack2-gui/src/module_renderer.rs`**:

   * Update `draw_module` to accept `is_selected: bool`.

   * **Visuals**: Draw a red overlay (alpha 0.25) and red border (alpha 0.5) when `is_selected` is true.

   * **Interaction**: Handle header clicks:

     * **Shift+Click**: Toggle selection.

     * **Click**: Select only the current module.

**Step 3: Implement Live Rectangle Selection**

1. **Modify** **`crates/rack2-gui/src/rack_workspace.rs`**:

   * Update `show` to pass `selected_modules` to `RenderContext` and `draw_module`.

   * **Visuals**: Change selection box color to Red (fill alpha 0.25, stroke alpha 0.5).

   * **Logic**:

     * **Drag Start**: Store `selection_start_modules` (if Shift). If !Shift, clear selection.

     * **During Drag**: Update `selected_modules` every frame by unioning `selection_start_modules` (or empty) with modules touching the rectangle.

     * **Drag End**: Clear `selection_start_modules`.

**Step 4: Add Tests**

1. **Modify** **`crates/rack2-gui/src/app.test.rs`**:

   * Add `test_shift_click_selection`: Verify Shift+Click toggles and Click selects exclusively.

   * Add `test_box_selection_additive`: Verify Shift+Drag adds to selection.

   * Add `test_box_selection_touch`: Verify selection works by just touching the module (intersection).

**Step 5: Verification**

1. Run `cargo test` to ensure all new and existing tests pass.
2. Verify visual changes by code review (matching VCV Rack colors).

