# Project Rules

## Menu Implementation Rules
- In `crates/rack2-gui/src/menu.rs`, unimplemented menu items are currently marked with red text using `RichText::new("...").color(Color32::RED)`.
- When you implement the functionality for a menu item:
  1. Remove the `.color(Color32::RED)` modifier.
  2. Ensure the label uses the default text color (remove `RichText` wrapper if not needed for other styling, or just remove the color attribute).
  3. Ensure the functionality is properly connected.

## Git Workflow Rules
- Before starting a new feature request:
  1. Check the git status.
  2. If there are **staged changes** (changes added to the index), **STOP** and ask the user to handle (commit or reset) them first. Do not proceed with code changes.
  3. If there are **unstaged changes** (modified files not yet added) but nothing is staged, run `git add .` to stage them before proceeding with the new feature.
