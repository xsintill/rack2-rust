use crate::realtime::{
    cpal_err_to_string, fill_audio_buffer, log_stream_error, AudioDevice, AudioHost, AudioStream,
};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rack2_engine::Engine;
use std::sync::{Arc, Mutex};

pub struct RealHost(cpal::Host);

impl RealHost {
    pub fn new() -> Self {
        Self(cpal::default_host())
    }
}

impl AudioHost for RealHost {
    fn default_output_device(&self) -> Option<Box<dyn AudioDevice>> {
        self.0.default_output_device().map(|d| Box::new(RealDevice(d)) as Box<dyn AudioDevice>)
    }
}

pub struct RealDevice(cpal::Device);

impl AudioDevice for RealDevice {
    fn default_output_config(&self) -> Result<cpal::StreamConfig, String> {
        self.0.default_output_config().map(|c| c.into()).map_err(cpal_err_to_string)
    }

    fn build_output_stream(
        &self,
        config: &cpal::StreamConfig,
        engine: Arc<Mutex<Engine>>,
    ) -> Result<Box<dyn AudioStream>, String> {
        let channels = config.channels as usize;
        let engine_clone = engine.clone();

        let stream = self
            .0
            .build_output_stream(
                config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    let mut engine = engine_clone.lock().unwrap();
                    fill_audio_buffer(&mut *engine, data, channels);
                },
                log_stream_error,
                None,
            )
            .map_err(cpal_err_to_string)?;

        Ok(Box::new(RealStream(stream)))
    }
}

struct RealStream(cpal::Stream);

impl AudioStream for RealStream {
    fn play(&self) -> Result<(), String> {
        self.0.play().map_err(cpal_err_to_string)
    }
}
