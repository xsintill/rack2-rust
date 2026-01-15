# Fix Paste Positioning & Verify Parameters

## 1. Fix Paste Positioning (UX)

Refactor `RackApp::paste_from_text` in `crates/rack2-gui/src/app.rs` to match VCV Rack behavior:

* **Change Signature**: Add `mouse_pos: Option<Pos2>` argument.

* **Implement Logic**:

  * If `mouse_pos` is `Some`:

    * Convert `Pos2` to `(row, hp)` using `constants::ROW_HEIGHT` and `HP_WIDTH`.

    * Use this `(row, hp)` as the `offset` for `rack2_loader::load_from_json_offset`.

  * If `mouse_pos` is `None`:

    * Fallback to the existing "find bottom-most row" logic.

* **Update Usage**: In `RackApp::update`, pass `ctx.input(|i| i.pointer.hover_pos())` when calling paste.

## 2. Verify Parameter Persistence (Logic)

Enhance `test_copy_paste_logic` in `crates/rack2-gui/src/app.rs`:

* **Setup**: Set a specific parameter value on a source module (e.g., `Gain` level = `0.75`).

* **Action**: Copy and Paste.

* **Assertion**: Verify the pasted module has the exact same parameter value.

* **Update Test**: Pass `None` for `mouse_pos` in the test call to use the fallback logic.

## 3. Run Verification

Execute the test to confirm both the logic and parameter persistence:

```bash
cargo test -p rack2-gui --lib tests::test_copy_paste_logic
```

