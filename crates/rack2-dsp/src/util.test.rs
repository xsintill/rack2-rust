use super::*;

#[test]
fn test_schmitt_trigger_default() {
    let st = SchmittTrigger::default();
    assert!(!st.is_high());
}

#[test]
fn test_schmitt_trigger_new() {
    let st = SchmittTrigger::new();
    assert!(!st.is_high());
}

#[test]
fn test_schmitt_trigger_process() {
    let mut st = SchmittTrigger::default();
    
    // Initial state is low
    assert!(!st.is_high());
    
    // Input below on_threshold (1.0), should stay low
    assert!(!st.process(0.5));
    assert!(!st.is_high());
    
    // Input at/above on_threshold, should go high
    assert!(st.process(1.0));
    assert!(st.is_high());
    
    // Input above off_threshold (0.1), should stay high
    assert!(!st.process(0.5)); // Returns false because it's not a *rising edge* this tick, but state is high?
    // Wait, let's check the implementation of process.
    // if self.state { if input <= off { state = false } } else if input >= on { state = true; return true }
    // So if state is true, it returns false (unless it just transitioned? No, logic is:
    // if high: check if should go low. return false.
    // if low: check if should go high. if so, set high and return true.
    // So process returns "did a rising edge occur?".
    
    assert!(st.is_high());
    
    // Input at/below off_threshold, should go low
    assert!(!st.process(0.1));
    assert!(!st.is_high());
}
