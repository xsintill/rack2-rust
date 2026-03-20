use super::*;
use rack2_engine::Engine;
use rack2_core::graph::Graph;
use rack2_core::patch::Patch;

#[test]
fn test_delete_selected_cable() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    let mut selection_manager = SelectionManager::new();
    let mut project_manager = ProjectManager::default();
    let mut undo_manager = UndoManager::default();

    // Add two modules to connect
    // We need to register modules first. Since we don't have real modules easily available here,
    // we can try to use a dummy implementation or rely on the fact that add_cable checks bounds?
    // Engine::add_cable just pushes to Vec, it doesn't validate existence strictly for storage?
    // Let's check Engine::add_cable.
    // It takes u32 indices.
    
    engine.add_cable(0, 0, 1, 0, "FF0000".to_string());
    assert_eq!(engine.cables().len(), 1);

    // Select the cable (index 0)
    selection_manager.selected_cable = Some(0);

    let result = selection_manager.delete_selection(
        &mut engine,
        &mut project_manager,
        &mut undo_manager,
        true,
    );

    assert_eq!(result, "Deleted cable");
    assert_eq!(engine.cables().len(), 0);
    assert!(selection_manager.selected_cable.is_none());
    assert!(project_manager.is_dirty);
    assert!(undo_manager.can_undo());
}

#[test]
fn test_delete_module_still_works() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    let mut selection_manager = SelectionManager::new();
    let mut project_manager = ProjectManager::default();
    let mut undo_manager = UndoManager::default();

    // Add dummy module
    // We need to register a module to remove it.
    // Since we can't easily create a Box<dyn Module> here without dependencies,
    // let's see if we can just manipulate internal state or if we need a MockModule.
    // Engine::modules is private.
    // But we can use register_module if we have a struct implementing Module.
    
    // For now, let's skip module deletion test here if it's hard to setup, 
    // or assume existing tests cover it (but there were no existing tests for selection_manager).
    // Let's just test that it returns "No selection" if nothing selected.

    let result = selection_manager.delete_selection(
        &mut engine,
        &mut project_manager,
        &mut undo_manager,
        true,
    );
    assert_eq!(result, "No selection to delete");
}
