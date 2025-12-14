I will implement the "Help" menu based on the provided screenshot, ensuring strict adherence to the existing width and alignment logic.

**Proposed Changes:**

1.  **Modify `crates/rack2-gui/src/menu.rs`**:
    *   Locate the `ui.menu_button("Help", |ui| { ... })` block.
    *   **Crucial**: Apply `ui.set_min_width(220.0)` and `ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), ...)` to the Help menu content.
    *   **Crucial**: Apply `.wrap(false)` to all items.

    *   **Implement Menu Items**:
        *   **Language** (Submenu):
            *   Deutsch
            *   English (Checked/Selected)
            *   Español
            *   Français
            *   Italiano
            *   Japanese (日本語)
            *   Chinese (简体中文)
        *   **Tips** (`Button`)
        *   **User manual** (`F1`) - using `Button` with `shortcut_text`.
        *   **Support** (`Button`)
        *   **VCVRack.com** (`Button`)
        *   **Separator**
        *   **Open user folder** (`Button`)
        *   **Changelog** (`Button`)

2.  **Implementation Details**:
    *   `Language`: `ui.menu_button("Language", ...)` with a list of selectable buttons.
    *   `User manual`: `Button::new("User manual").wrap(false).shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F1)))`.
    *   Other items: Standard `Button::new(...).wrap(false)`.

This plan completes the "Help" menu implementation, matching the screenshot and maintaining consistency with the other menus.