use std::collections::VecDeque;

pub struct HistoryState {
    pub json: String,
    pub action_name: String,
}

pub struct UndoManager {
    undo_stack: VecDeque<HistoryState>,
    redo_stack: VecDeque<HistoryState>,
    max_history: usize,
}

impl Default for UndoManager {
    fn default() -> Self {
        Self { undo_stack: VecDeque::new(), redo_stack: VecDeque::new(), max_history: 100 }
    }
}

impl UndoManager {
    pub fn push_state(&mut self, state: String, action_name: String) {
        // If the new state is identical to the last state, don't push
        if let Some(last) = self.undo_stack.back() {
            if last.json == state {
                return;
            }
        }

        self.undo_stack.push_back(HistoryState { json: state, action_name });
        if self.undo_stack.len() > self.max_history {
            self.undo_stack.pop_front();
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current_state: String) -> Option<(String, String)> {
        if let Some(prev_state) = self.undo_stack.pop_back() {
            self.redo_stack.push_back(HistoryState {
                json: current_state,
                action_name: prev_state.action_name.clone(),
            });
            Some((prev_state.json, prev_state.action_name))
        } else {
            None
        }
    }

    pub fn redo(&mut self, current_state: String) -> Option<(String, String)> {
        if let Some(next_state) = self.redo_stack.pop_back() {
            self.undo_stack.push_back(HistoryState {
                json: current_state,
                action_name: next_state.action_name.clone(),
            });
            Some((next_state.json, next_state.action_name))
        } else {
            None
        }
    }

    pub fn get_undo_name(&self) -> Option<&str> {
        self.undo_stack.back().map(|s| s.action_name.as_str())
    }

    pub fn get_redo_name(&self) -> Option<&str> {
        self.redo_stack.back().map(|s| s.action_name.as_str())
    }

    #[allow(dead_code)]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    #[allow(dead_code)]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

#[cfg(test)]
#[path = "undo.test.rs"]
mod tests;
