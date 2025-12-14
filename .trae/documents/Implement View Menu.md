I will implement the "View" menu, ensuring all items remain on a single line and the menu width adapts to the widest item.

**Proposed Changes:**

1.  **Modify `crates/rack2-gui/src/menu.rs`**:
    *   Locate the `ui.menu_button("View", |ui| { ... })` block.
    *   **Crucial**: Apply `ui.set_min_width(300.0)` (estimated) and `ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), ...)` to the entire View menu content. This ensures all buttons stretch to the full width.
    *   **Crucial**: Apply `.wrap(false)` to **every single button and label** to prevent text wrapping and force the container to expand to the widest element.

    *   **Implement Menu Items**:
        *   **Label**: "Window"
        *   **Fullscreen** (`F11`)
        *   **Frame rate** (Submenu: `60 Hz`)
        *   **UI scale** (Submenu: `Auto`)
        *   **Zoom Control**: Custom horizontal layout (Rect + "Zoom: 42%") - *Wrapped in a container that fills width.*
        *   **Zoom to fit modules** (`F4`)
        *   **Mouse wheel** (Submenu: `Scroll (Ctrl to zoom)`)
        *   **Label**: "Appearance"
        *   **UI theme** (Submenu: `Dark`)
        *   **Show tooltips** (Checkable)
        *   **Sliders** (Cable opacity, Tension, Room brightness, Light bloom): Use `egui::ProgressBar` or custom paint *set to fill available width*.
        *   **Cable colors** (Submenu)
        *   **Label**: "Parameters"
        *   **Lock cursor while dragging** (Checkable)
        *   **Knob mode** (Submenu: `Linear`)
        *   **Control knobs with mouse wheel** (Checkable)
        *   **Sensitivity Bar**: Custom paint/Progress bar.
        *   **Label**: "Modules"
        *   **Lock positions** (Checkable)
        *   **Smart rearrangement** (Checkable)
        *   **Use dark panels if available** (Checkable)

2.  **Alignment Strategy**:
    *   I will strictly use the `top_down_justified` layout combined with `wrap(false)` on all interactable elements.
    *   For submenus (like "Frame rate"), I will use `ui.menu_button` which naturally expands in a justified layout.
    *   For items with right-aligned text (like "60 Hz >"), I will use `Button::new("Frame rate").shortcut_text("60 Hz >")` logic to ensure alignment, or standard submenu rendering if `egui` handles it sufficiently well.

This approach guarantees the "single line" requirement and dynamic width adjustment requested by the user.