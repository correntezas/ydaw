use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("No default audio device found")]
    NoDefaultDevice,
    #[error("Audio config error: {0}")]
    ConfigError(#[from] cpal::DefaultStreamConfigError),
    #[error("Stream error: {0}")]
    StreamError(#[from] cpal::StreamError),
    #[error("Backend error: {0}")]
    Backend(String),
}
