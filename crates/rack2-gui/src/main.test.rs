use super::*;

#[test]
fn test_options() {
    let opts = options();
    assert!(opts.viewport.inner_size.is_some());
}

#[test]
fn test_main() {
    assert!(main().is_ok());
}
