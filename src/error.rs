//! Error types for the tools-snap component.

/// Errors in capture/annotation operations.
#[derive(Debug, thiserror::Error)]
pub enum OmasnapError {
    /// Invalid region/point.
    #[error("invalid region: {0}")]
    InvalidRegion(String),

    /// No screenshot captured yet.
    #[error("no capture")]
    NoCapture,

    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
