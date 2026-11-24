use thiserror::Error;

#[derive(Debug, Error)]
pub enum HidError {
    #[error("HID backend error: {0}")]
    Backend(String),
    #[error("device not found")]
    NotFound,
    #[error("device does not support operation: {0}")]
    Unsupported(&'static str),
    #[error("malformed response from device: {0}")]
    Protocol(String),
    #[error("timed out waiting for device response")]
    Timeout,
}

impl From<hidapi::HidError> for HidError {
    fn from(e: hidapi::HidError) -> Self {
        HidError::Backend(e.to_string())
    }
}
