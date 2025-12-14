I will implement the "Engine" menu based on the provided screenshot, strictly adhering to the "single line" and "minimum width" strategy.

**Proposed Changes:**

1.  **Modify `crates/rack2-gui/src/menu.rs`**:
    *   Locate the `ui.menu_button("Engine", |ui| { ... })` block.
    *   **Crucial**: Apply `ui.set_min_width(220.0)` (or appropriate width) and `ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), ...)` to the entire Engine menu content.
    *   **Crucial**: Apply `.wrap(false)` to all interactable items.

    *   **Implement Menu Items**:
        *   **Performance meters** (`F3`) - using `Button` with `shortcut_text`.
        *   **Sample rate** (Submenu) - using `ui.menu_button`.
        *   **Threads** (Submenu: `1 >`) - using `ui.menu_button` containing a label "1".

2.  **Implementation Details**:
    *   `Performance meters`: `Button::new("Performance meters").wrap(false).shortcut_text(...)`
    *   `Sample rate`: `ui.menu_button("Sample rate", ...)`
    *   `Threads`: `ui.menu_button("Threads", |ui| { ui.label("1"); })` - *Note: The screenshot shows "1 >" right-aligned. `egui` submenus usually handle the arrow. I will place the current value "1" inside the submenu or try to format it as "Threads ... 1 >" if possible, but standard `menu_button` behavior is safest for now.*

This plan ensures the Engine menu aligns with the style and behavior of the File, Edit, and View menus.