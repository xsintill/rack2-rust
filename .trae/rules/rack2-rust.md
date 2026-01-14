When a new feature is being implemented check the logic of vcvrack 2 first by looking up the source of it here
C:\dev\C++\rack
all menu items which are not implemented yet are idicated with a red color so the developer can see what still needs to be implemented. don't remove the red color until an implementation has been done. only start implementing a menuitem when the developer asks for it. when starting to implement a new menu item lookup the vcvrack code first and try to use the same logic as done there.
After a feature is implemented, you MUST create tests for it.
Then, you MUST run the quality gates **for the entire workspace**, not just the affected crate:

- Run `cargo test` so that **all workspace tests** (for every crate and binary, including `rack2-cli` and `rack2-gui`) are executed. Any failing test anywhere in the workspace MUST be fixed as part of the task; the task is not complete while any workspace test fails.
- Run `cargo clippy` (optionally with `--tests` when appropriate) for the whole workspace and fix all warnings or errors that apply to the code you touched. Do not ignore new clippy findings introduced by your changes.
- Run workspace coverage with `cargo llvm-cov --ignore-run-fail --ignore-filename-regex "\.test\.rs"`. You MUST check the generated coverage report and ensure that **each individual non-test file that you modified or implemented in the task** has a line coverage of at least **80%**. If any modified non-test file is below 80%, you MUST add or improve tests until it reaches the threshold.

If clippy fails, any workspace test fails, or any modified non-test file's coverage is below 80%, you MUST fix the issues and add more tests until the limit is reached. You must ensure that all of these checks pass successfully before the task is considered complete.
All tests for a specific file must be moved to a file called `<filename>.test.rs`. Use `#[cfg(test)] #[path = "<filename>.test.rs"] mod tests;` to include them.
- Environment: We are working on Windows 11 with the Trae IDE. Ensure all terminal commands and tool usages are appropriate for this environment (e.g., use PowerShell syntax, Windows path separators).
