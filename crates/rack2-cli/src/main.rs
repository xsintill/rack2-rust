use rack2_audio::{offline::OfflineBackend, AudioBackend};
use rack2_core::{graph::Graph, patch::Patch};
use rack2_engine::Engine;
use rack2_loader::load_patch_into_engine;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let blocks: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(100);

    let graph = Graph::default();
    let patch = Patch::default();
    let mut engine = Engine::new(graph, patch);
    load_patch_into_engine(&mut engine).expect("failed to load patch");

    let mut backend = OfflineBackend::new(&mut engine, blocks);
    backend.start().expect("offline render failed");
    println!("rack2-cli: offline rendered {} blocks", blocks);
}
