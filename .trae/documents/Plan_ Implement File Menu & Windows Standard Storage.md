# Implementation Plan: Custom File Operations & UI Standards

I will implement the File menu with a custom `.rack` extension, `rack2-rust` folder, and "dirty" state tracking in the title bar.

## 1. Dependencies
- Add `rfd` (Rust File Dialog) to `crates/rack2-gui/Cargo.toml`.
- Add `directories` to `crates/rack2-gui/Cargo.toml`.

## 2. File Standards
- **Folder**: `C:\Users\[User]\Documents\rack2-rust`
- **Extension**: `.rack` (Internal format remains JSON).
- **Template**: `.../rack2-rust/template.rack`.

## 3. App State & Title Bar (`crates/rack2-gui/src/app.rs`)
- **State**:
  - `current_path`: `Option<PathBuf>`
  - `is_dirty`: `bool` (Set to `true` on any parameter change or cable mod).
- **Title Logic**:
  - Format: `Rack 2 Rust 0.1.0 - [Filename][*]`
  - Example: `Rack 2 Rust 0.1.0 - Untitled *` or `Rack 2 Rust 0.1.0 - MyPatch`
  - Filename will be stripped of the `.rack` extension.

## 4. Menu Actions (`crates/rack2-gui/src/menu.rs`)
- **New**:
  - Checks for `template.rack` in `Documents\rack2-rust`.
  - **If found**: Loads the template state.
  - **If missing**: Initializes a completely empty patch.
  - Sets `current_path` to `None`.
  - Resets `is_dirty` to `false`.
- **Open**: Filters for `*.rack` files in `Documents\rack2-rust`.
- **Save/Save As**: Enforces `.rack` extension.
- **Overwrite Template**:
  - Saves current state to `Documents\rack2-rust\template.rack`.
  - Shows a confirmation toast/log.

## 5. UI Cleanup
- Remove "Reload Patch" / "Select Patch" controls.
- Ensure `is_dirty` is updated in `module_renderer.rs` (on drag release) and parameter changes.

## Verification
- Verify `New` loads the template if it exists, or empty rack if not.
- Verify `Overwrite Template` creates/updates the template file.
- Verify Title Bar updates correctly on edits and saves.
- Verify file dialogs defaults to `Documents\rack2-rust`.
