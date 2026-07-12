use rack2_audio::{offline::OfflineBackend, realtime::CpalBackend, AudioBackend};
use rack2_core::{graph::Graph, patch::Patch};
use rack2_engine::Engine;
use rack2_loader::{load_default_patch, load_from_file};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[cfg(test)]
#[path = "main.test.rs"]
mod tests;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    run(&args, u64::MAX);
}

fn run(args: &[String], max_loops: u64) {
    let realtime = args.iter().any(|a| a == "--realtime");
    let patch_file = args.iter().skip(1).find(|a| a.ends_with(".json"));
    let blocks: usize = args
        .iter()
        .skip(1)
        .find(|a| a.chars().all(|c| c.is_ascii_digit()))
        .and_then(|s| s.parse().ok())
        .unwrap_or(100);

    let graph = Graph::default();
    let patch = Patch::default();
    let mut engine = Engine::new(graph, patch);

    if let Some(path) = patch_file {
        load_from_file(path, &mut engine).expect("failed to load patch file");
        println!("rack2-cli: loaded patch from {}", path);
    } else {
        load_default_patch(&mut engine).expect("failed to load default patch");
        println!("rack2-cli: loaded default patch");
    }

    if realtime {
        println!("rack2-cli: starting real-time playback... (Press Ctrl+C to stop)");
        let engine = Arc::new(Mutex::new(engine));
        let mut backend = CpalBackend::new(engine);
        backend.start().expect("failed to start audio backend");

        // Keep main thread alive
        let mut loops = 0;
        loop {
            thread::sleep(Duration::from_millis(100));
            loops += 1;
            if loops >= max_loops {
                break;
            }
        }
    } else {
        let mut backend = OfflineBackend::new(&mut engine, blocks);
        backend.start().expect("offline render failed");
        println!("rack2-cli: offline rendered {} blocks", blocks);

        #[cfg(not(test))]
        {
            let spec = hound::WavSpec {
                channels: 2,
                sample_rate: 44100,
                bits_per_sample: 32,
                sample_format: hound::SampleFormat::Float,
            };
            let mut writer =
                hound::WavWriter::create("output.wav", spec).expect("failed to create wav file");
            for sample in backend.captured_samples {
                writer.write_sample(sample).unwrap();
            }
            writer.finalize().expect("failed to finalize wav file");
            println!("rack2-cli: wrote output.wav");
        }
    }
}
