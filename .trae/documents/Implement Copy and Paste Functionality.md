I will implement copy and paste functionality similar to VCV Rack.

**Plan:**

1. **Add Dependency**: Add `arboard` to `crates/rack2-gui/Cargo.toml` to handle system clipboard access.
2. **Implement Copy Logic (`RackApp::copy_selection`)**:

   * Create a method in `RackApp` that collects all currently selected modules.

   * Identify and collect all cables that connect *between* these selected modules.

   * Create a `Patch` struct containing these items.

   * Serialize the `Patch` to a JSON string.
3. **Implement Paste Logic (`RackApp::paste_from_text`)**:

   * Parse the JSON string from the clipboard into a `Patch` struct.

   * Normalize module positions (shift them so the top-leftmost module is at 0,0).

   * Calculate a target insertion point (e.g., below the lowest existing module to avoid overlap).

   * Use `rack2_loader` (or equivalent logic) to load the modules/cables, generating new IDs to prevent collisions and applying the insertion offset.

   * Select the newly pasted modules.
4. **Connect Menu Items (`menu.rs`)**:

   * Update the "Copy" button to call `copy_selection` and write to the clipboard.

   * Update the "Paste" button to read from the clipboard and call `paste_from_text`.

**Verification:**

* I will verify by creating a test patch, selecting modules, copying, and pasting them to ensure they appear correctly and preserve connections.

