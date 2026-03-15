use super::*;

#[test]
fn test_undo_manager_default() {
    let um = UndoManager::default();
    assert_eq!(um.max_history, 100);
    assert!(um.undo_stack.is_empty());
    assert!(um.redo_stack.is_empty());
}

#[test]
fn test_push_state() {
    let mut um = UndoManager::default();

    // Push first state
    um.push_state("state1".to_string(), "action1".to_string());
    assert_eq!(um.undo_stack.len(), 1);
    assert_eq!(um.get_undo_name(), Some("action1"));

    // Push duplicate state - should be ignored
    um.push_state("state1".to_string(), "action2".to_string());
    assert_eq!(um.undo_stack.len(), 1);
    assert_eq!(um.get_undo_name(), Some("action1")); // Name shouldn't change

    // Push new state
    um.push_state("state2".to_string(), "action2".to_string());
    assert_eq!(um.undo_stack.len(), 2);
    assert_eq!(um.get_undo_name(), Some("action2"));
}

#[test]
fn test_max_history() {
    let mut um = UndoManager { max_history: 2, ..Default::default() };

    um.push_state("state1".to_string(), "action1".to_string());
    um.push_state("state2".to_string(), "action2".to_string());
    assert_eq!(um.undo_stack.len(), 2);

    // Push 3rd state, should drop state1
    um.push_state("state3".to_string(), "action3".to_string());
    assert_eq!(um.undo_stack.len(), 2);

    let front = um.undo_stack.front().unwrap();
    assert_eq!(front.json, "state2");
}

#[test]
fn test_undo_redo() {
    let mut um = UndoManager::default();
    let current_state = "current".to_string();

    // Initial: nothing to undo
    assert!(um.undo(current_state.clone()).is_none());
    assert!(um.redo(current_state.clone()).is_none());
    assert_eq!(um.get_undo_name(), None);
    assert_eq!(um.get_redo_name(), None);

    // Push state
    um.push_state("state1".to_string(), "action1".to_string());

    // Undo
    // current_state passed to undo becomes the state in redo stack
    let (prev_state, action) = um.undo(current_state.clone()).unwrap();
    assert_eq!(prev_state, "state1");
    assert_eq!(action, "action1");

    assert_eq!(um.undo_stack.len(), 0);
    assert_eq!(um.redo_stack.len(), 1);
    assert_eq!(um.get_redo_name(), Some("action1"));

    // Redo
    // current_state passed to redo becomes the state in undo stack
    // Wait, let's trace the code:
    // undo() -> pops "state1" from undo. Pushes "current" to redo. Returns "state1".
    // redo() -> pops "current" from redo. Pushes "state1" (passed as arg) to undo?

    // Let's re-verify logic:
    // undo(current):
    //   pop prev from undo
    //   push {json: current, action: prev.action} to redo
    //   return prev.json

    // redo(current):
    //   pop next from redo
    //   push {json: current, action: next.action} to undo
    //   return next.json

    // So if we are at "current", and undo to "state1":
    //   redo stack has "current".
    //   we return "state1".
    //   We are effectively at "state1".

    // Now we call redo("state1"):
    //   pop "current" from redo.
    //   push {json: "state1", action: ...} to undo.
    //   return "current".

    let (next_state, action) = um.redo("state1".to_string()).unwrap();
    assert_eq!(next_state, "current");
    assert_eq!(action, "action1");

    assert_eq!(um.undo_stack.len(), 1);
    assert_eq!(um.redo_stack.len(), 0);
}

#[test]
fn test_push_clears_redo() {
    let mut um = UndoManager::default();
    um.push_state("state1".to_string(), "action1".to_string());
    um.undo("state2".to_string());
    assert!(!um.redo_stack.is_empty());

    um.push_state("state3".to_string(), "action3".to_string());
    assert!(um.redo_stack.is_empty());
}
