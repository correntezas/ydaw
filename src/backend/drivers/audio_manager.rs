use cpal::traits::{DeviceTrait, HostTrait};

pub struct AudioManager {
    host: cpal::Host,
    device: Option<cpal::Device>,
    config: AudioConfig,            //sample rate, buffer size and channels
    transport: Arc<TransportState>, //play/stop/bpm/position, should be shared with the GUI thread
    stream_handle: Option<cpal::Stream>,
}

impl AudioManager {
    pub fn new() -> Self {}
    pub fn get_default_device(&mut self, device_name: &str) -> Result<(), String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .expect("No output device available");
        let config = device.default_output_config().unwrap();
        device.name();
    }

    pub fn set_output_device(&mut self, device_name: &str) -> Result<(), String> {}
    pub fn start_stream(&mut self) -> Result<(), String> {}
    pub fn play(&self) {
        self.transport.playing.store(true)
    }
    pub fn stop(&self) {
        self.transport.playing.store(false);
    }
    pub fn set_tempo(&self, bpm: f64) {
        self.transport.bpm.store(bpm);
    }
}
