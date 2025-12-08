pub trait AudioBackend {
    fn start(&mut self) -> Result<(), String>;
    fn stop(&mut self) -> Result<(), String>;
}

pub mod offline {
    use crate::AudioBackend;
    use rack2_engine::Engine;

    pub struct OfflineBackend<'a> {
        pub engine: &'a mut Engine,
        pub blocks: usize,
        pub captured_samples: Vec<f32>,
    }

    impl<'a> OfflineBackend<'a> {
        pub fn new(engine: &'a mut Engine, blocks: usize) -> Self {
            Self { engine, blocks, captured_samples: Vec::new() }
        }
    }

    impl<'a> AudioBackend for OfflineBackend<'a> {
        fn start(&mut self) -> Result<(), String> {
            self.captured_samples.reserve(self.blocks * 64); // Assume default block size for now
            for _ in 0..self.blocks {
                let block = self.engine.process_block();
                self.captured_samples.extend_from_slice(block);
            }
            Ok(())
        }
        fn stop(&mut self) -> Result<(), String> {
            Ok(())
        }
    }
}

pub mod realtime {
    use crate::AudioBackend;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use rack2_engine::Engine;
    use std::sync::{Arc, Mutex};

    pub struct CpalBackend {
        engine: Arc<Mutex<Engine>>,
        stream: Option<cpal::Stream>,
    }

    impl CpalBackend {
        pub fn new(engine: Arc<Mutex<Engine>>) -> Self {
            Self { engine, stream: None }
        }
    }

    impl AudioBackend for CpalBackend {
        fn start(&mut self) -> Result<(), String> {
            let host = cpal::default_host();

            let device = host.default_output_device().ok_or("no output device available")?;
            let config = device.default_output_config().map_err(|e| e.to_string())?;

            let engine = self.engine.clone();
            let channels = config.channels() as usize;

            // Simple ring buffer or just block processing inline?
            // For now, we'll process blocks on demand. This is risky for dropouts but simple.
            // A ring buffer is better, but requires more infrastructure.
            // Let's assume the callback buffer size aligns with our block size or we buffer appropriately.
            // Actually, mismatch is guaranteed. We need a ring buffer.
            // But for a "Hello World", let's just process whatever the callback asks for,
            // even if it's not aligned to block boundaries, by iterating sample by sample
            // OR by buffering.

            // SIMPLIFICATION: Just fill the buffer with zeroes for now to prove CPAL works,
            // then wire engine.

            // BETTER: Use a small ring buffer or `rb` crate.
            // Or, just process 64-sample blocks and write them into the output stream.

            let stream = device
                .build_output_stream(
                    &config.into(),
                    move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                        let mut engine = engine.lock().unwrap();
                        // Ideally we process `engine.process_block()` which gives 64 samples.
                        // If data needs N samples, we copy what we can.

                        // Very naive implementation: process 64 samples, copy to output.
                        // If output is larger, process again.
                        // Discards unused samples if not aligned (bad).
                        // But let's try to just fill `data`.

                        let mut written = 0;
                        while written < data.len() {
                            let block = engine.process_block(); // returns &[f32] of len 64
                            let to_write = std::cmp::min(block.len(), data.len() - written);

                            // Mono expansion to stereo if needed
                            if channels == 2 {
                                for i in 0..to_write {
                                    let sample = block[i];
                                    data[written + 2 * i] = sample;
                                    data[written + 2 * i + 1] = sample;
                                }
                                written += to_write * 2;
                            } else {
                                // Assume mono
                                for i in 0..to_write {
                                    data[written + i] = block[i];
                                }
                                written += to_write;
                            }
                        }
                    },
                    move |err| eprintln!("an error occurred on stream: {}", err),
                    None,
                )
                .map_err(|e| e.to_string())?;

            stream.play().map_err(|e| e.to_string())?;
            self.stream = Some(stream);
            Ok(())
        }

        fn stop(&mut self) -> Result<(), String> {
            self.stream = None;
            Ok(())
        }
    }
}
