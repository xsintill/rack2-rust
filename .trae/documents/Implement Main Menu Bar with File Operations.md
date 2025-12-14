I will implement the requested menu bar and ensure the code resides in a separate file `crates/rack2-gui/src/menu.rs`.

**Proposed Changes:**

1. **Create `crates/rack2-gui/src/menu.rs`**:
   * Implement a public function `show_menu_bar(ctx: &egui::Context, app: &mut RackApp)`.
   * Move all menu creation logic (File, Edit, View, etc.) into this function.
   * Implement the "File" menu with all specified items and shortcuts (`Ctrl+N`, `Ctrl+O`, etc.).
   * Implement the "Open Recent" submenu iterating over `app.recent_files`.
   * Wire the "Quit" action to close the application.

2. **Modify `crates/rack2-gui/src/app.rs`**:
   * Add a `pub recent_files: Vec<String>` field to `RackApp` and initialize it in `new()`.
   * Make `RackApp` fields public where necessary to allow `menu.rs` to access state (e.g., `recent_files`).
   * In `RackApp::update`, remove the old top panel and call `menu::show_menu_bar(ctx, self)`.
   * Move the "Status" and "MIDI" info to a new `TopBottomPanel::bottom` to keep the UI clean.
   * Retain the development toolbar (Reload/Patch Selector) below the menu.

3. **Modify `crates/rack2-gui/src/main.rs`**:
   * Register the new module with `mod menu;`.

This separates the menu logic from the main application state and rendering loop, improving maintainability.