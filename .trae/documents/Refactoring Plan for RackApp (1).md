I have analyzed `crates/rack2-gui/src/app.rs` and identified three key areas for refactoring to improve modularity and maintainability.

### 1. Extract Rack Workspace (Priority: High)
The `CentralPanel` logic in `update_ui` (lines 608-954) contains the core rendering and interaction logic for the rack, including:
- Module rendering loop
- Cable rendering and bezier curves
- Drag and drop handling (modules, cables)
- Selection rectangle logic
- Zoom-to-fit calculations
- Grid coordinate calculations

**Plan:**
- Create `crates/rack2-gui/src/rack_workspace.rs`.
- Define `struct RackWorkspace`.
- Move `calculate_snapped_pos` and `calculate_grid_pos` to this struct (or as standalone functions in the module).
- Implement a `show` method that accepts:
  - `ui: &mut egui::Ui`
  - `ctx: &egui::Context`
  - `engine: &mut Engine`
  - `selection_manager: &mut SelectionManager`
  - `project_manager: &mut ProjectManager`
  - `settings: &AppSettings`
  - And other necessary state (`zoom`, `drag_state`, `module_drag`, etc.)
- Update `RackApp` to use `RackWorkspace`.

### 2. Extract MIDI Manager (Priority: Medium)
The MIDI initialization code in `RackApp::new` (lines 144-186) and the `_midi_in`/`midi_port_name` fields can be encapsulated.

**Plan:**
- Create `crates/rack2-gui/src/midi_manager.rs`.
- Define `struct MidiManager`.
- Move initialization logic to `MidiManager::new()`.
- Expose methods to get status/port name.
- Update `RackApp` to hold `midi_manager: MidiManager`.

### 3. Extract Shortcut Handling (Priority: Low)
The `update_ui` method contains a large block of keyboard shortcut handling (lines 376-518).

**Plan:**
- Create `crates/rack2-gui/src/shortcuts.rs` (or keep as a method in `app.rs` but separated).
- Define a function `handle_global_shortcuts(ctx: &egui::Context, app: &mut RackApp)`.
- Move the `if ctx.input...` blocks there.
- Call this function from `update_ui`.

I will begin with **Step 1: Extract Rack Workspace** as it offers the most significant cleanup.
