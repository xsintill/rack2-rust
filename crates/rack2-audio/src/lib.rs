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
            self.captured_samples.reserve(self.blocks * 128); // Assume default block size (64 frames * 2 channels) for now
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
            let block = engine.process_block(); // returns &[f32] of len 128 (stereo)

            // Block is stereo interleaved, so it contains 2 channels.
            // Let's count "frames" instead of samples to avoid confusion.
            let block_frames = block.len() / 2;
            let data_frames = (data.len() - written) / channels;
            let frames_to_write = std::cmp::min(block_frames, data_frames);

            if frames_to_write == 0 {
                break;
            }

            if channels == 2 {
                // If output device is stereo, we can just copy the interleaved stereo block directly
                let samples_to_write = frames_to_write * 2;
                data[written..(written + samples_to_write)]
                    .copy_from_slice(&block[..samples_to_write]);
                written += samples_to_write;
            } else if channels == 1 {
                // If output device is mono, we mix down L and R or just take L
                for i in 0..frames_to_write {
                    let l = block[i * 2];
                    let r = block[i * 2 + 1];
                    data[written + i] = (l + r) * 0.5;
                }
                written += frames_to_write;
            } else {
                // Handle multi-channel (e.g. 4 channels). Write L and R to first 2, silence to rest.
                for i in 0..frames_to_write {
                    data[written + i * channels] = block[i * 2];
                    data[written + i * channels + 1] = block[i * 2 + 1];
                    for c in 2..channels {
                        data[written + i * channels + c] = 0.0;
                    }
                }
                written += frames_to_write * channels;
            }
        }
    }
}
