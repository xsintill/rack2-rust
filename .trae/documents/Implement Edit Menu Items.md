I will implement the "Edit" menu items in `crates/rack2-gui/src/menu.rs` to match the user's screenshot.

**Proposed Changes:**

1.  **Modify `crates/rack2-gui/src/menu.rs`**:
    *   Locate the `ui.menu_button("Edit", |ui| { ... })` block.
    *   Replace the existing placeholder "Undo" and "Redo" buttons with the full list of items:
        *   **Undo** (`Ctrl+Z`)
        *   **Redo** (`Ctrl+Shift+Z`)
        *   **Clear cables** (No shortcut shown in screenshot)
        *   **Separator**
        *   **Label**: "0 selected modules" (Hardcoded for now as "0 selected modules" since selection state isn't fully tracked yet).
        *   **Select all** (`Ctrl+A`)
        *   **Deselect** (`Ctrl+Shift+A`)
        *   **Copy** (`Ctrl+C`)
        *   **Paste** (`Ctrl+V`)
        *   **Save selection as** (Standard button)
        *   **Initialize** (`Ctrl+I`)
        *   **Randomize** (`Ctrl+R`)
        *   **Disconnect cables** (`Ctrl+U`)
        *   **Bypass** (`Ctrl+E`)
        *   **Duplicate** (`Ctrl+D`)
        *   **└ with cables** (`Ctrl+Shift+D`) - This will be a button indented or styled to indicate relationship to Duplicate.
        *   **Delete** (`Backspace/Delete`) - Since `egui` doesn't have a clean way to show "Backspace/Delete" as a standard single `Key` enum combination in `format_shortcut` without custom text, I will use `shortcut_text("Backspace/Delete")` directly or attempt to format it if possible. Using `shortcut_text` directly provides the most control to match the screenshot.

2.  **Implementation Detail**:
    *   I will use `egui::Button::new("Name").shortcut_text(...)` for each item.
    *   For the actions, I will add `println!` logs (e.g., `println!("Undo clicked")`) to verify the UI interaction, as full backend implementation for these features (undo stack, clipboard, etc.) is outside the current scope.
    *   The "0 selected modules" will be added as `ui.label("0 selected modules");` and possibly disabled (`ui.add_enabled(false, ...)`) if it's meant to be non-interactive status text.

This plan focuses purely on the UI implementation of the menu items as requested.