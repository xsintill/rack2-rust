I will implement the "Library" menu containing *only* the "Browse VCV Library" item, as requested.

**Proposed Changes:**

1.  **Modify `crates/rack2-gui/src/menu.rs`**:
    *   Locate the `ui.menu_button("Library", |ui| { ... })` block.
    *   **Crucial**: Apply `ui.set_min_width(220.0)` and `ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), ...)` to the Library menu content.
    *   **Crucial**: Apply `.wrap(false)` to the item.

    *   **Implement Menu Item**:
        *   **Browse VCV Library** (`Button`)

2.  **Implementation Details**:
    *   Use `Button::new("Browse VCV Library").wrap(false)` inside the justified layout.
    *   Remove any other placeholder items.

This plan aligns strictly with the user's latest instruction to remove all other items.