When a new feature is being implemented check the logic of vcvrack 2 first by looking up the source of it here
C:\dev\C++\rack
all menu items which are not implemented yet are idicated with a red color so the developer can see what still needs to be implemented. don't remove the red color until an implementation has been done. only start implementing a menuitem when the developer asks for it. when starting to implement a new menu item lookup the vcvrack code first and try to use the same logic as done there.
After a feature is implemented, you MUST create tests for it.
Then, you MUST run `cargo clippy` and verify tests/coverage using `cargo llvm-cov --ignore-run-fail --ignore-filename-regex "\.test\.rs"`. If clippy fails, tests fail, or coverage does not reach the minimum limit, you MUST fix the issues and repeat. You must ensure that all checks pass successfully before the task is considered complete.
All tests for a specific file must be moved to a file called `<filename>.test.rs`. Use `#[cfg(test)] #[path = "<filename>.test.rs"] mod tests;` to include them.
- Environment: We are working on Windows 11 with the Trae IDE. Ensure all terminal commands and tool usages are appropriate for this environment (e.g., use PowerShell syntax, Windows path separators).
