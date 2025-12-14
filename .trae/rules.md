# Project Rules

## Menu Implementation Rules
- In `crates/rack2-gui/src/menu.rs`, unimplemented menu items are currently marked with red text using `RichText::new("...").color(Color32::RED)`.
- When you implement the functionality for a menu item:
  1. Remove the `.color(Color32::RED)` modifier.
  2. Ensure the label uses the default text color (remove `RichText` wrapper if not needed for other styling, or just remove the color attribute).
  3. Ensure the functionality is properly connected.
