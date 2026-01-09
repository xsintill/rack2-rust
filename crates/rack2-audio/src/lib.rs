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

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;

mod cpal_impl;

pub mod realtime {
    use crate::cpal_impl::RealHost;
    use crate::AudioBackend;
    use rack2_engine::Engine;
    use std::sync::{Arc, Mutex};

    // --- Traits for dependency injection ---

    pub trait AudioHost: Send + Sync {
        fn default_output_device(&self) -> Option<Box<dyn AudioDevice>>;
    }

    pub trait AudioDevice: Send + Sync {
        fn default_output_config(&self) -> Result<cpal::StreamConfig, String>;
        fn build_output_stream(
            &self,
            config: &cpal::StreamConfig,
            engine: Arc<Mutex<Engine>>,
        ) -> Result<Box<dyn AudioStream>, String>;
    }

    pub trait AudioStream: Send + Sync {
        fn play(&self) -> Result<(), String>;
    }

    // --- Backend ---

    pub struct CpalBackend {
        engine: Arc<Mutex<Engine>>,
        stream: Option<Box<dyn AudioStream>>,
        host: Box<dyn AudioHost>,
    }

    impl CpalBackend {
        pub fn new(engine: Arc<Mutex<Engine>>) -> Self {
            Self { engine, stream: None, host: Box::new(RealHost::new()) }
        }

        /// Constructor for testing with mock host
        pub fn new_with_host(engine: Arc<Mutex<Engine>>, host: Box<dyn AudioHost>) -> Self {
            Self { engine, stream: None, host }
        }
    }

    impl AudioBackend for CpalBackend {
        fn start(&mut self) -> Result<(), String> {
            let device = self.host.default_output_device().ok_or("no output device available")?;
            let config = device.default_output_config()?;

            let stream = device.build_output_stream(&config, self.engine.clone())?;

            stream.play()?;
            self.stream = Some(stream);
            Ok(())
        }

        fn stop(&mut self) -> Result<(), String> {
            self.stream = None;
            Ok(())
        }
    }

    /// Converts a CPAL error to a String.
    pub fn cpal_err_to_string<E: ToString>(e: E) -> String {
        e.to_string()
    }

    /// Logs a stream error.
    pub fn log_stream_error(err: cpal::StreamError) {
        eprintln!("an error occurred on stream: {}", err);
    }

    /// Fills the output buffer with audio from the engine.
    ///
    /// This function is extracted to allow unit testing of the audio processing logic
    /// without requiring an active audio device.
    pub fn fill_audio_buffer(engine: &mut Engine, data: &mut [f32], channels: usize) {
        let mut written = 0;
        while written < data.len() {
            let block = engine.process_block(); // returns &[f32] of len 64

            // Calculate to_write carefully to avoid overflow in stereo
            let to_write = if channels == 2 {
                std::cmp::min(block.len(), (data.len() - written) / 2)
            } else {
                std::cmp::min(block.len(), data.len() - written)
            };

            if to_write == 0 {
                break;
            }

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
                data[written..(written + to_write)].copy_from_slice(&block[..to_write]);
                written += to_write;
            }
        }
    }
}
