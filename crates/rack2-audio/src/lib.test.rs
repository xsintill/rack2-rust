use crate::offline::OfflineBackend;
use crate::AudioBackend;
use rack2_core::graph::Graph;
use rack2_core::patch::Patch;
use rack2_engine::Engine;

#[test]
fn test_offline_backend() {
    let graph = Graph::default();
    let patch = Patch::default();
    let mut engine = Engine::new(graph, patch);
    let blocks = 10;
    let mut backend = OfflineBackend::new(&mut engine, blocks);

    assert_eq!(backend.captured_samples.len(), 0);

    // Start processing
    backend.start().unwrap();

    // Check captured samples
    // 10 blocks * 64 samples = 640 samples
    assert_eq!(backend.captured_samples.len(), blocks * 64);

    backend.stop().unwrap();
}
