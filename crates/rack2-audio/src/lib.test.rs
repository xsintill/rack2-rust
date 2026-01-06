use crate::offline::OfflineBackend;
use crate::realtime::{AudioDevice, AudioHost, AudioStream, CpalBackend};
use crate::AudioBackend;
use rack2_core::graph::Graph;
use rack2_core::patch::Patch;
use rack2_engine::Engine;
use std::sync::{Arc, Mutex};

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

// --- Mocks for CpalBackend testing ---

struct MockStream {
    fail_play: bool,
}

impl AudioStream for MockStream {
    fn play(&self) -> Result<(), String> {
        if self.fail_play {
            Err("mock play error".to_string())
        } else {
            Ok(())
        }
    }
}

#[derive(Clone)]
struct MockDevice {
    fail_config: bool,
    fail_stream: bool,
    fail_play: bool,
}

impl AudioDevice for MockDevice {
    fn default_output_config(&self) -> Result<cpal::StreamConfig, String> {
        if self.fail_config {
            Err("mock config error".to_string())
        } else {
            Ok(cpal::StreamConfig {
                channels: 2,
                sample_rate: cpal::SampleRate(44100),
                buffer_size: cpal::BufferSize::Default,
            })
        }
    }

    fn build_output_stream(
        &self,
        _config: &cpal::StreamConfig,
        _engine: Arc<Mutex<Engine>>,
    ) -> Result<Box<dyn AudioStream>, String> {
        if self.fail_stream {
            Err("mock stream error".to_string())
        } else {
            Ok(Box::new(MockStream { fail_play: self.fail_play }))
        }
    }
}

struct MockHost {
    device: Option<MockDevice>,
}

impl AudioHost for MockHost {
    fn default_output_device(&self) -> Option<Box<dyn AudioDevice>> {
        self.device.clone().map(|d| Box::new(d) as Box<dyn AudioDevice>)
    }
}

// --- Tests ---

#[test]
fn test_cpal_backend_success() {
    let graph = Graph::default();
    let patch = Patch::default();
    let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

    let host = Box::new(MockHost {
        device: Some(MockDevice { fail_config: false, fail_stream: false, fail_play: false }),
    });

    let mut backend = CpalBackend::new_with_host(engine, host);

    assert!(backend.start().is_ok());
    assert!(backend.stop().is_ok());
}

#[test]
fn test_cpal_backend_no_device() {
    let graph = Graph::default();
    let patch = Patch::default();
    let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

    let host = Box::new(MockHost { device: None });

    let mut backend = CpalBackend::new_with_host(engine, host);

    match backend.start() {
        Err(e) => assert_eq!(e, "no output device available"),
        Ok(_) => panic!("should have failed"),
    }
}

#[test]
fn test_cpal_backend_config_fail() {
    let graph = Graph::default();
    let patch = Patch::default();
    let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

    let host = Box::new(MockHost {
        device: Some(MockDevice { fail_config: true, fail_stream: false, fail_play: false }),
    });

    let mut backend = CpalBackend::new_with_host(engine, host);

    match backend.start() {
        Err(e) => assert_eq!(e, "mock config error"),
        Ok(_) => panic!("should have failed"),
    }
}

#[test]
fn test_cpal_backend_stream_fail() {
    let graph = Graph::default();
    let patch = Patch::default();
    let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

    let host = Box::new(MockHost {
        device: Some(MockDevice { fail_config: false, fail_stream: true, fail_play: false }),
    });

    let mut backend = CpalBackend::new_with_host(engine, host);

    match backend.start() {
        Err(e) => assert_eq!(e, "mock stream error"),
        Ok(_) => panic!("should have failed"),
    }
}

#[test]
fn test_cpal_backend_play_fail() {
    let graph = Graph::default();
    let patch = Patch::default();
    let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

    let host = Box::new(MockHost {
        device: Some(MockDevice { fail_config: false, fail_stream: false, fail_play: true }),
    });

    let mut backend = CpalBackend::new_with_host(engine, host);

    match backend.start() {
        Err(e) => assert_eq!(e, "mock play error"),
        Ok(_) => panic!("should have failed"),
    }
}

#[test]
fn test_real_backend_instantiation() {
    let graph = Graph::default();
    let patch = Patch::default();
    let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));
    let _backend = CpalBackend::new(engine);
}

#[test]
fn test_cpal_helpers() {
    // Test cpal_err_to_string
    let err = "some error";
    assert_eq!(crate::realtime::cpal_err_to_string(err), "some error");

    // Test log_stream_error
    // It prints to stderr, we can't easily assert that, but we can ensure it runs.
    // We construct a simple StreamError.
    // cpal::StreamError is an enum.
    let stream_err = cpal::StreamError::DeviceNotAvailable;
    crate::realtime::log_stream_error(stream_err);
}

#[test]
fn test_fill_audio_buffer_mono() {
    let graph = Graph::default();
    let patch = Patch::default();
    let mut engine = Engine::new(graph, patch);

    // Create a buffer of 128 samples (2 blocks)
    let mut buffer = vec![0.0; 128];
    crate::realtime::fill_audio_buffer(&mut engine, &mut buffer, 1);

    // We just verify it runs without panic
}

#[test]
fn test_fill_audio_buffer_stereo() {
    let graph = Graph::default();
    let patch = Patch::default();
    let mut engine = Engine::new(graph, patch);

    // Create a buffer of 256 samples (2 blocks * 2 channels)
    let mut buffer = vec![0.0; 256];
    crate::realtime::fill_audio_buffer(&mut engine, &mut buffer, 2);

    // Check stereo expansion (left == right)
    for i in 0..128 {
        assert_eq!(buffer[i * 2], buffer[i * 2 + 1]);
    }
}

#[test]
fn test_fill_audio_buffer_partial() {
    let graph = Graph::default();
    let patch = Patch::default();
    let mut engine = Engine::new(graph, patch);

    // Buffer size not multiple of 64
    let mut buffer = vec![0.0; 100];
    crate::realtime::fill_audio_buffer(&mut engine, &mut buffer, 1);
}
